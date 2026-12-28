//! Draws a scene in three passes: shadow map, surfaces, then ink. Each window in
//! the scene is first drawn the same way, to a texture of its own.

use std::{
    mem::{size_of, size_of_val},
    num::NonZeroU64,
    ops::Range,
    time::{Duration, Instant},
};

use bytemuck::{Pod, Zeroable, bytes_of, cast_slice};
use glam::{
    Mat4, Vec2, Vec3, Vec4,
    camera::rh::{proj::directx as proj, view},
};
use wgpu::{BufferUsages as Usage, TextureFormat as Format};

use crate::{
    Camera, Error, Gpu, Hole, Image, Instance, Lamp, Motion, Patch, Scene, Vertex, Window,
    flat::FlatRenderer,
    gpu::read_texture,
    scene::{MAX_LAMPS, MAX_WINDOWS, Stored},
};

const COLOR: Format = Format::Rgba8UnormSrgb;
const NORMAL: Format = Format::Rgba16Float;
const ID: Format = Format::R32Uint;
const DEPTH: Format = Format::Depth32Float;
const SHADOW_SIZE: u32 = 4096;
/// Tells the shader for ink that a scene has media, whatever its sky is drawn in.
const MEDIA: u32 = 4;
/// Views drawn in a frame: the main one, and one for each window.
const VIEWS: usize = 1 + MAX_WINDOWS;
/// Distance between the globals of one view and the next.
const GLOBALS_STRIDE: u64 = 512;

/// What to show: the finished picture, or one of the inputs behind it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum View {
    #[default]
    Final = 0,
    Objects = 1,
    Surfaces = 2,
    Normals = 3,
}

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    /// Samples along each side of a pixel; 2 means four per pixel.
    pub supersample: u32,
    /// Line thickness in pixels on a 1080-pixel-high image.
    pub line_width: f32,
    /// Linear RGB.
    pub ink: Vec3,
    /// Things this far away, in metres, have mostly faded into the background.
    pub fog_distance: f32,
    pub view: View,
    /// A look of the game's own, in place of ink: WGSL with a function
    /// `finish(pixel: vec2i) -> vec3f`. It is put into `ink.wgsl`, and can use all
    /// that is there. Scenes with media do not use it.
    pub finish: Option<&'static str>,
    /// How surfaces look in the light, in place of flat tones: WGSL with a function
    /// `surface(s: Surface) -> vec4f`. It is put into `scene.wgsl`, and can use all
    /// that is there. The last number is the light, which finishes can read.
    pub surface: Option<&'static str>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            supersample: 2,
            line_width: 2.0,
            ink: Vec3::splat(0.004),
            fog_distance: 80.0,
            view: View::Final,
            finish: None,
            surface: None,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Globals {
    view_proj: Mat4,
    light_view_proj: Mat4,
    to_light: [f32; 4],
    clip: [f32; 4],
    size: [f32; 2],
    time: f32,
    windows_open: f32,
    windows: [[f32; 4]; MAX_WINDOWS],
    lamp_color: [f32; 4],
    lamps: [[f32; 4]; MAX_LAMPS],
}

const _: () = assert!(size_of::<Globals>() as u64 <= GLOBALS_STRIDE);

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct InkParams {
    background: [f32; 4],
    ink: [f32; 4],
    near: f32,
    fog_distance: f32,
    line_radius: i32,
    supersample: i32,
    view: u32,
    /// With `MEDIA`, or 0 for a scene without media.
    sky: u32,
    time: f32,
    lines: u32,
    color: [f32; 4],
    /// Where the black hole is on the screen, in samples, how large it looks
    /// there, and its depth.
    hole: [f32; 4],
    tune: [[f32; 4]; 4],
    text: [f32; 4],
    text_box: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct RawInstance {
    transform: [[f32; 4]; 4],
    color: [f32; 3],
    id: u32,
    glow: f32,
    /// 0 for none, or 1 more than its number.
    window: u32,
}

/// A mesh on the GPU, and its copies in the scene.
struct Batch {
    version: u64,
    vertices: wgpu::Buffer,
    /// For meshes whose points move by themselves.
    motion: Option<wgpu::Buffer>,
    indices: wgpu::Buffer,
    count: u32,
    two_sided: bool,
    bounds: (Vec3, Vec3),
    instances: Range<u32>,
    /// How many of those, from the first, cast shadows.
    casting: u32,
}

/// How surfaces are drawn, depending on which way triangles wind.
struct Pipelines {
    /// For meshes seen from outside only, then for those seen from both sides.
    solid: [wgpu::RenderPipeline; 2],
    wash: wgpu::RenderPipeline,
}

struct SceneBuffers {
    instances: wgpu::Buffer,
    /// One per mesh.
    batches: Vec<Batch>,
    /// Which mesh each run of washes has, in the order they are drawn.
    washes: Vec<(usize, Range<u32>)>,
    shadow_map: wgpu::TextureView,
    shadow_group: wgpu::BindGroup,
    /// The sphere the shadow map covers.
    shadowed: (Vec3, f32),
    light_view_proj: Mat4,
    to_light: Vec3,
    background: Vec3,
    outlines: bool,
    media: Option<crate::Media>,
    text: Vec<String>,
    text_color: Vec3,
    text_box: Vec4,
    tune: [Vec4; 4],
    hole: Option<Hole>,
    /// What the points of still meshes are said to do: nothing.
    still: wgpu::Buffer,
    lamps: Vec<Lamp>,
    lamp_color: Vec3,
    windows: Vec<Window>,
    time: f32,
}

/// Screen-sized textures, rebuilt when the output size changes.
struct Targets {
    output: (u32, u32),
    supersample: u32,
    color: wgpu::TextureView,
    normal: wgpu::TextureView,
    id: wgpu::TextureView,
    depth: wgpu::TextureView,
    ink_params: wgpu::Buffer,
    letters: wgpu::Buffer,
    ink_group: wgpu::BindGroup,
}

/// What is drawn for a window, and shown on it.
struct WindowTargets {
    targets: Targets,
    /// The finished picture.
    image: wgpu::TextureView,
}

pub struct Renderer {
    pub settings: Settings,
    globals: wgpu::Buffer,
    globals_group: wgpu::BindGroup,
    shadow_input: ShadowInput,
    windows_layout: wgpu::BindGroupLayout,
    window_sampler: wgpu::Sampler,
    /// Shown while there is nothing to see through a window.
    blank: wgpu::TextureView,
    shadow_pipeline: wgpu::RenderPipeline,
    scene_pipelines: Pipelines,
    /// For views that are mirror images, whose triangles wind the other way.
    mirrored_pipelines: Pipelines,
    ink_pipeline: wgpu::RenderPipeline,
    /// Draws what windows show, whose format can differ from the output's.
    window_ink_pipeline: wgpu::RenderPipeline,
    output: Format,
    /// What the ink pipelines were made for.
    finish: Option<&'static str>,
    /// What the scene pipelines were made for, and how they are laid out.
    surface: Option<&'static str>,
    scene_layout: wgpu::PipelineLayout,
    scene: SceneBuffers,
    beyond: Option<SceneBuffers>,
    targets: Option<Targets>,
    window_targets: Vec<WindowTargets>,
    flat: Option<FlatRenderer>,
    /// Draws `Scene::overlay`, last.
    overlay: Option<FlatRenderer>,
}

/// What a scene needs to make a shadow map that can be read.
struct ShadowInput {
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
}

impl Renderer {
    /// A renderer whose output goes to `Renderer::capture`.
    pub fn for_images(gpu: &Gpu, scene: &Scene) -> Self {
        Self::new(gpu, scene, Image::FORMAT)
    }

    pub fn new(gpu: &Gpu, scene: &Scene, output: Format) -> Self {
        let device = &gpu.device;
        let scene_shader = surface_shader(device, None);

        let globals = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("globals"),
            size: GLOBALS_STRIDE * VIEWS as u64,
            usage: Usage::UNIFORM | Usage::COPY_DST,
            mapped_at_creation: false,
        });

        let globals_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("globals"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: NonZeroU64::new(size_of::<Globals>() as u64),
                },
                count: None,
            }],
        });
        let globals_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("globals"),
            layout: &globals_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &globals,
                    offset: 0,
                    size: NonZeroU64::new(size_of::<Globals>() as u64),
                }),
            }],
        });

        let shadow_input_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("shadow input"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Depth,
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                        count: None,
                    },
                ],
            });
        let window_entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty,
            count: None,
        };
        let picture = wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        };
        let filtering = wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering);
        let windows_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("windows"),
            entries: &[
                window_entry(0, picture),
                window_entry(1, picture),
                window_entry(2, picture),
                window_entry(3, filtering),
            ],
        });
        let pipeline_layout = |label, groups: &[Option<&wgpu::BindGroupLayout>]| {
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some(label),
                bind_group_layouts: groups,
                immediate_size: 0,
            })
        };
        let shadow_layout = pipeline_layout("shadow", &[Some(&globals_layout)]);
        let scene_layout = pipeline_layout(
            "surfaces",
            &[
                Some(&globals_layout),
                Some(&shadow_input_layout),
                Some(&windows_layout),
            ],
        );
        let shadow_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("shadow"),
            layout: Some(&shadow_layout),
            vertex: wgpu::VertexState {
                module: &scene_shader,
                entry_point: Some("vs_shadow"),
                compilation_options: Default::default(),
                buffers: &VERTEX_BUFFERS,
            },
            primitive: Default::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: wgpu::DepthBiasState {
                    constant: 2,
                    slope_scale: 2.0,
                    clamp: 0.0,
                },
            }),
            multisample: Default::default(),
            fragment: None,
            multiview_mask: None,
            cache: None,
        });

        let [scene_pipelines, mirrored_pipelines] =
            surface_pipelines(device, &scene_layout, &scene_shader);
        let [ink_pipeline, window_ink_pipeline] =
            [output, COLOR].map(|format| ink_pipeline(device, None, format));

        let shadow_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("shadow"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        let window_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("window"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let shadow_input = ShadowInput {
            layout: shadow_input_layout,
            sampler: shadow_sampler,
        };
        let mut renderer = Self {
            settings: Settings::default(),
            globals,
            globals_group,
            scene: SceneBuffers::new(gpu, &shadow_input),
            beyond: None,
            shadow_input,
            windows_layout,
            window_sampler,
            blank: texture(gpu, "blank", (1, 1), COLOR),
            shadow_pipeline,
            scene_pipelines,
            mirrored_pipelines,
            ink_pipeline,
            output,
            finish: None,
            surface: None,
            scene_layout,
            window_ink_pipeline,
            targets: None,
            window_targets: Vec::new(),
            flat: None,
            overlay: None,
        };
        renderer.update(gpu, scene);
        renderer
    }

    /// Takes in changes to the scene. Only meshes that are new or have changed
    /// are uploaded.
    pub fn update(&mut self, gpu: &Gpu, scene: &Scene) {
        match &scene.overlay {
            Some(overlay) => {
                let output = self.output;
                let renderer = self
                    .overlay
                    .get_or_insert_with(|| FlatRenderer::new(gpu, output));
                renderer.update_over(gpu, overlay);
            }
            None => self.overlay = None,
        }
        if let Some(flat) = &scene.flat {
            let output = self.output;
            let renderer = self
                .flat
                .get_or_insert_with(|| FlatRenderer::new(gpu, output));
            renderer.update(gpu, flat);
            return;
        }
        self.flat = None;
        self.scene.update(gpu, scene);
        match &scene.beyond {
            Some(scene) => {
                let beyond = self
                    .beyond
                    .get_or_insert_with(|| SceneBuffers::new(gpu, &self.shadow_input));
                beyond.update(gpu, scene);
            }
            None => self.beyond = None,
        }
    }

    /// Draws one frame and reads it back.
    pub fn capture(
        &mut self,
        gpu: &Gpu,
        camera: &Camera,
        size: (u32, u32),
    ) -> Result<Image, Error> {
        let output = image_texture(gpu, size);
        self.draw(gpu, camera, &output.create_view(&Default::default()), size);
        read_texture(gpu, &output)
    }

    /// Times frames one by one, each from submission until the GPU is done.
    pub fn time_frames(
        &mut self,
        gpu: &Gpu,
        camera: &Camera,
        size: (u32, u32),
        frames: u32,
    ) -> Result<Vec<Duration>, Error> {
        let output = image_texture(gpu, size).create_view(&Default::default());
        // The first frame also creates textures, so it is not counted.
        self.draw(gpu, camera, &output, size);
        gpu.wait()?;
        (0..frames.max(1))
            .map(|_| {
                let start = Instant::now();
                self.draw(gpu, camera, &output, size);
                gpu.wait()?;
                Ok(start.elapsed())
            })
            .collect()
    }

    pub(crate) fn draw(
        &mut self,
        gpu: &Gpu,
        camera: &Camera,
        output: &wgpu::TextureView,
        size: (u32, u32),
    ) {
        if let Some(flat) = &mut self.flat {
            flat.draw(gpu, output, size);
        } else {
            self.draw_world(gpu, camera, output, size);
        }
        if let Some(overlay) = &mut self.overlay {
            overlay.draw_overlay(gpu, output, size);
        }
    }

    fn draw_world(
        &mut self,
        gpu: &Gpu,
        camera: &Camera,
        output: &wgpu::TextureView,
        size: (u32, u32),
    ) {
        let settings = self.settings;
        if settings.finish != self.finish {
            self.finish = settings.finish;
            [self.ink_pipeline, self.window_ink_pipeline] =
                [self.output, COLOR].map(|format| ink_pipeline(&gpu.device, self.finish, format));
            // These are tied to the pipelines they were made for.
            self.targets = None;
            self.window_targets.clear();
        }
        if settings.surface != self.surface {
            self.surface = settings.surface;
            let shader = surface_shader(&gpu.device, self.surface);
            [self.scene_pipelines, self.mirrored_pipelines] =
                surface_pipelines(&gpu.device, &self.scene_layout, &shader);
        }
        let supersample = settings.supersample.max(1);
        let aspect = size.0 as f32 / size.1 as f32;
        let view_projection = camera.view_projection(aspect);
        let windows = self.scene.windows.len().min(MAX_WINDOWS);

        let fits = |t: &Targets| t.output == size && t.supersample == supersample;
        if !self.targets.as_ref().is_some_and(fits) {
            self.targets = Some(Targets::new(gpu, size, supersample, &self.ink_pipeline));
        }
        self.window_targets.retain(|w| fits(&w.targets));
        while self.window_targets.len() < windows {
            self.window_targets.push(WindowTargets {
                targets: Targets::new(gpu, size, supersample, &self.window_ink_pipeline),
                image: texture(gpu, "window", size, COLOR),
            });
        }
        let targets = self.targets.as_ref().expect("just made");

        // The main view first, then the windows.
        let views = std::iter::once((&self.scene, Mat4::IDENTITY, Vec4::ZERO, targets)).chain(
            self.scene
                .windows
                .iter()
                .zip(&self.window_targets)
                .map(|(window, targets)| {
                    let scene = match &self.beyond {
                        Some(beyond) if window.beyond => beyond,
                        _ => &self.scene,
                    };
                    (scene, window.through, window.clip, &targets.targets)
                }),
        );
        let views: Vec<_> = views.take(1 + windows).collect();
        // A line covers both sides of an edge, so its radius is half its width.
        let radius = settings.line_width * 0.5 * supersample as f32 * size.1 as f32 / 1080.0;
        let samples = Vec2::new(size.0 as f32, size.1 as f32) * supersample as f32;
        let on_screen = |hole: Option<Hole>| {
            let Some(hole) = hole else { return [0.0; 4] };
            let at = view_projection * hole.position.extend(1.0);
            if at.w < camera.near {
                return [0.0; 4];
            }
            let place = (at.truncate().truncate() / at.w * Vec2::new(0.5, -0.5) + 0.5) * samples;
            let looks = hole.radius / at.w * 0.5 * samples.y / (camera.fov * 0.5).tan();
            [place.x, place.y, looks, at.z / at.w]
        };
        for (i, (scene, through, clip, targets)) in views.iter().enumerate() {
            let globals = Globals {
                view_proj: view_projection * *through,
                light_view_proj: scene.light_view_proj,
                to_light: scene.to_light.extend(through.determinant().signum()).into(),
                clip: (*clip).into(),
                size: [targets.output.0, targets.output.1].map(|n| (n * supersample) as f32),
                time: scene.time,
                windows_open: if i == 0 { 1.0 } else { 0.0 },
                windows: std::array::from_fn(|i| match scene.windows.get(i) {
                    Some(window) => [window.strength, window.ripple, 0.0, 0.0],
                    None => [0.0; 4],
                }),
                lamp_color: scene.lamp_color.extend(0.0).into(),
                lamps: std::array::from_fn(|i| match scene.lamps.get(i) {
                    Some(lamp) => lamp.position.extend(lamp.reach).into(),
                    None => [0.0; 4],
                }),
            };
            gpu.queue
                .write_buffer(&self.globals, i as u64 * GLOBALS_STRIDE, bytes_of(&globals));
            gpu.queue.write_buffer(
                &targets.ink_params,
                0,
                bytes_of(&InkParams {
                    background: scene.background.extend(1.0).into(),
                    ink: settings.ink.extend(1.0).into(),
                    near: camera.near,
                    fog_distance: settings.fog_distance,
                    // With no radius, everything is compared with itself.
                    line_radius: if scene.outlines {
                        radius.round().max(1.0) as i32
                    } else {
                        0
                    },
                    supersample: supersample as i32,
                    view: settings.view as u32,
                    sky: scene.media.as_ref().map_or(0, |m| u32::from(m.sky) | MEDIA),
                    time: scene.time,
                    // Text only goes over the finished picture.
                    lines: if i == 0 {
                        scene.text.len().min(3) as u32
                    } else {
                        0
                    },
                    color: scene.media.as_ref().map_or([1.0; 4], |m| {
                        let [ascii, pixel, pencil] = m.color;
                        [ascii, pixel, pencil, 0.0]
                    }),
                    hole: on_screen(scene.hole),
                    tune: scene.tune.map(Into::into),
                    text: scene.text_color.extend(1.0).into(),
                    text_box: scene.text_box.into(),
                }),
            );
        }

        for (scene, _, _, targets) in &views {
            if scene.media.is_some() || !scene.text.is_empty() {
                let words = scene.media.as_ref().map_or(&[][..], |m| &m.words);
                let packed = crate::media::pack(words, &scene.text);
                gpu.queue
                    .write_buffer(&targets.letters, 0, cast_slice(&packed));
            }
        }

        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        // Shadows do not depend on the view, so any view of the scene will do.
        let first_beyond = views.iter().position(|v| !std::ptr::eq(v.0, &self.scene));
        for i in std::iter::once(0).chain(first_beyond) {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("shadow"),
                depth_stencil_attachment: Some(depth_attachment(&views[i].0.shadow_map, 1.0)),
                ..Default::default()
            });
            pass.set_pipeline(&self.shadow_pipeline);
            pass.set_bind_group(0, &self.globals_group, &[i as u32 * GLOBALS_STRIDE as u32]);
            views[i].0.draw(&mut pass, None);
        }
        // Windows before the view that shows them.
        for (i, (scene, through, _, targets)) in views.iter().enumerate().rev() {
            let shown: [&wgpu::TextureView; MAX_WINDOWS] = std::array::from_fn(|w| {
                if i == 0 && w < windows {
                    &self.window_targets[w].image
                } else {
                    &self.blank
                }
            });
            let shown = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("windows"),
                layout: &self.windows_layout,
                entries: &[
                    picture(0, shown[0]),
                    picture(1, shown[1]),
                    picture(2, shown[2]),
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: wgpu::BindingResource::Sampler(&self.window_sampler),
                    },
                ],
            });
            {
                let clear = wgpu::Color::TRANSPARENT;
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("surfaces"),
                    color_attachments: &[&targets.color, &targets.normal, &targets.id]
                        .map(|view| Some(color_attachment(view, clear))),
                    depth_stencil_attachment: Some(depth_attachment(&targets.depth, 0.0)),
                    ..Default::default()
                });
                let pipelines = if through.determinant() < 0.0 {
                    &self.mirrored_pipelines
                } else {
                    &self.scene_pipelines
                };
                pass.set_bind_group(0, &self.globals_group, &[i as u32 * GLOBALS_STRIDE as u32]);
                pass.set_bind_group(1, &scene.shadow_group, &[]);
                pass.set_bind_group(2, &shown, &[]);
                scene.draw(&mut pass, Some(pipelines));
            }
            let (pipeline, output) = match i {
                0 => (&self.ink_pipeline, output),
                _ => (&self.window_ink_pipeline, &self.window_targets[i - 1].image),
            };
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("ink"),
                color_attachments: &[Some(color_attachment(output, wgpu::Color::BLACK))],
                ..Default::default()
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &targets.ink_group, &[]);
            pass.draw(0..3, 0..1);
        }
        gpu.queue.submit([encoder.finish()]);
    }
}

impl SceneBuffers {
    fn new(gpu: &Gpu, shadow: &ShadowInput) -> Self {
        let shadow_map = texture(gpu, "shadow map", (SHADOW_SIZE, SHADOW_SIZE), DEPTH);
        let shadow_group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("shadow"),
            layout: &shadow.layout,
            entries: &[
                picture(0, &shadow_map),
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&shadow.sampler),
                },
            ],
        });
        Self {
            instances: instance_buffer(gpu, 1),
            batches: Vec::new(),
            washes: Vec::new(),
            shadow_map,
            shadow_group,
            shadowed: (Vec3::ZERO, 0.0),
            light_view_proj: Mat4::IDENTITY,
            to_light: Vec3::ZERO,
            background: Vec3::ZERO,
            outlines: true,
            media: None,
            text: Vec::new(),
            text_color: Vec3::ONE,
            text_box: Vec4::ZERO,
            tune: [Vec4::ZERO; 4],
            hole: None,
            still: still(gpu, 1),
            lamps: Vec::new(),
            lamp_color: Vec3::ONE,
            windows: Vec::new(),
            time: 0.0,
        }
    }

    fn update(&mut self, gpu: &Gpu, scene: &Scene) {
        self.batches.truncate(scene.meshes.len());
        for (i, stored) in scene.meshes.iter().enumerate() {
            match self.batches.get_mut(i) {
                Some(batch) => batch.update(gpu, stored),
                None => self.batches.push(Batch::new(gpu, stored)),
            }
        }
        let still_points = scene.meshes.iter().filter(|m| m.mesh.motion.is_empty());
        let most = still_points.map(|m| m.mesh.vertices.len()).max();
        let needed = most.unwrap_or(0) * size_of::<Motion>();
        if self.still.size() < needed as u64 {
            self.still = still(gpu, needed / size_of::<Motion>() * 2);
        }
        self.lamps.clone_from(&scene.lamps);
        self.lamp_color = scene.lamp_color;
        self.windows.clone_from(&scene.windows);
        self.time = scene.time;

        let (washes, mut sorted): (Vec<&Instance>, Vec<&Instance>) =
            scene.instances.iter().partition(|i| i.wash.is_some());
        sorted.sort_by_key(|i| (i.mesh.0, !i.shadow));
        let all = sorted.iter().chain(&washes);
        let raw: Vec<RawInstance> = all.map(|i| RawInstance::from(*i)).collect();
        self.washes.clear();
        let mut start = sorted.len() as u32;
        for run in washes.chunk_by(|a, b| a.mesh == b.mesh) {
            let end = start + run.len() as u32;
            self.washes.push((run[0].mesh.0 as usize, start..end));
            start = end;
        }
        let mut start = 0;
        for (m, batch) in self.batches.iter_mut().enumerate() {
            let count = sorted[start..].partition_point(|i| i.mesh.0 as usize <= m);
            batch.instances = start as u32..(start + count) as u32;
            batch.casting = sorted[start..start + count].partition_point(|i| i.shadow) as u32;
            start += count;
        }
        if self.instances.size() < size_of_val(raw.as_slice()) as u64 {
            // Room to grow, so a steady trickle of new instances stays cheap.
            self.instances = instance_buffer(gpu, raw.len() * 2);
        }
        gpu.queue.write_buffer(&self.instances, 0, cast_slice(&raw));

        self.background = scene.background;
        self.outlines = scene.outlines;
        self.media.clone_from(&scene.media);
        self.text.clone_from(&scene.text);
        self.text_color = scene.text_color;
        self.text_box = scene.text_box;
        self.tune = scene.tune;
        self.hole = scene.hole;
        let to_light = -scene.light.normalize();
        let (centre, radius) = scene.shadows.unwrap_or_else(|| {
            let bounds: Vec<_> = self.batches.iter().map(|b| b.bounds).collect();
            scene.bounds(&bounds)
        });
        // Refitting the shadow map makes shadow edges shimmer, so only do it
        // when something has left the area covered, or most of that is empty. A game
        // that says itself what to cover keeps the most it has asked for.
        let (covered_centre, covered_radius) = self.shadowed;
        if to_light != self.to_light
            || centre.distance(covered_centre) + radius > covered_radius
            || scene.shadows.is_none() && radius * 2.0 < covered_radius
        {
            let radius = radius * 1.1;
            self.shadowed = (centre, radius);
            self.to_light = to_light;
            let up = if to_light.y.abs() > 0.99 {
                Vec3::Z
            } else {
                Vec3::Y
            };
            let light_view = view::look_at_mat4(centre + to_light * radius, centre, up);
            self.light_view_proj =
                proj::orthographic(-radius, radius, -radius, radius, 0.0, radius * 2.0)
                    * light_view;
        }
    }

    /// Without pipelines, only what casts shadows.
    fn draw(&self, pass: &mut wgpu::RenderPass, pipelines: Option<&Pipelines>) {
        pass.set_vertex_buffer(1, self.instances.slice(..));
        let used = self
            .batches
            .iter()
            .filter(|b| b.count > 0 && !b.instances.is_empty());
        for batch in used {
            self.take(pass, batch);
            let mut instances = batch.instances.clone();
            match pipelines {
                Some(all) => pass.set_pipeline(&all.solid[usize::from(batch.two_sided)]),
                None => instances.end = instances.start + batch.casting,
            }
            pass.draw_indexed(0..batch.count, 0, instances);
        }
        let Some(pipelines) = pipelines else { return };
        for (mesh, instances) in &self.washes {
            let batch = &self.batches[*mesh];
            if batch.count > 0 {
                pass.set_pipeline(&pipelines.wash);
                self.take(pass, batch);
                pass.draw_indexed(0..batch.count, 0, instances.clone());
            }
        }
    }

    /// Makes a mesh the one that is drawn next.
    fn take(&self, pass: &mut wgpu::RenderPass, batch: &Batch) {
        pass.set_vertex_buffer(0, batch.vertices.slice(..));
        let motion = batch.motion.as_ref().unwrap_or(&self.still);
        pass.set_vertex_buffer(2, motion.slice(..));
        pass.set_index_buffer(batch.indices.slice(..), wgpu::IndexFormat::Uint32);
    }
}

impl Batch {
    fn new(gpu: &Gpu, stored: &Stored) -> Self {
        let mesh = &*stored.mesh;
        // One that has been patched before will probably grow.
        let spare = if stored.patches.is_empty() { 0 } else { 2 };
        let buffer = |label, contents: &[u8], usage| {
            // Buffers cannot be empty.
            let size = (contents.len() + contents.len() * spare / 4).max(64) as u64;
            let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: size.next_multiple_of(wgpu::COPY_BUFFER_ALIGNMENT),
                usage: usage | Usage::COPY_DST,
                mapped_at_creation: false,
            });
            gpu.queue.write_buffer(&buffer, 0, contents);
            buffer
        };
        Self {
            version: stored.version,
            vertices: buffer("vertices", cast_slice(&mesh.vertices), Usage::VERTEX),
            motion: (!mesh.motion.is_empty())
                .then(|| buffer("motion", cast_slice(&mesh.motion), Usage::VERTEX)),
            indices: buffer("indices", cast_slice(&mesh.indices), Usage::INDEX),
            count: mesh.indices.len() as u32,
            two_sided: mesh.two_sided,
            bounds: if mesh.vertices.is_empty() {
                (Vec3::ZERO, Vec3::ZERO)
            } else {
                mesh.bounds()
            },
            instances: 0..0,
            casting: 0,
        }
    }

    /// Brings the copy on the GPU up to date, writing only what has changed if
    /// it is known.
    fn update(&mut self, gpu: &Gpu, stored: &Stored) {
        if self.version == stored.version {
            return;
        }
        let since = stored.patches.iter().position(|p| p.from == self.version);
        let mesh = &stored.mesh;
        let fits = |buffer: &wgpu::Buffer, size: usize| buffer.size() >= size as u64;
        let has_room = fits(&self.vertices, size_of_val(&*mesh.vertices))
            && fits(&self.indices, size_of_val(&*mesh.indices))
            && self.motion.is_some() != mesh.motion.is_empty()
            && (self.motion.iter()).all(|m| fits(m, size_of_val(&*mesh.motion)));
        let Some(since) = since.filter(|_| has_room) else {
            *self = Self::new(gpu, stored);
            return;
        };
        for step in stored.patches.range(since..) {
            self.patch(gpu, &step.patch);
        }
        self.version = stored.version;
        self.count = mesh.indices.len() as u32;
    }

    fn patch(&mut self, gpu: &Gpu, patch: &Patch) {
        for (start, vertices) in &patch.vertices {
            let offset = u64::from(*start) * size_of::<Vertex>() as u64;
            gpu.queue
                .write_buffer(&self.vertices, offset, cast_slice(vertices));
            for vertex in vertices {
                let at = Vec3::from(vertex.position);
                self.bounds = (self.bounds.0.min(at), self.bounds.1.max(at));
            }
        }
        for (start, motion) in &patch.motion {
            if let Some(buffer) = &self.motion {
                let offset = u64::from(*start) * size_of::<Motion>() as u64;
                gpu.queue.write_buffer(buffer, offset, cast_slice(motion));
            }
        }
        for (start, indices) in &patch.indices {
            let offset = u64::from(*start) * size_of::<u32>() as u64;
            gpu.queue
                .write_buffer(&self.indices, offset, cast_slice(indices));
        }
    }
}

/// Motion for this many points that do not move. New buffers hold zeros.
fn still(gpu: &Gpu, points: usize) -> wgpu::Buffer {
    gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("still"),
        size: (points.max(1) * size_of::<Motion>()) as u64,
        usage: Usage::VERTEX,
        mapped_at_creation: false,
    })
}

const VERTEX_BUFFERS: [Option<wgpu::VertexBufferLayout<'static>>; 3] = [
    Some(wgpu::VertexBufferLayout {
        array_stride: size_of::<Vertex>() as u64,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 8 => Unorm8x4],
    }),
    Some(wgpu::VertexBufferLayout {
        array_stride: size_of::<RawInstance>() as u64,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &wgpu::vertex_attr_array![
            2 => Float32x4, 3 => Float32x4, 4 => Float32x4, 5 => Float32x4,
            6 => Float32x3, 7 => Uint32, 9 => Float32, 10 => Uint32
        ],
    }),
    Some(wgpu::VertexBufferLayout {
        array_stride: size_of::<Motion>() as u64,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &wgpu::vertex_attr_array![
            11 => Float32x4, 12 => Float32x4, 13 => Float32x4, 14 => Float32x4
        ],
    }),
];

/// The shader for surfaces, which can look as the game says.
fn surface_shader(device: &wgpu::Device, surface: Option<&str>) -> wgpu::ShaderModule {
    let source = with_own(
        include_str!("scene.wgsl"),
        ["// SURFACE", "// END OF SURFACE"],
        surface,
    );
    device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("surfaces"),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    })
}

/// Puts a game's own code in place of what is between two marks.
fn with_own(source: &str, [from, to]: [&str; 2], own: Option<&str>) -> String {
    let mut source = source.to_owned();
    if let Some(own) = own {
        let start = source.find(from).expect("the shader marks it");
        let end = source.find(to).expect("the shader marks it");
        source.replace_range(start..end, own);
    }
    source
}

/// How surfaces are drawn, then the same for views that are mirror images.
fn surface_pipelines(
    device: &wgpu::Device,
    layout: &wgpu::PipelineLayout,
    shader: &wgpu::ShaderModule,
) -> [Pipelines; 2] {
    let surfaces = |label, front_face, cull_mode, wash: bool| {
        let [vertex, fragment] = if wash {
            ["vs_wash", "fs_wash"]
        } else {
            ["vs_main", "fs_main"]
        };
        // The light stays that of what is behind.
        let over = wgpu::BlendState {
            color: wgpu::BlendState::ALPHA_BLENDING.color,
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::Zero,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
        };
        let target = |format, blend, written| {
            Some(wgpu::ColorTargetState {
                format,
                blend,
                write_mask: if written {
                    wgpu::ColorWrites::ALL
                } else {
                    wgpu::ColorWrites::empty()
                },
            })
        };
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some(vertex),
                compilation_options: Default::default(),
                buffers: &VERTEX_BUFFERS,
            },
            primitive: wgpu::PrimitiveState {
                cull_mode,
                front_face,
                ..Default::default()
            },
            // Depth is reversed, with no far limit, for even precision outdoors.
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(!wash),
                // Washes may lie right on what they cover.
                depth_compare: Some(if wash {
                    wgpu::CompareFunction::GreaterEqual
                } else {
                    wgpu::CompareFunction::Greater
                }),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some(fragment),
                compilation_options: Default::default(),
                targets: &[
                    target(COLOR, wash.then_some(over), true),
                    target(NORMAL, None, !wash),
                    target(ID, None, !wash),
                ],
            }),
            multiview_mask: None,
            cache: None,
        })
    };
    let all = |label, front| Pipelines {
        solid: [Some(wgpu::Face::Back), None].map(|cull| surfaces(label, front, cull, false)),
        wash: surfaces("washes", front, None, true),
    };
    [
        all("surfaces", wgpu::FrontFace::Ccw),
        all("mirrored surfaces", wgpu::FrontFace::Cw),
    ]
}

/// The pass that makes the final picture, with a finish in place of ink if given.
fn ink_pipeline(
    device: &wgpu::Device,
    finish: Option<&str>,
    output: Format,
) -> wgpu::RenderPipeline {
    let source = with_own(
        include_str!("ink.wgsl"),
        ["// FINISH", "// END OF FINISH"],
        finish,
    );
    let ink_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("ink"),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("ink"),
        layout: None,
        vertex: wgpu::VertexState {
            module: &ink_shader,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: &ink_shader,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &[Some(output.into())],
        }),
        multiview_mask: None,
        cache: None,
    })
}

/// Lets a shader read a texture.
fn picture(binding: u32, view: &wgpu::TextureView) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry {
        binding,
        resource: wgpu::BindingResource::TextureView(view),
    }
}

impl From<&Instance> for RawInstance {
    fn from(i: &Instance) -> Self {
        debug_assert!(
            i.object > 0 && i.object < 1 << 24,
            "object IDs are 1 to 2^24 - 1"
        );
        Self {
            transform: i.transform.to_cols_array_2d(),
            color: i.color.into(),
            id: i.object << 8 | u32::from(i.surface),
            glow: i.wash.unwrap_or(i.glow),
            window: i.window.map_or(0, |w| u32::from(w) + 1),
        }
    }
}

fn instance_buffer(gpu: &Gpu, count: usize) -> wgpu::Buffer {
    gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("instances"),
        size: (count.max(1) * size_of::<RawInstance>()) as u64,
        usage: Usage::VERTEX | Usage::COPY_DST,
        mapped_at_creation: false,
    })
}

impl Targets {
    fn new(gpu: &Gpu, output: (u32, u32), supersample: u32, ink: &wgpu::RenderPipeline) -> Self {
        let ink_params = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("ink params"),
            size: size_of::<InkParams>() as u64,
            usage: Usage::UNIFORM | Usage::COPY_DST,
            mapped_at_creation: false,
        });
        let letters = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("letters"),
            size: (crate::media::SIZE * 4) as u64,
            usage: Usage::STORAGE | Usage::COPY_DST,
            mapped_at_creation: false,
        });
        let size = (output.0 * supersample, output.1 * supersample);
        let color = texture(gpu, "color", size, COLOR);
        let normal = texture(gpu, "normal", size, NORMAL);
        let id = texture(gpu, "id", size, ID);
        let depth = texture(gpu, "depth", size, DEPTH);
        let ink_group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ink"),
            layout: &ink.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: ink_params.as_entire_binding(),
                },
                picture(1, &color),
                picture(2, &normal),
                picture(3, &id),
                picture(4, &depth),
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: letters.as_entire_binding(),
                },
            ],
        });
        Self {
            output,
            supersample,
            color,
            normal,
            id,
            depth,
            ink_params,
            letters,
            ink_group,
        }
    }
}

/// A texture that one pass draws to and a later one reads.
fn texture(gpu: &Gpu, label: &str, size: (u32, u32), format: Format) -> wgpu::TextureView {
    gpu.device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: size.0,
                height: size.1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
        .create_view(&Default::default())
}

fn color_attachment(
    view: &wgpu::TextureView,
    clear: wgpu::Color,
) -> wgpu::RenderPassColorAttachment<'_> {
    wgpu::RenderPassColorAttachment {
        view,
        depth_slice: None,
        resolve_target: None,
        ops: wgpu::Operations {
            load: wgpu::LoadOp::Clear(clear),
            store: wgpu::StoreOp::Store,
        },
    }
}

fn depth_attachment(
    view: &wgpu::TextureView,
    clear: f32,
) -> wgpu::RenderPassDepthStencilAttachment<'_> {
    wgpu::RenderPassDepthStencilAttachment {
        view,
        depth_ops: Some(wgpu::Operations {
            load: wgpu::LoadOp::Clear(clear),
            store: wgpu::StoreOp::Store,
        }),
        stencil_ops: None,
    }
}

fn image_texture(gpu: &Gpu, size: (u32, u32)) -> wgpu::Texture {
    gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("image"),
        size: wgpu::Extent3d {
            width: size.0,
            height: size.1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: Image::FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}
