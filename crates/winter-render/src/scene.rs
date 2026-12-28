//! What to draw. Scenes know nothing about the GPU.

use std::{
    collections::VecDeque,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};

use glam::{
    Mat4, Vec2, Vec3, Vec4,
    camera::rh::{proj::directx as proj, view},
};

use crate::{Flat, Media, Mesh, Patch};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MeshId(pub(crate) u32);

/// A mesh placed in the world.
#[derive(Clone, Copy, Debug)]
pub struct Instance {
    pub mesh: MeshId,
    pub transform: Mat4,
    /// Linear RGB.
    pub color: Vec3,
    /// Outlines are drawn where this changes, so parts sharing a value read as
    /// one object. 24 bits; 0 is reserved for the background.
    pub object: u32,
    /// What the surface is made of. The game decides what each value means.
    pub surface: u8,
    /// How much of the colour shows without any light, from 0 to 1.
    pub glow: f32,
    pub shadow: bool,
    /// Shows what is seen through one of the scene's windows instead.
    pub window: Option<u8>,
    /// Laid thinly over what is behind it, like a wash of paint, and this
    /// strongly, from 0 to 1. The alpha of each vertex says how much it covers
    /// there. No light falls on it. Washes come after everything solid, in the
    /// order of the list, and cast no shadows. Finishes see only their colour.
    pub wash: Option<f32>,
}

impl Instance {
    /// Something plain: white, unlit by itself.
    pub fn new(mesh: MeshId, transform: Mat4, object: u32) -> Self {
        Self {
            mesh,
            transform,
            color: Vec3::ONE,
            object,
            surface: 0,
            glow: 0.0,
            shadow: true,
            window: None,
            wash: None,
        }
    }
}

/// The most windows and lamps a scene can have.
pub const MAX_WINDOWS: usize = 3;
pub const MAX_LAMPS: usize = 8;

/// A view of somewhere else, shown by the surfaces that name it: a mirror, or a
/// way through to another place. Windows seen through windows stay plain.
#[derive(Clone, Copy, Debug)]
pub struct Window {
    /// Takes what is seen to where it appears. A reflection, for a mirror.
    pub through: Mat4,
    /// Only what is on the front of this plane is seen: `xyz · p + w >= 0`.
    pub clip: Vec4,
    /// Look into the scene beyond, and not this one.
    pub beyond: bool,
    /// How much of the view shows over the surface's own colour.
    pub strength: f32,
    /// How far ripples bend the view.
    pub ripple: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    pub position: Vec3,
    pub reach: f32,
}

/// Bends the view of what is behind it, and is black in the middle.
#[derive(Clone, Copy, Debug)]
pub struct Hole {
    pub position: Vec3,
    /// Of the black part.
    pub radius: f32,
}

/// A mesh, and how it came to be from earlier versions of it.
#[derive(Clone, Debug)]
pub(crate) struct Stored {
    pub mesh: Arc<Mesh>,
    /// No other version of any mesh has the same number.
    pub version: u64,
    /// The latest changes, oldest first.
    pub patches: VecDeque<Step>,
}

#[derive(Clone, Debug)]
pub(crate) struct Step {
    /// The version it was applied to.
    pub from: u64,
    pub patch: Arc<Patch>,
}

/// How many patches are kept for renderers that have fallen behind.
const KEPT: usize = 64;

#[derive(Clone, Debug)]
pub struct Scene {
    pub(crate) meshes: Vec<Stored>,
    pub instances: Vec<Instance>,
    /// Direction the light travels.
    pub light: Vec3,
    /// Linear RGB. Distant objects fade towards it.
    pub background: Vec3,
    /// Whether to draw ink lines.
    pub outlines: bool,
    /// Draws each surface in a medium of its own.
    pub media: Option<Media>,
    /// Up to three lines of up to 100 capitals along the bottom of the screen.
    pub text: Vec<String>,
    pub text_color: Vec3,
    /// What is behind the text: linear RGB, and how much of it covers the picture.
    pub text_box: Vec4,
    /// For the game's own finish to read, as `params.tune`.
    pub tune: [Vec4; 4],
    /// Not for scenes with media.
    pub hole: Option<Hole>,
    pub lamps: Vec<Lamp>,
    /// Linear RGB.
    pub lamp_color: Vec3,
    pub windows: Vec<Window>,
    /// Another scene, for windows to look into.
    pub beyond: Option<Box<Scene>>,
    /// In seconds, for ripples.
    pub time: f32,
    /// Centre and radius of what shadows fall on, if not simply everything.
    pub shadows: Option<(Vec3, f32)>,
    /// A flat picture to show in place of everything else. It says for itself what
    /// part of it is seen, so the camera does not matter.
    pub flat: Option<Box<Flat>>,
    /// Drawn over the finished picture, 3D or flat: only its `over` list, sharp and unlit.
    /// [`Camera::project`] says where a place in the world is seen.
    pub overlay: Option<Box<Flat>>,
}

impl Default for Scene {
    fn default() -> Self {
        Self {
            meshes: Vec::new(),
            instances: Vec::new(),
            light: Vec3::new(-0.5, -1.0, -0.35),
            background: Vec3::splat(0.9),
            outlines: true,
            media: None,
            text: Vec::new(),
            text_color: Vec3::new(0.95, 0.9, 0.75),
            text_box: Vec3::splat(0.008).extend(1.0),
            tune: [Vec4::ZERO; 4],
            hole: None,
            lamps: Vec::new(),
            lamp_color: Vec3::ONE,
            windows: Vec::new(),
            beyond: None,
            time: 0.0,
            shadows: None,
            flat: None,
            overlay: None,
        }
    }
}

fn version() -> u64 {
    static LAST: AtomicU64 = AtomicU64::new(0);
    LAST.fetch_add(1, Ordering::Relaxed)
}

impl Stored {
    fn new(mesh: Mesh) -> Self {
        Self {
            mesh: Arc::new(mesh),
            version: version(),
            patches: VecDeque::new(),
        }
    }
}

impl Scene {
    pub fn add_mesh(&mut self, mesh: Mesh) -> MeshId {
        self.meshes.push(Stored::new(mesh));
        MeshId(self.meshes.len() as u32 - 1)
    }

    /// Changes the shape of everything that uses a mesh.
    pub fn set_mesh(&mut self, id: MeshId, mesh: Mesh) {
        self.meshes[id.0 as usize] = Stored::new(mesh);
    }

    pub fn mesh(&self, id: MeshId) -> &Mesh {
        &self.meshes[id.0 as usize].mesh
    }

    /// Changes parts of a mesh, and only sends those to the GPU. Returns the
    /// patch that would undo it.
    pub fn patch_mesh(&mut self, id: MeshId, patch: Arc<Patch>) -> Patch {
        let stored = &mut self.meshes[id.0 as usize];
        let undo = Arc::make_mut(&mut stored.mesh).apply(&patch);
        let from = std::mem::replace(&mut stored.version, version());
        if stored.patches.len() == KEPT {
            stored.patches.pop_front();
        }
        stored.patches.push_back(Step { from, patch });
        undo
    }

    /// Centre and radius of a sphere holding every instance, given each mesh's
    /// own bounds.
    pub(crate) fn bounds(&self, mesh_boxes: &[(Vec3, Vec3)]) -> (Vec3, f32) {
        let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
        for instance in &self.instances {
            let (a, b) = mesh_boxes[instance.mesh.0 as usize];
            for corner in 0..8 {
                let pick = |axis: usize| {
                    if corner >> axis & 1 == 0 {
                        a[axis]
                    } else {
                        b[axis]
                    }
                };
                let p = instance
                    .transform
                    .transform_point3(Vec3::new(pick(0), pick(1), pick(2)));
                lo = lo.min(p);
                hi = hi.max(p);
            }
        }
        if self.instances.is_empty() {
            return (Vec3::ZERO, 1.0);
        }
        ((lo + hi) * 0.5, (hi - lo).length() * 0.5)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub eye: Vec3,
    pub target: Vec3,
    /// Vertical field of view in radians.
    pub fov: f32,
    pub near: f32,
    /// Which way is up on the screen.
    pub up: Vec3,
}

impl Camera {
    pub fn new(eye: Vec3, target: Vec3) -> Self {
        Self {
            eye,
            target,
            fov: 50f32.to_radians(),
            near: 0.05,
            up: Vec3::Y,
        }
    }

    /// Takes the world to the screen, whose width is `aspect` times its height: x and y
    /// from -1 to 1 across it, and depth from 1 near to 0 infinitely far.
    pub fn view_projection(&self, aspect: f32) -> Mat4 {
        let projection = proj::perspective_infinite_reverse(self.fov, aspect, self.near);
        projection * view::look_at_mat4(self.eye, self.target, self.up)
    }

    /// Where a place in the world is seen, from the middle of the screen in halves of its
    /// height, up positive, on a screen of any shape. `None` if it is behind the camera.
    pub fn project(&self, world: Vec3) -> Option<Vec2> {
        let at = self.view_projection(1.0) * world.extend(1.0);
        (at.w >= self.near).then(|| at.truncate().truncate() / at.w)
    }
}
