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
    Mat4, Vec3, Vec4,
    camera::rh::{proj::directx as proj, view},
};
use wgpu::{BufferUsages as Usage, TextureFormat as Format, util::DeviceExt};

use crate::{
    Camera, Error, Gpu, Image, Instance, Lamp, Mesh, Scene, Vertex, Window,
    gpu::read_texture,
    scene::{MAX_LAMPS, MAX_WINDOWS},
};

const COLOR: Format = Format::Rgba8UnormSrgb;
const NORMAL: Format = Format::Rgba16Float;
const ID: Format = Format::R32Uint;
const DEPTH: Format = Format::Depth32Float;
const SHADOW_SIZE: u32 = 4096;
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
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            supersample: 2,
            line_width: 2.0,
            ink: Vec3::splat(0.004),
            fog_distance: 80.0,
            view: View::Final,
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
    /// 0 for a scene without media.
    sky: u32,
    time: f32,
    lines: u32,
    color: [f32; 4],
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
    indices: wgpu::Buffer,
    count: u32,
    bounds: (Vec3, Vec3),
    instances: Range<u32>,
    /// How many of those, from the first, cast shadows.
    casting: u32,
}

struct SceneBuffers {
    instances: wgpu::Buffer,
    /// One per mesh.
    batches: Vec<Batch>,
    shadow_map: wgpu::TextureView,
    shadow_group: wgpu::BindGroup,
    /// The sphere the shadow map covers.
    shadowed: (Vec3, f32),
    light_view_proj: Mat4,
    to_light: Vec3,
    background: Vec3,
    outlines: bool,
    media: Option<crate::Media>,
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
    scene_pipeline: wgpu::RenderPipeline,
    /// For views that are mirror images, whose triangles wind the other way.
    mirrored_pipeline: wgpu::RenderPipeline,
    ink_pipeline: wgpu::RenderPipeline,
    /// Draws what windows show, whose format can differ from the output's.
    window_ink_pipeline: wgpu::RenderPipeline,
    scene: SceneBuffers,
    beyond: Option<SceneBuffers>,
    targets: Option<Targets>,
    window_targets: Vec<WindowTargets>,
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
        let scene_shader = device.create_shader_module(wgpu::include_wgsl!("scene.wgsl"));
        let ink_shader = device.create_shader_module(wgpu::include_wgsl!("ink.wgsl"));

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

        let vertex_buffers = [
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
        ];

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
                buffers: &vertex_buffers,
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

        let surfaces = |label, front_face| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&scene_layout),
                vertex: wgpu::VertexState {
                    module: &scene_shader,
                    entry_point: Some("vs_main"),
                    compilation_options: Default::default(),
                    buffers: &vertex_buffers,
                },
                primitive: wgpu::PrimitiveState {
                    cull_mode: Some(wgpu::Face::Back),
                    front_face,
                    ..Default::default()
                },
                // Depth is reversed, with no far limit, for even precision outdoors.
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::Greater),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &scene_shader,
                    entry_point: Some("fs_main"),
                    compilation_options: Default::default(),
                    targets: &[Some(COLOR.into()), Some(NORMAL.into()), Some(ID.into())],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let scene_pipeline = surfaces("surfaces", wgpu::FrontFace::Ccw);
        let mirrored_pipeline = surfaces("mirrored surfaces", wgpu::FrontFace::Cw);
        let ink = |output: Format| {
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
        };
        let ink_pipeline = ink(output);
        let window_ink_pipeline = ink(COLOR);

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
            scene_pipeline,
            mirrored_pipeline,
            ink_pipeline,
            window_ink_pipeline,
            targets: None,
            window_targets: Vec::new(),
        };
        renderer.update(gpu, scene);
        renderer
    }

    /// Takes in changes to the scene. Only meshes that are new or have changed
    /// are uploaded.
    pub fn update(&mut self, gpu: &Gpu, scene: &Scene) {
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
        let settings = self.settings;
        let supersample = settings.supersample.max(1);
        let aspect = size.0 as f32 / size.1 as f32;
        let projection = proj::perspective_infinite_reverse(camera.fov, aspect, camera.near);
        let world_to_view = view::look_at_mat4(camera.eye, camera.target, Vec3::Y);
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
        for (i, (scene, through, clip, targets)) in views.iter().enumerate() {
            let globals = Globals {
                view_proj: projection * world_to_view * *through,
                light_view_proj: scene.light_view_proj,
                to_light: scene.to_light.extend(0.0).into(),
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
                    sky: scene.media.as_ref().map_or(0, |m| u32::from(m.sky).max(1)),
                    time: scene.time,
                    // Text only goes over the finished picture.
                    lines: match &scene.media {
                        Some(media) if i == 0 => media.text.len().min(3) as u32,
                        _ => 0,
                    },
                    color: scene.media.as_ref().map_or([1.0; 4], |m| {
                        let [ascii, pixel, pencil] = m.color;
                        [ascii, pixel, pencil, 0.0]
                    }),
                }),
            );
        }

        for (scene, _, _, targets) in &views {
            if let Some(media) = &scene.media {
                let packed = crate::media::pack(media);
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
            views[i].0.draw(&mut pass, true);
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
                pass.set_pipeline(if through.determinant() < 0.0 {
                    &self.mirrored_pipeline
                } else {
                    &self.scene_pipeline
                });
                pass.set_bind_group(0, &self.globals_group, &[i as u32 * GLOBALS_STRIDE as u32]);
                pass.set_bind_group(1, &scene.shadow_group, &[]);
                pass.set_bind_group(2, &shown, &[]);
                scene.draw(&mut pass, false);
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
            shadow_map,
            shadow_group,
            shadowed: (Vec3::ZERO, 0.0),
            light_view_proj: Mat4::IDENTITY,
            to_light: Vec3::ZERO,
            background: Vec3::ZERO,
            outlines: true,
            media: None,
            lamps: Vec::new(),
            lamp_color: Vec3::ONE,
            windows: Vec::new(),
            time: 0.0,
        }
    }

    fn update(&mut self, gpu: &Gpu, scene: &Scene) {
        self.batches.truncate(scene.meshes.len());
        for (i, (mesh, version)) in scene.meshes.iter().enumerate() {
            match self.batches.get(i) {
                Some(batch) if batch.version == *version => {}
                Some(_) => self.batches[i] = Batch::new(gpu, mesh, *version),
                None => self.batches.push(Batch::new(gpu, mesh, *version)),
            }
        }
        self.lamps.clone_from(&scene.lamps);
        self.lamp_color = scene.lamp_color;
        self.windows.clone_from(&scene.windows);
        self.time = scene.time;

        let mut sorted: Vec<&Instance> = scene.instances.iter().collect();
        sorted.sort_by_key(|i| (i.mesh.0, !i.shadow));
        let raw: Vec<RawInstance> = sorted.iter().map(|i| RawInstance::from(*i)).collect();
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
        let to_light = -scene.light.normalize();
        let (centre, radius) = scene.shadows.unwrap_or_else(|| {
            let bounds: Vec<_> = self.batches.iter().map(|b| b.bounds).collect();
            scene.bounds(&bounds)
        });
        // Refitting the shadow map makes shadow edges shimmer, so only do it
        // when something has left the area covered.
        let (covered_centre, covered_radius) = self.shadowed;
        if to_light != self.to_light || centre.distance(covered_centre) + radius > covered_radius {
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

    fn draw(&self, pass: &mut wgpu::RenderPass, only_casting: bool) {
        pass.set_vertex_buffer(1, self.instances.slice(..));
        let used = self
            .batches
            .iter()
            .filter(|b| b.count > 0 && !b.instances.is_empty());
        for batch in used {
            pass.set_vertex_buffer(0, batch.vertices.slice(..));
            pass.set_index_buffer(batch.indices.slice(..), wgpu::IndexFormat::Uint32);
            let mut instances = batch.instances.clone();
            if only_casting {
                instances.end = instances.start + batch.casting;
            }
            pass.draw_indexed(0..batch.count, 0, instances);
        }
    }
}

impl Batch {
    fn new(gpu: &Gpu, mesh: &Mesh, version: u64) -> Self {
        let buffer = |label, contents: &[u8], usage| {
            // Buffers cannot be empty.
            let contents = if contents.is_empty() {
                &[0; 64]
            } else {
                contents
            };
            gpu.device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some(label),
                    contents,
                    usage,
                })
        };
        Self {
            version,
            vertices: buffer("vertices", cast_slice(&mesh.vertices), Usage::VERTEX),
            indices: buffer("indices", cast_slice(&mesh.indices), Usage::INDEX),
            count: mesh.indices.len() as u32,
            bounds: if mesh.vertices.is_empty() {
                (Vec3::ZERO, Vec3::ZERO)
            } else {
                mesh.bounds()
            },
            instances: 0..0,
            casting: 0,
        }
    }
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
            glow: i.glow,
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
