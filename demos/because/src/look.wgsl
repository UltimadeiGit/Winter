// A comic in black and white. Everything is ink or paper, with dots in between, and
// red only where one thing leads to another.
//
// Colours are not colours here: red is how pale a thing is, and green is always 1
// before the light, so that both can be told apart afterwards. Surface 1 is flat
// and keeps the colour it has, and surface 2 is a window onto another picture.

const PAPER = vec3f(0.90, 0.88, 0.82);
const INK = vec3f(0.010, 0.010, 0.013);

fn surface_at(p: vec2i) -> u32 { return id_at(p) & 255u; }

// How much paper shows here, from 0 to 1.
fn value_at(p: vec2i) -> f32 {
    let limit = vec2i(textureDimensions(id_map)) - 1;
    let q = clamp(p, vec2i(0), limit);
    let id = textureLoad(id_map, q, 0).r;
    if id == 0u {
        return params.background.r;
    }
    let c = textureLoad(color_map, q, 0);
    let pale = saturate(c.r / max(c.g, 0.001));
    // The hard light is all or nothing. Lamps are too weak in `g` to count as that, and
    // fall away in dots.
    let bright = select(c.a, 1.0, c.g > 0.3);
    return mix(bright * bright * 0.16, bright, pale);
}

fn dots(at: vec2f, value: f32) -> f32 {
    // Turned, so that rows of dots never line up with the picture.
    let turned = vec2f(at.x * 0.7986 - at.y * 0.6018, at.x * 0.6018 + at.y * 0.7986);
    let gap = max(f32(textureDimensions(id_map).y) / f32(params.supersample) / 150.0, 3.0);
    let wave = cos(turned * 6.2832 / gap);
    let level = 0.5 + 0.25 * (wave.x + wave.y);
    let v = select(value, 1.0, value > 0.93);
    return smoothstep(level - 0.05, level + 0.05, v * 1.06 - 0.03);
}

fn outline(p: vec2i, reach: i32) -> f32 {
    let limit = vec2i(textureDimensions(id_map)) - 1;
    let id = textureLoad(id_map, p, 0).r;
    let normal = textureLoad(normal_map, p, 0).xyz;
    let depth = textureLoad(depth_map, p, 0);
    var line = 0.0;
    for (var axis = 0; axis < 2; axis++) {
        let offset = select(vec2i(0, reach), vec2i(reach, 0), axis == 0);
        var bend = -2.0 * depth;
        for (var side = -1; side <= 1; side += 2) {
            let r = clamp(p + offset * side, vec2i(0), limit);
            let other = textureLoad(id_map, r, 0).r;
            // Threads and letters are over the drawing, not in it.
            if (other & 255u) == 1u || (other & 255u) == 2u { return 0.0; }
            bend += textureLoad(depth_map, r, 0);
            if other >> 8u != id >> 8u { line = 1.0; }
            if id != 0u && dot(textureLoad(normal_map, r, 0).xyz, normal) < 0.6 { line = 1.0; }
        }
        if id != 0u && abs(bend) > 0.08 * depth { line = 1.0; }
    }
    return line;
}

fn drawn(p: vec2i, at: vec2f) -> vec3f {
    let id = id_at(p);
    let surface = id & 255u;
    if surface == 1u { return color_at(p); }
    if surface == 2u {
        // Another picture, already drawn. Made crisp again after being moved.
        let c = color_at(p);
        if c.r > c.g * 2.2 + 0.03 { return c; }
        return mix(INK, PAPER, smoothstep(0.12, 0.62, c.g));
    }
    let value = value_at(p);
    var ink = dots(at, value);
    let n = params.supersample;
    let distance = params.near / max(textureLoad(depth_map, p, 0), 1e-6);
    let reach = max(i32(f32(n) * clamp(9.0 / distance, 0.6, 1.6) + 0.5), 1);
    if outline(p, reach) > 0.5 {
        let w = reach + n;
        let near = max(max(value_at(p + vec2i(w, 0)), value_at(p - vec2i(w, 0))),
            max(value_at(p + vec2i(0, w)), value_at(p - vec2i(0, w))));
        // Black on white, and scratched out of the black.
        ink = select(0.72, 0.0, max(near, value) > 0.3);
    }
    var color = mix(INK, PAPER, ink);
    // Lines that rush at whatever is in the middle.
    let rush = params.tune[0].z;
    if rush > 0.0 {
        let size = vec2f(textureDimensions(id_map)) / f32(n);
        let from_middle = (at - params.tune[0].xy * size) / size.y;
        let angle = atan2(from_middle.y, from_middle.x);
        let spoke = floor(angle * 34.0);
        let pick = random(vec2f(spoke, floor(params.tune[0].w)));
        let inner = 0.36 + 0.5 * random(vec2f(spoke + 9.0, 3.0)) + (1.0 - rush) * 0.6;
        let thick = saturate((length(from_middle) - inner) * 1.6);
        let across = abs(fract(angle * 34.0) - 0.5) * 2.0;
        if pick > 0.5 && across < thick { color = select(INK, PAPER, pick > 0.78); }
    }
    return color;
}

fn finish(pixel: vec2i) -> vec3f {
    let n = params.supersample;
    var sum = vec3f(0.0);
    for (var y = 0; y < n; y++) {
        for (var x = 0; x < n; x++) {
            let p = pixel * n + vec2i(x, y);
            sum += drawn(p, vec2f(pixel) + (vec2f(f32(x), f32(y)) + 0.5) / f32(n));
        }
    }
    return sum / f32(n * n);
}
