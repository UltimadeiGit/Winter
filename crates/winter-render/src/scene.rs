//! What to draw. Scenes know nothing about the GPU.

use glam::{Mat4, Vec3};

use crate::Mesh;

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
}

#[derive(Clone, Debug)]
pub struct Scene {
    pub(crate) meshes: Vec<Mesh>,
    pub instances: Vec<Instance>,
    /// Direction the light travels.
    pub light: Vec3,
    /// Linear RGB. Distant objects fade towards it.
    pub background: Vec3,
}

impl Default for Scene {
    fn default() -> Self {
        Self {
            meshes: Vec::new(),
            instances: Vec::new(),
            light: Vec3::new(-0.5, -1.0, -0.35),
            background: Vec3::splat(0.9),
        }
    }
}

impl Scene {
    pub fn add_mesh(&mut self, mesh: Mesh) -> MeshId {
        self.meshes.push(mesh);
        MeshId(self.meshes.len() as u32 - 1)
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
