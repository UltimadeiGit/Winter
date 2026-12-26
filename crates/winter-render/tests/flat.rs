//! Draws small flat pictures and looks at them. Needs a GPU.

use glam::Vec4;
use glam::{Vec2, Vec3};
use winter_render::{
    Camera, Effect, Flat, FlatLamp, Gpu, Grid, Image, Picture, Renderer, Scene, Sprite,
};

const SIZE: (u32, u32) = (320, 180);

/// One unit is one pixel of the picture, and four of the screen.
fn flat() -> Flat {
    let mut flat = Flat::default();
    flat.height = 45;
    flat.pixels_per_unit = 1.0;
    flat.contrast = 0.0;
    flat.glare = 0.0;
    flat
}

fn draw(gpu: &Gpu, flat: Flat) -> Image {
    let mut scene = Scene::default();
    scene.flat = Some(Box::new(flat));
    let mut renderer = Renderer::for_images(gpu, &scene);
    let camera = Camera::new(Vec3::Z, Vec3::ZERO);
    renderer.capture(gpu, &camera, SIZE).unwrap()
}

/// How bright the picture is at a place in the world, from 0 to 255.
fn at(image: &Image, x: f32, y: f32) -> u8 {
    let across = (SIZE.0 as f32 * 0.5 + x * 4.0) as usize;
    let down = (SIZE.1 as f32 * 0.5 - y * 4.0) as usize;
    image.pixels[(down * SIZE.0 as usize + across) * 4]
}

#[test]
fn sprites_are_where_they_should_be_and_cover_what_is_behind() {
    let gpu = Gpu::headless().unwrap();
    let mut flat = flat();
    let white = flat.add_picture(Picture::white());
    // The left half is white, and the right half can be seen through.
    let half = flat.add_picture(Picture {
        width: 2,
        height: 1,
        colors: vec![255, 255, 255, 255, 0, 0, 0, 0],
        normals: Vec::new(),
    });
    let whole = [0, 0, 1, 1];
    let mut dark = Sprite::new(white, whole, Vec2::new(-10.0, 5.0), Vec2::splat(4.0), 0.0);
    dark.tint = Vec3::splat(-1.0);
    flat.sprites = vec![
        Sprite::new(white, whole, Vec2::new(-10.0, 5.0), Vec2::splat(10.0), 0.0),
        dark,
        Sprite::new(
            half,
            [0, 0, 2, 1],
            Vec2::new(10.0, -5.0),
            Vec2::splat(8.0),
            0.0,
        ),
        // A quarter turn puts what was on the left at the bottom.
        Sprite::new(
            half,
            [0, 0, 2, 1],
            Vec2::new(24.0, -5.0),
            Vec2::splat(8.0),
            std::f32::consts::FRAC_PI_2,
        ),
    ];
    let image = draw(&gpu, flat);
    assert_eq!(at(&image, 0.0, 0.0), 0, "the background");
    assert_eq!(at(&image, -14.0, 9.0), 255);
    assert_eq!(at(&image, -10.0, 5.0), 0, "what is in front");
    assert_eq!([7.5, 12.5].map(|x| at(&image, x, -5.0)), [255, 0]);
    assert_eq!([-7.5, -2.5].map(|y| at(&image, 24.0, y)), [255, 0]);
}

#[test]
fn walls_keep_light_from_what_is_behind_them() {
    let gpu = Gpu::headless().unwrap();
    let mut flat = flat();
    flat.ambient = Vec3::ZERO;
    let white = flat.add_picture(Picture::white());
    let whole = [0, 0, 1, 1];
    let mut wall = Sprite::new(white, whole, Vec2::new(8.0, 0.0), Vec2::new(6.0, 10.0), 0.0);
    wall.shadow = true;
    wall.alpha = 0.0;
    flat.sprites = vec![
        Sprite::new(white, whole, Vec2::ZERO, Vec2::splat(200.0), 0.0),
        wall,
    ];
    flat.lamps = vec![FlatLamp {
        at: Vec2::ZERO,
        color: Vec3::ONE,
        range: 40.0,
        strength: 1.0,
        radius: Some(1.0),
    }];
    let lit = draw(&gpu, flat.clone());
    flat.lamps[0].radius = None;
    let through = draw(&gpu, flat);
    let [left, right] = [-12.5, 12.5].map(|x| at(&through, x, 0.0));
    assert!(left == right && left > 60);
    assert_eq!(at(&lit, -12.5, 0.0), left);
    // A wall close to a lamp only takes some of its light away.
    assert!(
        at(&lit, 12.5, 0.0) < right / 5 * 4,
        "{}",
        at(&lit, 12.5, 0.0)
    );
}

#[test]
fn walls_that_are_not_on_the_screen_keep_light_out_too() {
    let gpu = Gpu::headless().unwrap();
    let mut flat = flat();
    flat.ambient = Vec3::ZERO;
    let white = flat.add_picture(Picture::white());
    let whole = [0, 0, 1, 1];
    flat.sprites = vec![
        Sprite::new(white, whole, Vec2::ZERO, Vec2::splat(400.0), 0.0),
        Sprite::new(white, whole, Vec2::ZERO, Vec2::new(6.0, 60.0), 0.0),
    ];
    flat.sprites[1].shadow = true;
    flat.sprites[1].alpha = 0.0;
    // The screen ends at 40, and then come the wall and the lamp.
    for (wall, lamp, seen) in [
        (Vec2::new(46.0, 0.0), Vec2::new(70.0, 0.0), 36.5),
        (Vec2::new(-46.0, 0.0), Vec2::new(-70.0, 0.0), -36.5),
    ] {
        flat.sprites[1].corners =
            Sprite::new(white, whole, wall, Vec2::new(6.0, 60.0), 0.0).corners;
        flat.lamps = vec![FlatLamp {
            at: lamp,
            color: Vec3::ONE,
            range: 90.0,
            strength: 1.0,
            radius: None,
        }];
        let through = at(&draw(&gpu, flat.clone()), seen, 0.0);
        flat.lamps[0].radius = Some(1.0);
        let lit = at(&draw(&gpu, flat.clone()), seen, 0.0);
        assert!(through > 60 && lit < through / 5 * 4, "{lit} of {through}");
    }
}

#[test]
fn pictures_without_normals_are_level() {
    let gpu = Gpu::headless().unwrap();
    let mut flat = flat();
    flat.ambient = Vec3::ZERO;
    let grey = |normals: &[u8]| Picture {
        colors: vec![90, 90, 90, 255],
        normals: normals.to_vec(),
        ..Picture::white()
    };
    let picture = flat.add_picture(grey(&[128, 128, 255, 255]));
    let mut sprite = Sprite::new(picture, [0, 0, 1, 1], Vec2::ZERO, Vec2::splat(200.0), 0.0);
    sprite.bumps = true;
    flat.sprites = vec![sprite];
    flat.lamps = vec![FlatLamp {
        at: Vec2::new(-10.0, -10.0),
        color: Vec3::ONE,
        range: 60.0,
        strength: 1.0,
        radius: None,
    }];
    let level = draw(&gpu, flat.clone());
    flat.set_picture(picture, grey(&[]));
    assert!(draw(&gpu, flat).pixels == level.pixels);
}

#[test]
fn still_things_stay_sharp_as_the_view_moves() {
    let gpu = Gpu::headless().unwrap();
    let mut flat = flat();
    let white = flat.add_picture(Picture::white());
    flat.sprites = vec![Sprite::new(
        white,
        [0, 0, 1, 1],
        Vec2::new(5.5, 0.5),
        Vec2::ONE,
        0.0,
    )];
    // One pixel of the picture is always as large, wherever on the screen it falls.
    let bright = |flat: &Flat| {
        let image = draw(&gpu, flat.clone());
        let all = image.pixels.chunks(4).map(|p| u32::from(p[0]));
        all.sum::<u32>()
    };
    let before = bright(&flat);
    assert_eq!(before, 255 * 16);
    flat.centre = Vec2::new(0.25, 0.75);
    assert_eq!(bright(&flat), before);
}

/// Paints what the first of its numbers says, where it covers.
const PAINT: &str = "fn effect(at: vec2f) -> vec4f { return number(0); }";

#[test]
fn an_effect_is_drawn_in_its_place_among_the_sprites() {
    let gpu = Gpu::headless().unwrap();
    let mut flat = flat();
    let white = flat.add_picture(Picture::white());
    let whole = [0, 0, 1, 1];
    let paint = flat.add_shader(PAINT);
    flat.sprites = vec![
        Sprite::new(
            white,
            whole,
            Vec2::new(0.0, 0.0),
            Vec2::new(40.0, 20.0),
            0.0,
        ),
        Sprite::new(white, whole, Vec2::new(10.0, 0.0), Vec2::splat(4.0), 0.0),
    ];
    // Black over the whole of the first sprite, but under the second.
    let mut e = Effect::new(paint, Vec2::new(-20.0, -10.0), Vec2::new(20.0, 10.0), 1);
    e.numbers[0] = Vec4::new(0.0, 0.0, 0.0, 1.0);
    flat.effects = vec![e];
    let image = draw(&gpu, flat);
    assert_eq!(
        at(&image, -10.0, 0.0),
        0,
        "the effect covers the first sprite"
    );
    assert_eq!(
        at(&image, 10.0, 0.0),
        255,
        "the second sprite covers the effect"
    );
    assert_eq!(at(&image, -10.0, 15.0), 0, "outside it, the background");
}

#[test]
fn an_effect_reads_its_grid_and_sees_it_replaced() {
    let gpu = Gpu::headless().unwrap();
    let mut flat = flat();
    let red = "fn effect(at: vec2f) -> vec4f { return vec4f(grid_at(at).r, 0.0, 0.0, 1.0); }";
    let shader = flat.add_shader(red);
    // Two cells: bright on the left, dark on the right.
    let grid = flat.add_grid(Grid {
        width: 2,
        height: 1,
        cells: vec![255, 0, 0, 0, 0, 0, 0, 0],
    });
    let mut e = Effect::new(shader, Vec2::new(-20.0, -10.0), Vec2::new(20.0, 10.0), 0);
    e.grid = Some(grid);
    flat.effects = vec![e];
    let mut scene = Scene::default();
    scene.flat = Some(Box::new(flat));
    let mut renderer = Renderer::for_images(&gpu, &scene);
    let camera = Camera::new(Vec3::Z, Vec3::ZERO);
    let image = renderer.capture(&gpu, &camera, SIZE).unwrap();
    let sides = |image: &Image| [at(image, -15.0, 0.0), at(image, 15.0, 0.0)];
    let [left, right] = sides(&image);
    assert!(left > 200 && right < 50, "{left} {right}");
    // Smooth between the middles of the cells.
    let middle = at(&image, 0.0, 0.0);
    assert!(middle > 60 && middle < 200, "{middle}");

    // The same size again is sent into the same texture.
    let flat = scene.flat.as_mut().unwrap();
    flat.set_grid(
        grid,
        Grid {
            width: 2,
            height: 1,
            cells: vec![0, 0, 0, 0, 255, 0, 0, 0],
        },
    );
    renderer.update(&gpu, &scene);
    let [left, right] = sides(&renderer.capture(&gpu, &camera, SIZE).unwrap());
    assert!(left < 50 && right > 200, "{left} {right}");
}

#[test]
fn what_glows_shines_in_the_dark() {
    let gpu = Gpu::headless().unwrap();
    let mut flat = flat();
    flat.ambient = Vec3::ZERO;
    let white = flat.add_picture(Picture::white());
    let whole = [0, 0, 1, 1];
    let paint = flat.add_shader(PAINT);
    let mut lit = Sprite::new(white, whole, Vec2::new(-10.0, 0.0), Vec2::splat(6.0), 0.0);
    lit.alpha = 1.0;
    let mut glowing = Sprite::new(white, whole, Vec2::new(10.0, 0.0), Vec2::splat(6.0), 0.0);
    glowing.glow = true;
    flat.sprites = vec![lit, glowing];
    let mut e = Effect::new(paint, Vec2::new(-4.0, 6.0), Vec2::new(4.0, 12.0), 2);
    e.numbers[0] = Vec4::ONE;
    e.glow = true;
    flat.effects = vec![e];
    let image = draw(&gpu, flat);
    assert_eq!(
        at(&image, -10.0, 0.0),
        0,
        "with no light, a lit sprite is dark"
    );
    assert_eq!(at(&image, 10.0, 0.0), 255, "one that glows is not");
    assert_eq!(at(&image, 0.0, 9.0), 255, "nor is an effect that glows");
}
