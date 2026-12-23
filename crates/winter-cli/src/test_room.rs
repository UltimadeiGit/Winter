//! A small room with one of everything the engine has to cope with.

use std::f32::consts::TAU;

use glam::{Mat4, Vec3, vec3};
use winter_physics::{Shape, World};
use winter_render::{Instance, Mesh, MeshId, Scene};

pub struct Room {
    pub scene: Scene,
    pub world: World,
    /// The first object number not used by the room.
    pub next_object: u32,
}

#[derive(Default)]
struct Builder {
    scene: Scene,
    world: World,
    meshes: Vec<(MeshId, Mesh)>,
    objects: u32,
}

impl Builder {
    fn object(&mut self) -> u32 {
        self.objects += 1;
        self.objects
    }

    fn mesh(&mut self, mesh: Mesh) -> MeshId {
        let id = self.scene.add_mesh(mesh.clone());
        self.meshes.push((id, mesh));
        id
    }

    /// Adds something both to look at and to bump into.
    fn put(&mut self, object: u32, mesh: MeshId, transform: Mat4, color: Vec3, surface: u8) {
        self.scene.instances.push(Instance {
            mesh,
            transform,
            color,
            object,
            surface,
            glow: 0.0,
            shadow: true,
            window: None,
            wash: None,
        });
        let (_, shape) = self
            .meshes
            .iter()
            .find(|(id, _)| *id == mesh)
            .expect("made by this builder");
        // Colliders cannot be scaled, so scale the points instead.
        let (scale, rotation, position) = transform.to_scale_rotation_translation();
        let shape = Shape::Mesh {
            points: shape
                .vertices
                .iter()
                .map(|v| Vec3::from(v.position) * scale)
                .collect(),
            triangles: shape.indices.as_chunks::<3>().0.to_vec(),
        };
        self.world.add(&shape, position, rotation, object, surface);
    }
}

pub fn build() -> Room {
    let mut b = Builder::default();
    let cube = b.mesh(Mesh::cube());
    let cylinder = b.mesh(Mesh::cylinder(48));
    let sphere = b.mesh(Mesh::sphere(48));
    let drift = b.mesh(Mesh::heightfield(64, |x, z| {
        let r = (x * x + z * z).sqrt() * 2.0;
        let falloff = (1.0 - r * r).max(-0.05);
        falloff * (0.8 + 0.2 * (x * TAU * 1.5).sin() * (z * TAU).cos())
    }));

    let cuboid = |centre: Vec3, size: Vec3| Mat4::from_translation(centre) * Mat4::from_scale(size);
    let [white, light, mid, dark] = [0.95, 0.6, 0.25, 0.02].map(Vec3::splat);

    let floor = b.object();
    b.put(
        floor,
        cube,
        cuboid(vec3(0.0, -0.1, 0.0), vec3(14.0, 0.2, 14.0)),
        light,
        0,
    );
    let walls = b.object();
    b.put(
        walls,
        cube,
        cuboid(vec3(0.0, 2.0, -7.1), vec3(14.4, 4.4, 0.2)),
        white,
        0,
    );
    b.put(
        walls,
        cube,
        cuboid(vec3(-7.1, 2.0, 0.0), vec3(0.2, 4.4, 14.0)),
        white,
        0,
    );

    // Steps up to a ledge: creases within a single object.
    let steps = b.object();
    for i in 0..5 {
        let height = 0.3 * (i + 1) as f32;
        let x = 1.5 + 0.5 * i as f32;
        b.put(
            steps,
            cube,
            cuboid(vec3(x, height * 0.5, -5.5), vec3(0.5, height, 3.0)),
            light,
            0,
        );
    }
    b.put(
        steps,
        cube,
        cuboid(vec3(5.375, 0.75, -5.5), vec3(3.25, 1.5, 3.0)),
        light,
        0,
    );

    for x in [-5.0, -2.5] {
        let pillar = b.object();
        let at = Mat4::from_translation(vec3(x, 0.0, -5.0));
        b.put(
            pillar,
            cylinder,
            at * Mat4::from_scale(vec3(0.4, 3.6, 0.4)),
            mid,
            0,
        );
        b.put(
            pillar,
            cylinder,
            at * Mat4::from_scale(vec3(0.6, 0.25, 0.6)),
            mid,
            0,
        );
    }

    // A second surface type, lying on the floor.
    let patch = b.object();
    b.put(
        patch,
        drift,
        cuboid(vec3(-2.5, 0.0, 1.0), vec3(6.0, 0.7, 5.0)),
        Vec3::ONE,
        1,
    );

    let ball = b.object();
    b.put(
        ball,
        sphere,
        cuboid(vec3(3.6, 0.9, 1.6), Vec3::splat(0.9)),
        dark,
        0,
    );
    let crate_box = b.object();
    let turned = Mat4::from_translation(vec3(2.0, 0.6, -1.4)) * Mat4::from_rotation_y(0.5);
    b.put(
        crate_box,
        cube,
        turned * Mat4::from_scale(Vec3::splat(1.2)),
        mid,
        0,
    );

    // The one thing in colour.
    let beacon = b.object();
    b.put(
        beacon,
        sphere,
        cuboid(vec3(5.6, 1.9, -5.4), Vec3::splat(0.4)),
        vec3(0.85, 0.02, 0.03),
        0,
    );

    Room {
        scene: b.scene,
        world: b.world,
        next_object: b.objects + 1,
    }
}
