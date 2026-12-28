//! Draws small pictures and looks at them. Needs a GPU.

use std::sync::Arc;

use glam::{Mat4, Vec2, Vec3};
use winter_render::{
    Camera, Flat, Gpu, Instance, Media, Medium, Mesh, Motion, Over, Patch, Picture, Renderer,
    Scene, Settings, Sprite,
};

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
fn shadows_are_fine_again_once_something_far_away_has_gone() {
    let gpu = Gpu::headless().unwrap();
    let mut scene = Scene::default();
    let cube = scene.add_mesh(Mesh::cube());
    let ground = Mat4::from_scale(Vec3::new(4.0, 0.1, 4.0));
    let near = vec![
        Instance::new(cube, ground, 1),
        Instance::new(cube, Mat4::from_scale(Vec3::splat(0.5)), 2),
    ];
    let far = Mat4::from_translation(Vec3::X * 2000.0);
    let mut renderer = Renderer::for_images(&gpu, &scene);
    let mut draw = |instances: &[Instance]| {
        scene.instances = instances.to_vec();
        renderer.update(&gpu, &scene);
        renderer.capture(&gpu, &camera(), SIZE).unwrap().pixels
    };
    let before = draw(&near);
    let coarse = draw(&[&near[..], &[Instance::new(cube, far, 3)]].concat());
    assert!(
        coarse != before,
        "what is far away stretches the shadow map"
    );
    assert!(draw(&near) == before, "it stays stretched");
}

#[test]
fn a_plain_sky_is_the_background() {
    let gpu = Gpu::headless().unwrap();
    let mut scene = Scene::default();
    scene.background = Vec3::new(1.0, 0.0, 0.0);
    scene.media = Some(Media::default());
    let mut renderer = Renderer::for_images(&gpu, &scene);
    let mut colors = |scene: &Scene| {
        renderer.update(&gpu, scene);
        let pixels = renderer.capture(&gpu, &camera(), SIZE).unwrap().pixels;
        let all: std::collections::BTreeSet<_> =
            pixels.as_chunks::<4>().0.iter().copied().collect();
        all
    };
    assert_eq!(Vec::from_iter(colors(&scene)), [[255, 0, 0, 255]]);
    scene.media = Some(Media {
        sky: Medium::Ascii.with(0),
        ..Media::default()
    });
    assert!(colors(&scene).len() > 1);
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

#[test]
fn a_game_can_bring_its_own_surfaces() {
    let gpu = Gpu::headless().unwrap();
    let mut scene = Scene::default();
    scene.outlines = false;
    // Each vertex knows where on the mesh it is, and says so in red.
    let mut mesh = Mesh::heightfield(1, |_, _| 0.0);
    mesh.motion = (mesh.vertices.iter())
        .map(|v| Motion {
            across: v.position[0] + 0.5,
            ..Motion::default()
        })
        .collect();
    let mesh = scene.add_mesh(mesh);
    let place = Mat4::from_scale(Vec3::splat(9.0));
    scene.instances = vec![Instance::new(mesh, place, 1)];
    let mut renderer = Renderer::for_images(&gpu, &scene);
    renderer.settings = Settings {
        surface: Some("fn surface(s: Surface) -> vec4f { return vec4f(s.mark.x, 0.0, 0.0, 1.0); }"),
        fog_distance: 1e9,
        ..Settings::default()
    };
    let above = Camera {
        up: Vec3::NEG_Z,
        ..Camera::new(Vec3::Y, Vec3::ZERO)
    };
    let seen = renderer.capture(&gpu, &above, SIZE).unwrap().pixels;
    let row = &seen.as_chunks::<4>().0[..SIZE.0 as usize];
    assert!(row.iter().all(|p| p[1] == 0 && p[2] == 0));
    assert!(row.windows(2).all(|p| p[0][0] <= p[1][0]));
    assert!(row[0][0] + 9 < row[row.len() - 1][0]);
}

#[test]
fn washes_darken_what_is_behind_them_in_the_order_they_are_listed() {
    let gpu = Gpu::headless().unwrap();
    let mut scene = Scene::default();
    scene.shadows = Some((Vec3::ZERO, 2.0));
    let sheet = |scene: &mut Scene, alpha| {
        let mut mesh = Mesh::default();
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        mesh.face(&corners.map(|(x, y)| Vec3::new(x, y, 0.0)), [255; 4]);
        mesh.vertices.iter_mut().for_each(|v| v.color[3] = alpha);
        scene.add_mesh(mesh)
    };
    let paper = sheet(&mut scene, 255);
    let half = sheet(&mut scene, 128);
    let mut renderer = Renderer::for_images(&gpu, &scene);
    let mut middle = |scene: &Scene| {
        renderer.update(&gpu, scene);
        let camera = Camera::new(Vec3::Z, Vec3::ZERO);
        let pixels = renderer.capture(&gpu, &camera, SIZE).unwrap().pixels;
        let at = (SIZE.1 / 2 * SIZE.0 + SIZE.0 / 2) as usize * 4;
        [pixels[at], pixels[at + 1], pixels[at + 2]]
    };
    let wash = |color| Instance {
        color,
        wash: Some(1.0),
        ..Instance::new(half, Mat4::IDENTITY, 2)
    };
    let white = Instance::new(paper, Mat4::IDENTITY, 1);

    scene.instances = vec![wash(Vec3::ZERO), white];
    let once = middle(&scene);
    assert!(once[0] > 150 && once[0] < 220, "{once:?}");
    scene.instances.push(wash(Vec3::ZERO));
    let twice = middle(&scene);
    assert!(twice[0] < once[0] - 20, "{twice:?} after {once:?}");
    scene.instances[2].wash = Some(0.5);
    let between = middle(&scene)[0];
    assert!(between > twice[0] + 5 && between < once[0] - 5);

    scene.instances = vec![white, wash(Vec3::X), wash(Vec3::Z)];
    let [red, _, blue] = middle(&scene);
    assert!(blue > red);
    scene.instances.swap(1, 2);
    let [red, _, blue] = middle(&scene);
    assert!(red > blue);

    // A game's own surfaces change what is under a wash, and not the wash.
    scene.instances = vec![white, wash(Vec3::X)];
    renderer.settings.surface =
        Some("fn surface(s: Surface) -> vec4f { return vec4f(0.0, 0.0, 1.0, 1.0); }");
    renderer.update(&gpu, &scene);
    let camera = Camera::new(Vec3::Z, Vec3::ZERO);
    let pixels = renderer.capture(&gpu, &camera, SIZE).unwrap().pixels;
    let at = (SIZE.1 / 2 * SIZE.0 + SIZE.0 / 2) as usize * 4;
    assert!(pixels[at] > 100 && pixels[at + 1] < 20 && pixels[at + 2] > 100);
}

#[test]
fn an_overlay_lies_over_the_world_where_the_camera_projects_it() {
    let gpu = Gpu::headless().unwrap();
    let mut scene = Scene::default();
    scene.background = Vec3::ZERO;
    let cube = scene.add_mesh(Mesh::cube());
    let place = Vec3::new(0.3, 0.2, -0.1);
    let transform = Mat4::from_translation(place) * Mat4::from_scale(Vec3::splat(0.1));
    scene.instances = vec![Instance {
        color: Vec3::Z,
        glow: 1.0,
        ..Instance::new(cube, transform, 1)
    }];
    let mut renderer = Renderer::for_images(&gpu, &scene);
    let mut draw = |scene: &Scene| {
        renderer.update(&gpu, scene);
        renderer.capture(&gpu, &camera(), SIZE).unwrap().pixels
    };
    let at = |i: usize| Vec2::new((i % SIZE.0 as usize) as f32, (i / SIZE.0 as usize) as f32);
    // The middle of the pixels for which `which` holds, and how many there are.
    let middle = |pixels: &[u8], which: &dyn Fn(usize, [u8; 4]) -> bool| {
        let found = pixels.as_chunks::<4>().0.iter().enumerate();
        let found: Vec<_> = found
            .filter(|(i, p)| which(*i, **p))
            .map(|(i, _)| at(i))
            .collect();
        let count = found.len() as f32;
        (found.into_iter().sum::<Vec2>() / count, count)
    };
    let world = draw(&scene);
    let (blue, _) = middle(&world, &|_, p| p[2] > 60 && p[0] < 60);

    // One unit of the overlay is one pixel.
    let mut overlay = Flat::default();
    overlay.over_height = SIZE.1 as f32;
    let white = overlay.add_picture(Picture::white());
    let whole = [0, 0, 1, 1];
    let seen = camera().project(place).unwrap() * overlay.over_height * 0.5;
    let label = Sprite::new(white, whole, seen, Vec2::splat(6.0), 0.0);
    let line = [Vec2::new(-150.0, -80.0), Vec2::new(-100.0, -80.0)];
    overlay.over = vec![
        Over::new(label, Vec2::ZERO),
        Over::line(white, whole, Vec2::ZERO, line, 4.0),
    ];
    scene.overlay = Some(Box::new(overlay));
    let both = draw(&scene);
    let white = |p: [u8; 4]| p[0] > 200 && p[1] > 200;
    let (label, count) = middle(&both, &|i, p| white(p) && at(i).distance(blue) < 20.0);
    assert!(count >= 25.0, "the label covers the cube ({count} pixels)");
    assert!(label.distance(blue) < 1.5, "{label} is not over {blue}");
    let pixel = |x: usize, y: usize| both.as_chunks::<4>().0[y * SIZE.0 as usize + x];
    assert!(white(pixel(35, 170)), "the line");
    scene.overlay = None;
    assert!(draw(&scene) == world, "without the overlay, only the world");
}
