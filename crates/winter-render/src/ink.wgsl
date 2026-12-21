// Draws ink lines wherever object, normal or depth changes abruptly, then
// averages the supersampled image down to the output size.

struct Params {
    background: vec4f,
    ink: vec4f,
    near: f32,
    fog_distance: f32,
    line_radius: i32,
    supersample: i32,
    view: u32,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var color_map: texture_2d<f32>;
@group(0) @binding(2) var normal_map: texture_2d<f32>;
@group(0) @binding(3) var id_map: texture_2d<u32>;
@group(0) @binding(4) var depth_map: texture_depth_2d;

@vertex
fn vs_main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0);
}

fn hash_color(id: u32) -> vec3f {
    if id == 0u { return vec3f(0.0); }
    let h = id * 2654435761u;
    return vec3f(vec3u(h >> 24u, h >> 16u, h >> 8u) & vec3u(255u)) / 255.0 * 0.8 + 0.2;
}

fn shade(p: vec2i) -> vec3f {
    let id = textureLoad(id_map, p, 0).r;
    let normal = textureLoad(normal_map, p, 0).xyz;
    let depth = textureLoad(depth_map, p, 0);
    if params.view == 1u { return hash_color(id >> 8u); }
    if params.view == 2u { return hash_color((id & 255u) + 1u) * f32(id != 0u); }
    if params.view == 3u { return (normal * 0.5 + 0.5) * f32(id != 0u); }

    let limit = vec2i(textureDimensions(id_map)) - 1;
    var line = false;
    // Depth is near / distance, which is linear across the screen for any flat
    // surface. Its second difference is therefore zero except at real steps.
    var nearest = depth;
    for (var axis = 0; axis < 2; axis++) {
        let offset = select(vec2i(0, params.line_radius), vec2i(params.line_radius, 0), axis == 0);
        var bend = -2.0 * depth;
        for (var side = -1; side <= 1; side += 2) {
            let q = clamp(p + offset * side, vec2i(0), limit);
            let q_depth = textureLoad(depth_map, q, 0);
            bend += q_depth;
            nearest = max(nearest, q_depth);
            line = line || textureLoad(id_map, q, 0).r != id;
            line = line || dot(textureLoad(normal_map, q, 0).xyz, normal) < 0.6;
        }
        line = line || abs(bend) > 0.08 * depth;
    }

    let surface = select(textureLoad(color_map, p, 0).rgb, params.background.rgb, id == 0u);
    if id == 0u && !line { return surface; }
    // Fade by the nearest thing the line touches, so outlines against the sky
    // are as strong as the object they belong to.
    let distance = params.near / max(select(depth, nearest, line), 1e-6);
    let clear = exp(-pow(distance / params.fog_distance, 2.0));
    return mix(params.background.rgb, select(surface, params.ink.rgb, line), clear);
}

@fragment
fn fs_main(@builtin(position) position: vec4f) -> @location(0) vec4f {
    let n = params.supersample;
    let base = vec2i(position.xy) * n;
    var sum = vec3f(0.0);
    for (var y = 0; y < n; y++) {
        for (var x = 0; x < n; x++) {
            sum += shade(base + vec2i(x, y));
        }
    }
    return vec4f(sum / f32(n * n), 1.0);
}
