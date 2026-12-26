// What every flat shader knows: where the picture is in the world, its lamps, and how
// to go from a pixel to a place and back. The renderer puts this before each of them.

struct Lamp {
    color: vec3f,
    range: f32,
    at: vec2f,
    strength: f32,
    // How large the light itself is, which softens shadows. Below 0, it casts none.
    radius: f32,
}

struct View {
    // The world at the bottom left corner.
    low: vec2f,
    // World units to a pixel.
    pixel: f32,
    lamps: f32,
    // In pixels: the picture, and how much of it is shown.
    size: vec2f,
    shown: vec2f,
    ambient: vec3f,
    zoom: f32,
    // Where the middle of what is shown is, in pixels from the top left.
    middle: vec2f,
    contrast: f32,
    glare: f32,
    background: vec4f,
    vignette: vec4f,
    rim: vec4f,
    half: vec2f,
    nothing: vec2f,
    lamp: array<Lamp, 32>,
}

@group(0) @binding(0) var<uniform> view: View;

fn world_of(pixel: vec2f) -> vec2f {
    return view.low + vec2f(pixel.x, view.size.y - pixel.y) * view.pixel;
}

fn pixel_of(world: vec2f) -> vec2f {
    let p = (world - view.low) / view.pixel;
    return vec2f(p.x, view.size.y - p.y);
}

