//! Flat pictures: sprites lit by lamps, with shadows, for games seen from above or
//! from the side. They are drawn at the size of their own pixels and then enlarged.

use std::{mem::size_of, num::NonZeroU64, sync::Arc};

use bytemuck::{Pod, Zeroable, bytes_of, cast_slice};
use glam::{Vec2, Vec3, Vec4};
use wgpu::{BufferUsages as Usage, TextureFormat as Format};

use crate::Gpu;

/// The most lamps that can light a flat picture.
pub const MAX_FLAT_LAMPS: usize = 32;

const COLOR: Format = Format::Rgba8UnormSrgb;
const NORMAL: Format = Format::Rgba8Unorm;
const CASTER: Format = Format::R8Unorm;
const SEED: Format = Format::Rg32Float;
const FIELD: Format = Format::R16Float;
/// Pictures are kept together on a sheet this wide.
const SHEET: u32 = 1024;
/// Pixels drawn past each edge, so that the view can move by less than one.
const MARGIN: u32 = 1;
/// The most pixels past each edge where walls are looked for, between the screen and a lamp
/// that is not on it, and how many are added at a time.
const FAR: f32 = 256.0;
const MORE: f32 = 64.0;
/// What a normal map has where a surface faces the viewer.
const LEVEL: [u8; 4] = [128, 128, 255, 255];
/// Distance between the uniforms of one step of the flood and the next.
const STRIDE: u64 = 256;
const MAX_STEPS: u64 = 14;

/// An 8-bit image, from the top left.
#[derive(Clone, Debug, Default)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    /// sRGB with alpha.
    pub colors: Vec<u8>,
    /// Which way each pixel faces, as normal maps have it. Empty if all are level.
    pub normals: Vec<u8>,
}

impl Picture {
    /// One pixel of white, for plain shapes.
    pub fn white() -> Self {
        Self {
            width: 1,
            height: 1,
            colors: vec![255; 4],
            normals: Vec::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PictureId(u32);

/// Part of a picture, somewhere in the world.
#[derive(Clone, Copy, Debug)]
pub struct Sprite {
    pub picture: PictureId,
    /// In pixels: left, top, width and height.
    pub part: [u16; 4],
    /// Bottom left, bottom right, top left, top right.
    pub corners: [Vec2; 4],
    /// Linear RGB added to its own colours.
    pub tint: Vec3,
    /// At 0 it is not seen, but can still cast a shadow.
    pub alpha: f32,
    /// Lamps light its edges.
    pub edges: bool,
    /// Lamps light it as its normals say.
    pub bumps: bool,
    pub shadow: bool,
}

impl Sprite {
    /// With its middle at a place, turned anticlockwise, in radians.
    pub fn new(picture: PictureId, part: [u16; 4], at: Vec2, size: Vec2, turn: f32) -> Self {
        let turn = Vec2::from_angle(turn);
        let corner = |x, y| at + turn.rotate(size * Vec2::new(x, y) * 0.5);
        Self {
            picture,
            part,
            corners: [
                corner(-1.0, -1.0),
                corner(1.0, -1.0),
                corner(-1.0, 1.0),
                corner(1.0, 1.0),
            ],
            tint: Vec3::ZERO,
            alpha: 1.0,
            edges: false,
            bumps: false,
            shadow: false,
        }
    }

    /// Moves what is above its middle sideways, and what is below the other way.
    pub fn lean(mut self, amount: f32) -> Self {
        let middle = (self.corners[0].y + self.corners[3].y) * 0.5;
        for corner in &mut self.corners {
            corner.x += (corner.y - middle) * amount;
        }
        self
    }

    pub fn flip(mut self) -> Self {
        self.corners.swap(0, 1);
        self.corners.swap(2, 3);
        self
    }
}

/// Part of a picture that lies over everything else, such as a heart or a letter. No lamp
/// lights it, and it is as sharp as the screen. Up is positive.
#[derive(Clone, Copy, Debug)]
pub struct Over {
    pub picture: PictureId,
    /// In pixels: left, top, width and height.
    pub part: [u16; 4],
    /// What its corners are measured from: the middle of the screen is at 0 and its edges
    /// are at 1 and -1.
    pub anchor: Vec2,
    /// Bottom left, bottom right, top left, top right, in units of [`Flat::over_height`].
    pub corners: [Vec2; 4],
    /// Linear RGB with alpha, which its own colours are multiplied by.
    pub color: Vec4,
    /// For what is not made of square pixels.
    pub smooth: bool,
    pub mask: Option<Mask>,
}

/// Something is only seen where part of a picture is.
#[derive(Clone, Copy, Debug)]
pub struct Mask {
    pub picture: PictureId,
    pub part: [u16; 4],
    /// Its bottom left and top right, measured like what it covers.
    pub low: Vec2,
    pub high: Vec2,
}

impl Over {
    /// With its middle at a place, turned anticlockwise, in radians.
    pub fn new(sprite: Sprite, anchor: Vec2) -> Self {
        Self {
            picture: sprite.picture,
            part: sprite.part,
            anchor,
            corners: sprite.corners,
            color: Vec4::ONE,
            smooth: false,
            mask: None,
        }
    }
}

/// A colour that comes in from the edges of the screen.
#[derive(Clone, Copy, Debug)]
pub struct Vignette {
    /// Linear RGB.
    pub color: Vec3,
    /// From 0 to 1.
    pub strength: f32,
    /// How far from the middle it begins and is at its strongest, in heights of the screen.
    pub begins: f32,
    pub ends: f32,
    /// Another number gives other grain.
    pub seed: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct FlatLamp {
    pub at: Vec2,
    /// Linear RGB.
    pub color: Vec3,
    /// How far its light goes.
    pub range: f32,
    pub strength: f32,
    /// How large the lamp is, which softens shadows. Without it there are none.
    pub radius: Option<f32>,
}

#[derive(Clone, Debug)]
pub struct Flat {
    pictures: Vec<Arc<Picture>>,
    /// From the back to the front.
    pub sprites: Vec<Sprite>,
    pub lamps: Vec<FlatLamp>,
    /// Linear RGB.
    pub ambient: Vec3,
    pub background: Vec3,
    /// What is in the middle of the screen.
    pub centre: Vec2,
    /// How many pixels of the picture fit the height of the screen.
    pub height: u32,
    pub pixels_per_unit: f32,
    pub zoom: f32,
    /// From 0 to less than 1.
    pub contrast: f32,
    /// How much of the lamps' colour the brightest places take on.
    pub glare: f32,
    /// What lies over all of that, from the back to the front.
    pub over: Vec<Over>,
    /// How many of its units fit the height of the screen.
    pub over_height: f32,
    pub vignette: Option<Vignette>,
}

impl Default for Flat {
    fn default() -> Self {
        Self {
            pictures: Vec::new(),
            sprites: Vec::new(),
            lamps: Vec::new(),
            ambient: Vec3::ONE,
            background: Vec3::ZERO,
            centre: Vec2::ZERO,
            height: 270,
            pixels_per_unit: 100.0,
            zoom: 1.0,
            contrast: 0.1,
            glare: 0.05,
            over: Vec::new(),
            over_height: 270.0,
            vignette: None,
        }
    }
}

impl Flat {
    pub fn add_picture(&mut self, picture: Picture) -> PictureId {
        self.pictures.push(Arc::new(picture));
        PictureId(self.pictures.len() as u32 - 1)
    }

    /// Puts another picture in the place of one.
    pub fn set_picture(&mut self, id: PictureId, picture: Picture) {
        self.pictures[id.0 as usize] = Arc::new(picture);
    }

    pub fn picture(&self, id: PictureId) -> &Picture {
        &self.pictures[id.0 as usize]
    }

    /// All of a picture at its natural size.
    pub fn sprite(&self, id: PictureId, at: Vec2, turn: f32) -> Sprite {
        let picture = self.picture(id);
        let size = Vec2::new(picture.width as f32, picture.height as f32) / self.pixels_per_unit;
        let part = [0, 0, picture.width as u16, picture.height as u16];
        Sprite::new(id, part, at, size, turn)
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct RawLamp {
    color: [f32; 3],
    range: f32,
    at: [f32; 2],
    strength: f32,
    radius: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct RawView {
    low: [f32; 2],
    pixel: f32,
    lamps: f32,
    size: [f32; 2],
    shown: [f32; 2],
    ambient: [f32; 3],
    zoom: f32,
    middle: [f32; 2],
    contrast: f32,
    glare: f32,
    background: [f32; 4],
    vignette: [f32; 4],
    /// Where the vignette begins and ends, its grain, and nothing.
    rim: [f32; 4],
    /// Half the size of the screen, for what lies over everything.
    half: [f32; 2],
    nothing: [f32; 2],
    lamp: [RawLamp; MAX_FLAT_LAMPS],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct RawSprite {
    corners: [[f32; 2]; 4],
    part: [f32; 4],
    tint: [f32; 4],
    kind: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct RawOver {
    corners: [[f32; 2]; 4],
    part: [f32; 4],
    color: [f32; 4],
    /// Then whether it is smooth, and whether there is a mask.
    anchor: [f32; 4],
    mask: [f32; 4],
    place: [f32; 4],
}

/// What does not depend on the size of the screen.
pub(crate) struct FlatRenderer {
    view: wgpu::Buffer,
    view_group: wgpu::BindGroup,
    sprite_pipeline: wgpu::RenderPipeline,
    seed: wgpu::RenderPipeline,
    flood: wgpu::RenderPipeline,
    distance: wgpu::RenderPipeline,
    light: wgpu::RenderPipeline,
    enlarge: wgpu::RenderPipeline,
    over: wgpu::RenderPipeline,
    overs: wgpu::Buffer,
    over_count: u32,
    steps: wgpu::Buffer,
    sampler: wgpu::Sampler,
    sheet: Sheet,
    instances: wgpu::Buffer,
    count: u32,
    raw: Vec<RawSprite>,
    shown: Shown,
    targets: Option<Targets>,
}

/// Every picture, side by side.
struct Sheet {
    pictures: Vec<Arc<Picture>>,
    /// Where each of them is.
    places: Vec<[u32; 2]>,
    group: wgpu::BindGroup,
    over_group: wgpu::BindGroup,
}

/// What the last update asked for.
struct Shown {
    centre: Vec2,
    height: u32,
    pixels_per_unit: f32,
    over_height: f32,
    view: RawView,
}

impl Shown {
    /// How many pixels past the edges of a picture of this size there may be walls that keep
    /// light out of it.
    fn beyond(&self, size: Vec2) -> u32 {
        let lamps = &self.view.lamp[..self.view.lamps as usize];
        let casting = lamps.iter().filter(|l| l.radius >= 0.0);
        let far = casting.map(|lamp| {
            let from_middle = (Vec2::from(lamp.at) - self.centre) * self.pixels_per_unit;
            let past = (from_middle.abs() - size * 0.5).max(Vec2::ZERO);
            let reaches = past.length() < lamp.range * self.pixels_per_unit;
            if reaches { past.max_element() } else { 0.0 }
        });
        let far = far.fold(0.0, f32::max).min(FAR);
        ((far / MORE).ceil() * MORE) as u32
    }
}

struct Targets {
    size: (u32, u32),
    color: wgpu::TextureView,
    normal: wgpu::TextureView,
    caster: wgpu::TextureView,
    seeds: [wgpu::TextureView; 2],
    field: wgpu::TextureView,
    lit: wgpu::TextureView,
    seed_group: wgpu::BindGroup,
    /// One that reads each of the seeds.
    flood_groups: [wgpu::BindGroup; 2],
    distance_groups: [wgpu::BindGroup; 2],
    light_group: wgpu::BindGroup,
    enlarge_group: wgpu::BindGroup,
}

impl FlatRenderer {
    pub fn new(gpu: &Gpu, output: Format) -> Self {
        let device = &gpu.device;
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("flat"),
            source: wgpu::ShaderSource::Wgsl(include_str!("flat.wgsl").into()),
        });
        let uniform = |label, size| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: Usage::UNIFORM | Usage::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let entry = |binding, visibility, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility,
            ty,
            count: None,
        };
        let numbers = |dynamic, size: usize| wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: dynamic,
            min_binding_size: NonZeroU64::new(size as u64),
        };
        let fragment = wgpu::ShaderStages::FRAGMENT;
        let texture = |binding, filterable| {
            let ty = wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            };
            entry(binding, fragment, ty)
        };
        let sampling = |binding| {
            let ty = wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering);
            entry(binding, fragment, ty)
        };
        let layout = |label, entries: &[wgpu::BindGroupLayoutEntry]| {
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some(label),
                entries,
            })
        };
        let both = wgpu::ShaderStages::VERTEX_FRAGMENT;
        let view_layout = layout(
            "flat view",
            &[entry(0, both, numbers(false, size_of::<RawView>()))],
        );
        let sheet_layout = layout("flat sheet", &[texture(0, true), texture(1, true)]);
        let seed_layout = layout("flat casters", &[texture(0, true)]);
        let flood_layout = layout(
            "flat flood",
            &[texture(0, false), entry(1, fragment, numbers(true, 16))],
        );
        let distance_layout = layout("flat distance", &[texture(0, false), texture(2, true)]);
        let light_layout = layout(
            "flat light",
            &[
                texture(0, true),
                texture(1, true),
                texture(2, true),
                sampling(3),
            ],
        );
        let enlarge_layout = layout("flat enlargement", &[texture(0, true), sampling(1)]);

        let over = |color, alpha| Some(wgpu::BlendState { color, alpha });
        let alpha = wgpu::BlendState::ALPHA_BLENDING;
        let most = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Max,
        };
        let pipeline = |own: &wgpu::BindGroupLayout,
                        [vertex, fragment]: [&str; 2],
                        buffers: &[Option<wgpu::VertexBufferLayout>],
                        targets: &[(Format, Option<wgpu::BlendState>)]| {
            let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some(fragment),
                bind_group_layouts: &[Some(&view_layout), Some(own)],
                immediate_size: 0,
            });
            let targets: Vec<_> = (targets.iter())
                .map(|&(format, blend)| {
                    Some(wgpu::ColorTargetState {
                        format,
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })
                })
                .collect();
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(fragment),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some(vertex),
                    compilation_options: Default::default(),
                    buffers,
                },
                primitive: wgpu::PrimitiveState {
                    topology: if buffers.is_empty() {
                        wgpu::PrimitiveTopology::TriangleList
                    } else {
                        wgpu::PrimitiveTopology::TriangleStrip
                    },
                    ..Default::default()
                },
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(fragment),
                    compilation_options: Default::default(),
                    targets: &targets,
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let sprites = [Some(wgpu::VertexBufferLayout {
            array_stride: size_of::<RawSprite>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &wgpu::vertex_attr_array![
                0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Uint32
            ],
        })];
        let blend = over(alpha.color, alpha.alpha);
        let sprite_pipeline = pipeline(
            &sheet_layout,
            ["vs_sprite", "fs_sprite"],
            &sprites,
            &[(COLOR, blend), (NORMAL, blend), (CASTER, over(most, most))],
        );
        let screen =
            |own, fragment, format| pipeline(own, ["vs_screen", fragment], &[], &[(format, None)]);
        let seed = screen(&seed_layout, "fs_seed", SEED);
        let flood = screen(&flood_layout, "fs_flood", SEED);
        let distance = screen(&distance_layout, "fs_distance", FIELD);
        let light = screen(&light_layout, "fs_light", COLOR);
        let enlarge = pipeline(
            &enlarge_layout,
            ["vs_enlarge", "fs_enlarge"],
            &[],
            &[(output, None)],
        );

        let overs = [Some(wgpu::VertexBufferLayout {
            array_stride: size_of::<RawOver>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &wgpu::vertex_attr_array![
                0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4,
                5 => Float32x4, 6 => Float32x4
            ],
        })];
        let over = pipeline(
            &enlarge_layout,
            ["vs_over", "fs_over"],
            &overs,
            &[(output, Some(alpha))],
        );
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("flat"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        let view = uniform("flat view", size_of::<RawView>() as u64);
        let steps = uniform("flat steps", STRIDE * MAX_STEPS);
        for step in 0..MAX_STEPS {
            gpu.queue
                .write_buffer(&steps, step * STRIDE, bytes_of(&[1i32 << step, 0, 0, 0]));
        }
        Self {
            view_group: device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("flat view"),
                layout: &view_layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: view.as_entire_binding(),
                }],
            }),
            view,
            sheet: Sheet::new(gpu, Vec::new(), [&sprite_pipeline, &over], &sampler),
            sprite_pipeline,
            seed,
            flood,
            distance,
            light,
            enlarge,
            over,
            overs: instance_buffer(gpu, size_of::<RawOver>()),
            over_count: 0,
            steps,
            sampler,
            instances: instance_buffer(gpu, size_of::<RawSprite>()),
            count: 0,
            raw: Vec::new(),
            shown: Shown {
                centre: Vec2::ZERO,
                height: 1,
                pixels_per_unit: 1.0,
                over_height: 1.0,
                view: RawView::zeroed(),
            },
            targets: None,
        }
    }

    pub fn update(&mut self, gpu: &Gpu, flat: &Flat) {
        let same = self.sheet.pictures.len() == flat.pictures.len()
            && (self.sheet.pictures.iter().zip(&flat.pictures)).all(|(a, b)| Arc::ptr_eq(a, b));
        if !same {
            self.sheet = Sheet::new(
                gpu,
                flat.pictures.clone(),
                [&self.sprite_pipeline, &self.over],
                &self.sampler,
            );
        }
        self.raw.clear();
        self.raw.extend(flat.sprites.iter().map(|s| RawSprite {
            corners: s.corners.map(Into::into),
            part: self.sheet.place(s.picture, s.part),
            tint: s.tint.extend(s.alpha).into(),
            kind: u32::from(s.edges) | u32::from(s.bumps) << 1 | u32::from(s.shadow) << 2,
        }));
        let bytes: &[u8] = cast_slice(&self.raw);
        if self.instances.size() < bytes.len() as u64 {
            self.instances = instance_buffer(gpu, bytes.len() * 2);
        }
        gpu.queue.write_buffer(&self.instances, 0, bytes);
        self.count = self.raw.len() as u32;
        let overs = flat.over.iter().map(|o| RawOver {
            corners: o.corners.map(Into::into),
            part: self.sheet.place(o.picture, o.part),
            color: o.color.into(),
            anchor: [
                o.anchor.x,
                o.anchor.y,
                f32::from(o.smooth),
                f32::from(o.mask.is_some()),
            ],
            mask: (o.mask).map_or([0.0; 4], |m| self.sheet.place(m.picture, m.part)),
            place: (o.mask).map_or([0.0; 4], |m| [m.low.x, m.low.y, m.high.x, m.high.y]),
        });
        let overs: Vec<_> = overs.collect();
        let bytes: &[u8] = cast_slice(&overs);
        if self.overs.size() < bytes.len() as u64 {
            self.overs = instance_buffer(gpu, bytes.len() * 2);
        }
        gpu.queue.write_buffer(&self.overs, 0, bytes);
        self.over_count = overs.len() as u32;

        let mut view = RawView::zeroed();
        view.lamps = flat.lamps.len().min(MAX_FLAT_LAMPS) as f32;
        for (raw, lamp) in view.lamp.iter_mut().zip(&flat.lamps) {
            *raw = RawLamp {
                color: lamp.color.into(),
                range: lamp.range,
                at: lamp.at.into(),
                strength: lamp.strength,
                radius: lamp.radius.unwrap_or(-1.0),
            };
        }
        view.ambient = flat.ambient.into();
        view.zoom = flat.zoom.max(1.0);
        view.contrast = flat.contrast;
        view.glare = flat.glare;
        view.background = flat.background.extend(1.0).into();
        if let Some(v) = flat.vignette {
            view.vignette = v.color.extend(v.strength).into();
            view.rim = [v.begins, v.ends, v.seed, 0.0];
        }
        self.shown = Shown {
            centre: flat.centre,
            height: flat.height.max(1),
            pixels_per_unit: flat.pixels_per_unit,
            over_height: flat.over_height,
            view,
        };
    }

    pub fn draw(&mut self, gpu: &Gpu, output: &wgpu::TextureView, size: (u32, u32)) {
        let shown = &mut self.shown;
        let height = shown.height as f32;
        let width = height * size.0 as f32 / size.1 as f32;
        let margin = MARGIN + shown.beyond(Vec2::new(width, height));
        let own = (width.ceil() as u32 + 2 * margin, shown.height + 2 * margin);
        if self.targets.as_ref().is_none_or(|t| t.size != own) {
            self.targets = Some(Targets::new(gpu, own, self));
        }
        let shown = &mut self.shown;
        let targets = self.targets.as_ref().expect("just made");

        // The picture only moves by whole pixels, and the rest is made up for when
        // it is enlarged. Otherwise still things would shimmer as the view moves.
        let extent = Vec2::new(own.0 as f32, own.1 as f32);
        let pixel = 1.0 / shown.pixels_per_unit;
        let low = shown.centre / pixel - extent * 0.5;
        let whole = (low + 0.5).floor();
        let rest = low - whole;
        shown.view.low = (whole * pixel).into();
        shown.view.pixel = pixel;
        shown.view.size = extent.into();
        shown.view.shown = [width, height];
        let up = shown.over_height * 0.5;
        shown.view.half = [up * size.0 as f32 / size.1 as f32, up];
        shown.view.middle = (extent * 0.5 + rest * Vec2::new(1.0, -1.0)).into();
        gpu.queue.write_buffer(&self.view, 0, bytes_of(&shown.view));

        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        {
            let [r, g, b, _] = shown.view.background.map(f64::from);
            let level = wgpu::Color {
                r: 0.5,
                g: 0.5,
                b: 0.0,
                a: 1.0,
            };
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("sprites"),
                color_attachments: &[
                    attachment(&targets.color, wgpu::Color { r, g, b, a: 1.0 }),
                    attachment(&targets.normal, level),
                    attachment(&targets.caster, wgpu::Color::TRANSPARENT),
                ],
                ..Default::default()
            });
            pass.set_pipeline(&self.sprite_pipeline);
            pass.set_bind_group(0, &self.view_group, &[]);
            pass.set_bind_group(1, &self.sheet.group, &[]);
            pass.set_vertex_buffer(0, self.instances.slice(..));
            pass.draw(0..4, 0..self.count);
        }
        // Only what may be seen is lit. The rest is there for its shadows.
        let seen = [
            margin - MARGIN,
            own.0 - 2 * (margin - MARGIN),
            own.1 - 2 * (margin - MARGIN),
        ];
        let mut screen = |pipeline, group, offsets: &[u32], target, seen: Option<[u32; 3]>| {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("flat"),
                color_attachments: &[attachment(target, wgpu::Color::BLACK)],
                ..Default::default()
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &self.view_group, &[]);
            pass.set_bind_group(1, group, offsets);
            if let Some([edge, width, height]) = seen {
                pass.set_scissor_rect(edge, edge, width, height);
            }
            pass.draw(0..3, 0..1);
        };
        // Nothing casts a shadow unless there is a lamp to cast it.
        let lamps = &shown.view.lamp[..shown.view.lamps as usize];
        let mut last = 0;
        if lamps.iter().any(|l| l.radius >= 0.0) {
            screen(
                &self.seed,
                &targets.seed_group,
                &[],
                &targets.seeds[0],
                None,
            );
            let largest = own.0.max(own.1).next_power_of_two().ilog2();
            for step in (0..largest).rev() {
                let offset = step * STRIDE as u32;
                let next = 1 - last;
                screen(
                    &self.flood,
                    &targets.flood_groups[last],
                    &[offset],
                    &targets.seeds[next],
                    None,
                );
                last = next;
            }
            let group = &targets.distance_groups[last];
            screen(&self.distance, group, &[], &targets.field, None);
        }
        screen(
            &self.light,
            &targets.light_group,
            &[],
            &targets.lit,
            Some(seen),
        );
        screen(&self.enlarge, &targets.enlarge_group, &[], output, None);
        if self.over_count > 0 {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("over everything"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: output,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.over);
            pass.set_bind_group(0, &self.view_group, &[]);
            pass.set_bind_group(1, &self.sheet.over_group, &[]);
            pass.set_vertex_buffer(0, self.overs.slice(..));
            pass.draw(0..4, 0..self.over_count);
        }
        gpu.queue.submit([encoder.finish()]);
    }
}

impl Sheet {
    /// Where part of a picture is on the sheet.
    fn place(&self, picture: PictureId, part: [u16; 4]) -> [f32; 4] {
        let [left, top] = self.places[picture.0 as usize].map(|n| n as f32);
        let [x, y, w, h] = part.map(f32::from);
        [left + x, top + y, w, h]
    }

    fn new(
        gpu: &Gpu,
        pictures: Vec<Arc<Picture>>,
        [pipeline, over]: [&wgpu::RenderPipeline; 2],
        sampler: &wgpu::Sampler,
    ) -> Self {
        // In rows, the tallest first.
        let mut order: Vec<usize> = (0..pictures.len()).collect();
        order.sort_by_key(|&i| std::cmp::Reverse(pictures[i].height));
        let width = (pictures.iter().map(|p| p.width).max()).map_or(SHEET, |w| w.max(SHEET));
        let mut places = vec![[0, 0]; pictures.len()];
        let (mut x, mut y, mut row) = (0, 0, 0);
        for i in order {
            let picture = &pictures[i];
            if x + picture.width > width {
                (x, y) = (0, y + row);
                row = 0;
            }
            places[i] = [x, y];
            x += picture.width;
            row = row.max(picture.height);
        }
        let size = (width, (y + row).max(1));
        let usage = wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST;
        let colors = texture(gpu, "flat colors", size, COLOR, usage);
        let normals = texture(gpu, "flat normals", size, NORMAL, usage);
        for (picture, [x, y]) in pictures.iter().zip(&places) {
            let level;
            let facing = if picture.normals.is_empty() {
                level = LEVEL.repeat((picture.width * picture.height) as usize);
                &level
            } else {
                &picture.normals
            };
            for (texture, pixels) in [(&colors, &picture.colors), (&normals, facing)] {
                gpu.queue.write_texture(
                    wgpu::TexelCopyTextureInfo {
                        texture,
                        mip_level: 0,
                        origin: wgpu::Origin3d { x: *x, y: *y, z: 0 },
                        aspect: wgpu::TextureAspect::All,
                    },
                    pixels,
                    wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(picture.width * 4),
                        rows_per_image: None,
                    },
                    wgpu::Extent3d {
                        width: picture.width,
                        height: picture.height,
                        depth_or_array_layers: 1,
                    },
                );
            }
        }
        let [colors, normals] = [colors, normals].map(|t| t.create_view(&Default::default()));
        Self {
            group: gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("flat sheet"),
                layout: &pipeline.get_bind_group_layout(1),
                entries: &[view_entry(0, &colors), view_entry(1, &normals)],
            }),
            over_group: gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("flat sheet"),
                layout: &over.get_bind_group_layout(1),
                entries: &[
                    view_entry(0, &colors),
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(sampler),
                    },
                ],
            }),
            pictures,
            places,
        }
    }
}

impl Targets {
    fn new(gpu: &Gpu, size: (u32, u32), all: &FlatRenderer) -> Self {
        let usage = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING;
        let target = |label, format| {
            texture(gpu, label, size, format, usage).create_view(&Default::default())
        };
        let group = |pipeline: &wgpu::RenderPipeline, entries: &[wgpu::BindGroupEntry]| {
            gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("flat"),
                layout: &pipeline.get_bind_group_layout(1),
                entries,
            })
        };
        let sampler = |binding| wgpu::BindGroupEntry {
            binding,
            resource: wgpu::BindingResource::Sampler(&all.sampler),
        };
        let step = wgpu::BindGroupEntry {
            binding: 1,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: &all.steps,
                offset: 0,
                size: NonZeroU64::new(16),
            }),
        };
        let color = target("flat color", COLOR);
        let normal = target("flat normal", NORMAL);
        let caster = target("flat casters", CASTER);
        let seeds = [target("flat seeds", SEED), target("flat seeds", SEED)];
        let field = target("flat field", FIELD);
        let lit = target("flat lit", COLOR);
        Self {
            size,
            seed_group: group(&all.seed, &[view_entry(0, &caster)]),
            flood_groups: [0, 1]
                .map(|i| group(&all.flood, &[view_entry(0, &seeds[i]), step.clone()])),
            distance_groups: [0, 1].map(|i| {
                group(
                    &all.distance,
                    &[view_entry(0, &seeds[i]), view_entry(2, &caster)],
                )
            }),
            light_group: group(
                &all.light,
                &[
                    view_entry(0, &color),
                    view_entry(1, &normal),
                    view_entry(2, &field),
                    sampler(3),
                ],
            ),
            enlarge_group: group(&all.enlarge, &[view_entry(0, &lit), sampler(1)]),
            color,
            normal,
            caster,
            seeds,
            field,
            lit,
        }
    }
}

fn view_entry(binding: u32, view: &wgpu::TextureView) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry {
        binding,
        resource: wgpu::BindingResource::TextureView(view),
    }
}

fn attachment(
    view: &wgpu::TextureView,
    clear: wgpu::Color,
) -> Option<wgpu::RenderPassColorAttachment<'_>> {
    Some(wgpu::RenderPassColorAttachment {
        view,
        depth_slice: None,
        resolve_target: None,
        ops: wgpu::Operations {
            load: wgpu::LoadOp::Clear(clear),
            store: wgpu::StoreOp::Store,
        },
    })
}

fn instance_buffer(gpu: &Gpu, size: usize) -> wgpu::Buffer {
    gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("flat sprites"),
        size: size as u64,
        usage: Usage::VERTEX | Usage::COPY_DST,
        mapped_at_creation: false,
    })
}

fn texture(
    gpu: &Gpu,
    label: &str,
    size: (u32, u32),
    format: Format,
    usage: wgpu::TextureUsages,
) -> wgpu::Texture {
    gpu.device.create_texture(&wgpu::TextureDescriptor {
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
        usage,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}
