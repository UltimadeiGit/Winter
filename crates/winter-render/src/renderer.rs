//! Draws a scene in three passes: shadow map, surfaces, then ink.

use std::{
    mem::{size_of, size_of_val},
    ops::Range,
    time::{Duration, Instant},
};

use bytemuck::{Pod, Zeroable, bytes_of, cast_slice};
use glam::{
    Mat4, Vec3,
    camera::rh::{proj::directx as proj, view},
};
use wgpu::{BufferUsages as Usage, TextureFormat as Format, util::DeviceExt};

use crate::{Camera, Error, Gpu, Image, Instance, Mesh, Scene, Vertex, gpu::read_texture};

const COLOR: Format = Format::Rgba8UnormSrgb;
const NORMAL: Format = Format::Rgba16Float;
const ID: Format = Format::R32Uint;
const DEPTH: Format = Format::Depth32Float;
const SHADOW_SIZE: u32 = 4096;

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
}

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
    _pad: [u32; 3],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct RawInstance {
    transform: [[f32; 4]; 4],
    color: [f32; 3],
    id: u32,
}

/// A mesh's place in the shared buffers, and its copies in the scene.
struct Batch {
    indices: Range<u32>,
    base_vertex: i32,
    instances: Range<u32>,
}

struct SceneBuffers {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    instances: wgpu::Buffer,
    /// One per mesh.
    batches: Vec<Batch>,
    mesh_boxes: Vec<(Vec3, Vec3)>,
    /// The sphere the shadow map covers.
    shadowed: (Vec3, f32),
    light_view_proj: Mat4,
    to_light: Vec3,
    background: Vec3,
}

/// Screen-sized textures, rebuilt when the output size changes.
struct Targets {
    output: (u32, u32),
    supersample: u32,
    color: wgpu::TextureView,
    normal: wgpu::TextureView,
    id: wgpu::TextureView,
    depth: wgpu::TextureView,
    ink_group: wgpu::BindGroup,
}

pub struct Renderer {
    pub settings: Settings,
    globals: wgpu::Buffer,
    ink_params: wgpu::Buffer,
    globals_group: wgpu::BindGroup,
    shadow_group: wgpu::BindGroup,
    shadow_map: wgpu::TextureView,
    shadow_pipeline: wgpu::RenderPipeline,
    scene_pipeline: wgpu::RenderPipeline,
    ink_pipeline: wgpu::RenderPipeline,
    scene: SceneBuffers,
    targets: Option<Targets>,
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

        let uniform = |label, size| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: size as u64,
                usage: Usage::UNIFORM | Usage::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let globals = uniform("globals", size_of::<Globals>());
        let ink_params = uniform("ink params", size_of::<InkParams>());

        let globals_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("globals"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let globals_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("globals"),
            layout: &globals_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: globals.as_entire_binding(),
            }],
        });

        let vertex_buffers = [
            Some(wgpu::VertexBufferLayout {
                array_stride: size_of::<Vertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3],
            }),
            Some(wgpu::VertexBufferLayout {
                array_stride: size_of::<RawInstance>() as u64,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &wgpu::vertex_attr_array![
                    2 => Float32x4, 3 => Float32x4, 4 => Float32x4, 5 => Float32x4,
                    6 => Float32x3, 7 => Uint32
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
            &[Some(&globals_layout), Some(&shadow_input_layout)],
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

        let scene_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("surfaces"),
            layout: Some(&scene_layout),
            vertex: wgpu::VertexState {
                module: &scene_shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &vertex_buffers,
            },
            primitive: wgpu::PrimitiveState {
                cull_mode: Some(wgpu::Face::Back),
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
        });
        let ink_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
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
        });

        let shadow_map = texture(gpu, "shadow map", (SHADOW_SIZE, SHADOW_SIZE), DEPTH);
        let shadow_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("shadow"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        let shadow_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("shadow"),
            layout: &shadow_input_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&shadow_map),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&shadow_sampler),
                },
            ],
        });

        Self {
            settings: Settings::default(),
            globals,
            ink_params,
            globals_group,
            shadow_group,
            shadow_map,
            shadow_pipeline,
            scene_pipeline,
            ink_pipeline,
            scene: SceneBuffers::new(gpu, scene),
            targets: None,
        }
    }

    /// Takes in changes to the scene. Moving, adding and removing instances is
    /// cheap; adding a mesh uploads all of them again.
    pub fn update(&mut self, gpu: &Gpu, scene: &Scene) {
        if self.scene.batches.len() == scene.meshes.len() {
            self.scene.update(gpu, scene);
        } else {
            self.scene = SceneBuffers::new(gpu, scene);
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
        gpu.queue.write_buffer(
            &self.globals,
            0,
            bytes_of(&Globals {
                view_proj: projection * world_to_view,
                light_view_proj: self.scene.light_view_proj,
                to_light: self.scene.to_light.extend(0.0).into(),
            }),
        );
        // A line covers both sides of an edge, so its radius is half its width.
        let radius = settings.line_width * 0.5 * supersample as f32 * size.1 as f32 / 1080.0;
        gpu.queue.write_buffer(
            &self.ink_params,
            0,
            bytes_of(&InkParams {
                background: self.scene.background.extend(1.0).into(),
                ink: settings.ink.extend(1.0).into(),
                near: camera.near,
                fog_distance: settings.fog_distance,
                line_radius: radius.round().max(1.0) as i32,
                supersample: supersample as i32,
                view: settings.view as u32,
                _pad: [0; 3],
            }),
        );

        if !matches!(&self.targets, Some(t) if t.output == size && t.supersample == supersample) {
            self.targets = Some(Targets::new(
                gpu,
                size,
                supersample,
                &self.ink_pipeline,
                &self.ink_params,
            ));
        }
        let targets = self.targets.as_ref().expect("targets were just created");

        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("shadow"),
                depth_stencil_attachment: Some(depth_attachment(&self.shadow_map, 1.0)),
                ..Default::default()
            });
            pass.set_pipeline(&self.shadow_pipeline);
            pass.set_bind_group(0, &self.globals_group, &[]);
            self.scene.draw(&mut pass);
        }
        {
            let clear = wgpu::Color::TRANSPARENT;
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("surfaces"),
                color_attachments: &[&targets.color, &targets.normal, &targets.id]
                    .map(|view| Some(color_attachment(view, clear))),
                depth_stencil_attachment: Some(depth_attachment(&targets.depth, 0.0)),
                ..Default::default()
            });
            pass.set_pipeline(&self.scene_pipeline);
            pass.set_bind_group(0, &self.globals_group, &[]);
            pass.set_bind_group(1, &self.shadow_group, &[]);
            self.scene.draw(&mut pass);
        }
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("ink"),
                color_attachments: &[Some(color_attachment(output, wgpu::Color::BLACK))],
                ..Default::default()
            });
            pass.set_pipeline(&self.ink_pipeline);
            pass.set_bind_group(0, &targets.ink_group, &[]);
            pass.draw(0..3, 0..1);
        }
        gpu.queue.submit([encoder.finish()]);
    }
}

impl SceneBuffers {
    fn new(gpu: &Gpu, scene: &Scene) -> Self {
        let mut vertices: Vec<Vertex> = Vec::new();
        let mut indices: Vec<u32> = Vec::new();
        let mut batches = Vec::new();
        for mesh in &scene.meshes {
            let start = indices.len() as u32;
            batches.push(Batch {
                indices: start..start + mesh.indices.len() as u32,
                base_vertex: vertices.len() as i32,
                instances: 0..0,
            });
            vertices.extend(&mesh.vertices);
            indices.extend(&mesh.indices);
        }
        // Buffers cannot be empty.
        if indices.is_empty() {
            vertices.push(Vertex::zeroed());
            indices.push(0);
        }
        let buffer = |label, contents, usage| {
            gpu.device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some(label),
                    contents,
                    usage,
                })
        };
        let mut buffers = Self {
            vertices: buffer("vertices", cast_slice(&vertices), Usage::VERTEX),
            indices: buffer("indices", cast_slice(&indices), Usage::INDEX),
            instances: instance_buffer(gpu, scene.instances.len()),
            batches,
            mesh_boxes: scene.meshes.iter().map(Mesh::bounds).collect(),
            shadowed: (Vec3::ZERO, 0.0),
            light_view_proj: Mat4::IDENTITY,
            to_light: Vec3::ZERO,
            background: Vec3::ZERO,
        };
        buffers.update(gpu, scene);
        buffers
    }

    fn update(&mut self, gpu: &Gpu, scene: &Scene) {
        let mut sorted: Vec<&Instance> = scene.instances.iter().collect();
        sorted.sort_by_key(|i| i.mesh.0);
        let raw: Vec<RawInstance> = sorted.iter().map(|i| RawInstance::from(*i)).collect();
        let mut start = 0;
        for (m, batch) in self.batches.iter_mut().enumerate() {
            let count = sorted[start..].partition_point(|i| i.mesh.0 as usize <= m);
            batch.instances = start as u32..(start + count) as u32;
            start += count;
        }
        if self.instances.size() < size_of_val(raw.as_slice()) as u64 {
            // Room to grow, so a steady trickle of new instances stays cheap.
            self.instances = instance_buffer(gpu, raw.len() * 2);
        }
        gpu.queue.write_buffer(&self.instances, 0, cast_slice(&raw));

        self.background = scene.background;
        let to_light = -scene.light.normalize();
        let (centre, radius) = scene.bounds(&self.mesh_boxes);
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

    fn draw(&self, pass: &mut wgpu::RenderPass) {
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_vertex_buffer(1, self.instances.slice(..));
        pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint32);
        for batch in self.batches.iter().filter(|b| !b.instances.is_empty()) {
            pass.draw_indexed(
                batch.indices.clone(),
                batch.base_vertex,
                batch.instances.clone(),
            );
        }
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
    fn new(
        gpu: &Gpu,
        output: (u32, u32),
        supersample: u32,
        ink: &wgpu::RenderPipeline,
        params: &wgpu::Buffer,
    ) -> Self {
        let size = (output.0 * supersample, output.1 * supersample);
        let color = texture(gpu, "color", size, COLOR);
        let normal = texture(gpu, "normal", size, NORMAL);
        let id = texture(gpu, "id", size, ID);
        let depth = texture(gpu, "depth", size, DEPTH);
        let view = |binding, view| wgpu::BindGroupEntry {
            binding,
            resource: wgpu::BindingResource::TextureView(view),
        };
        let ink_group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ink"),
            layout: &ink.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: params.as_entire_binding(),
                },
                view(1, &color),
                view(2, &normal),
                view(3, &id),
                view(4, &depth),
            ],
        });
        Self {
            output,
            supersample,
            color,
            normal,
            id,
            depth,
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
