//! Draws small pictures and looks at them. Needs a GPU.

use std::sync::Arc;

use glam::{Mat4, Vec3};
use winter_render::{Camera, Gpu, Instance, Mesh, Motion, Patch, Renderer, Scene, Settings};

const SIZE: (u32, u32) = (320, 180);

fn hills() -> Mesh {
    let mut mesh = Mesh::heightfield(12, |x, z| (x * 7.0).sin() * (z * 5.0).cos() * 0.1);
    mesh.motion = vec![Motion::default(); mesh.vertices.len()];
    mesh
}

fn camera() -> Camera {
    Camera::new(Vec3::new(0.0, 0.8, 1.1), Vec3::ZERO)
}

#[test]
fn a_patched_mesh_looks_like_a_new_one() {
    let gpu = Gpu::headless().unwrap();
    let mut scene = Scene::default();
    let mesh = scene.add_mesh(hills());
    scene.instances = vec![Instance::new(mesh, Mat4::IDENTITY, 1)];
    scene.time = 0.5;
    scene.shadows = Some((Vec3::ZERO, 2.0));
    let mut renderer = Renderer::for_images(&gpu, &scene);
    let mut draw = |scene: &Scene| {
        renderer.update(&gpu, scene);
        renderer.capture(&gpu, &camera(), SIZE).unwrap().pixels
    };
    let before = draw(&scene);

    let mut vertex = scene.mesh(mesh).vertices[80];
    vertex.position[1] += 0.3;
    let goes = Motion {
        to: [0.1, 0.4, 0.1],
        duration: 1.0,
        normal: [0.0, 1.0, 0.0],
        ..Motion::default()
    };
    let patch = Patch {
        vertices: vec![(80, vec![vertex])],
        motion: vec![(90, vec![goes])],
        indices: vec![(30, vec![0; 6])],
    };
    let undo = scene.patch_mesh(mesh, Arc::new(patch));
    let patched = draw(&scene);
    assert_ne!(patched, before);

    let whole = scene.mesh(mesh).clone();
    scene.set_mesh(mesh, whole);
    assert!(draw(&scene) == patched, "sent whole, it looks different");

    scene.patch_mesh(mesh, Arc::new(undo));
    assert!(draw(&scene) == before, "undoing the patch leaves traces");
}

#[test]
fn a_game_can_bring_its_own_finish() {
    let gpu = Gpu::headless().unwrap();
    let mut scene = Scene::default();
    scene.tune[1].y = 1.0;
    let mut renderer = Renderer::for_images(&gpu, &scene);
    renderer.settings = Settings {
        finish: Some(
            "fn finish(pixel: vec2i) -> vec3f { return vec3f(0.0, params.tune[1].y, 0.0); }",
        ),
        ..Settings::default()
    };
    let green = renderer.capture(&gpu, &camera(), SIZE).unwrap().pixels;
    assert!(
        green
            .as_chunks::<4>()
            .0
            .iter()
            .all(|p| *p == [0, 255, 0, 255])
    );

    scene.text = vec!["WORDS".into()];
    renderer.update(&gpu, &scene);
    let text = renderer.capture(&gpu, &camera(), SIZE).unwrap().pixels;
    assert_ne!(text, green);
}
