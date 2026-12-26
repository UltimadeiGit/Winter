// A shader of a game's own, drawn over a rectangle of the world. The renderer puts
// flat_view.wgsl before this, the game's code where it says GAME, and the rest after it.
// The game's code defines `fn effect(at: vec2f) -> vec4f`: linear RGB and alpha at a
// place in the world. Names that begin with `effect_` or `grid` are taken.

struct EffectNumbers {
    // The rectangle it covers, in the world.
    low: vec2f,
    high: vec2f,
    numbers: array<vec4f, 8>,
}

@group(1) @binding(0) var grid: texture_2d<f32>;
@group(1) @binding(1) var grid_sampler: sampler;
@group(1) @binding(2) var<uniform> effect_numbers: EffectNumbers;

// One of the eight numbers the game gave for this frame.
fn number(i: i32) -> vec4f {
    return effect_numbers.numbers[i];
}

// The grid at a place in the world, smoothly between cells. Its first row is at the bottom.
fn grid_at(at: vec2f) -> vec4f {
    let uv = (at - effect_numbers.low) / (effect_numbers.high - effect_numbers.low);
    return textureSampleLevel(grid, grid_sampler, uv, 0.0);
}

// One cell of the grid, as it is. Outside the grid, nothing.
fn grid_cell(cell: vec2i) -> vec4f {
    let size = vec2i(textureDimensions(grid));
    if any(cell < vec2i(0)) || any(cell >= size) {
        return vec4f(0.0);
    }
    return textureLoad(grid, cell, 0);
}

// How many cells the grid has.
fn grid_size() -> vec2f {
    return vec2f(textureDimensions(grid));
}

// GAME

struct EffectCorner {
    @builtin(position) clip: vec4f,
}

@vertex
fn vs_effect(@builtin(vertex_index) v: u32) -> EffectCorner {
    let low = effect_numbers.low;
    let high = effect_numbers.high;
    var corners = array(low, vec2f(high.x, low.y), vec2f(low.x, high.y), high);
    let p = pixel_of(corners[v]) / view.size;
    return EffectCorner(vec4f(p.x * 2.0 - 1.0, 1.0 - p.y * 2.0, 0.0, 1.0));
}

struct EffectPainted {
    @location(0) color: vec4f,
    @location(1) normal: vec4f,
    @location(2) caster: vec4f,
}

// Among the sprites, and lit as they are. It faces the viewer and casts no shadow.
@fragment
fn fs_effect_lit(in: EffectCorner) -> EffectPainted {
    let c = effect(world_of(in.clip.xy));
    if c.a <= 0.0 {
        discard;
    }
    return EffectPainted(c, vec4f(0.5, 0.5, 0.0, c.a), vec4f(0.0));
}

// Added to the picture after it has been lit, so it shines in the dark.
@fragment
fn fs_effect_glow(in: EffectCorner) -> @location(0) vec4f {
    return effect(world_of(in.clip.xy));
}
