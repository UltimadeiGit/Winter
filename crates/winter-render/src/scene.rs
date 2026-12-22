//! What to draw. Scenes know nothing about the GPU.

use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

use glam::{Mat4, Vec3, Vec4};

use crate::{Media, Mesh};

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

#[derive(Clone, Debug)]
pub struct Scene {
    /// Each with a number that no other version of any mesh has.
    pub(crate) meshes: Vec<(Arc<Mesh>, u64)>,
    pub instances: Vec<Instance>,
    /// Direction the light travels.
    pub light: Vec3,
    /// Linear RGB. Distant objects fade towards it.
    pub background: Vec3,
    /// Whether to draw ink lines.
    pub outlines: bool,
    /// Draws each surface in a medium of its own.
    pub media: Option<Media>,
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
            lamps: Vec::new(),
            lamp_color: Vec3::ONE,
            windows: Vec::new(),
            beyond: None,
            time: 0.0,
            shadows: None,
        }
    }
}

fn version() -> u64 {
    static LAST: AtomicU64 = AtomicU64::new(0);
    LAST.fetch_add(1, Ordering::Relaxed)
}

impl Scene {
    pub fn add_mesh(&mut self, mesh: Mesh) -> MeshId {
        self.meshes.push((Arc::new(mesh), version()));
        MeshId(self.meshes.len() as u32 - 1)
    }

    /// Changes the shape of everything that uses a mesh.
    pub fn set_mesh(&mut self, id: MeshId, mesh: Mesh) {
        self.meshes[id.0 as usize] = (Arc::new(mesh), version());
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
}

impl Camera {
    pub fn new(eye: Vec3, target: Vec3) -> Self {
        Self {
            eye,
            target,
            fov: 50f32.to_radians(),
            near: 0.05,
        }
    }
}
