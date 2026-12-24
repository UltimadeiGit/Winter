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
    // What the sky is drawn in, and MEDIA, or 0 without media.
    sky: u32,
    time: f32,
    lines: u32,
    // How much colour each medium has.
    color: vec4f,
    // Where the black hole is, how large it looks, and its depth.
    hole: vec4f,
    // For the game's own use, in its own finish.
    tune: array<vec4f, 4>,
    // Of the text, and what is behind it. No box if the second has no alpha.
    text: vec4f,
    text_box: vec4f,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var color_map: texture_2d<f32>;
@group(0) @binding(2) var normal_map: texture_2d<f32>;
@group(0) @binding(3) var id_map: texture_2d<u32>;
@group(0) @binding(4) var depth_map: texture_depth_2d;
@group(0) @binding(5) var<storage, read> letters: array<u32>;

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

// Media. Each surface says what it is drawn in. ASCII and pixels are made of
// cells bigger than a pixel, and a cell belongs to whatever is at its middle.

fn random(p: vec2f) -> f32 {
    let q = fract(p * vec2f(0.1031, 0.1030) + 0.137);
    let r = q + dot(q, q.yx + 33.33);
    return fract((r.x + r.y) * r.x * 7.31);
}

fn smooth_noise(p: vec2f) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(random(i), random(i + vec2f(1.0, 0.0)), u.x),
        mix(random(i + vec2f(0.0, 1.0)), random(i + 1.0), u.x), u.y);
}

fn id_at(p: vec2i) -> u32 {
    let limit = vec2i(textureDimensions(id_map)) - 1;
    return textureLoad(id_map, clamp(p, vec2i(0), limit), 0).r;
}

fn color_at(p: vec2i) -> vec3f {
    let limit = vec2i(textureDimensions(id_map)) - 1;
    return textureLoad(color_map, clamp(p, vec2i(0), limit), 0).rgb;
}

fn medium_of(id: u32) -> u32 { return select(id, params.sky, id == 0u) & 3u; }

fn lightness(c: vec3f) -> f32 { return sqrt(dot(c, vec3f(0.2126, 0.7152, 0.0722))); }

fn lit_dot(code: u32, at: vec2i) -> bool {
    if any(at < vec2i(0)) || at.x > 4 || at.y > 6 { return false; }
    let rows = letters[code * 2u + u32(at.y / 4)] >> u32(at.y % 4 * 8);
    return (rows >> u32(4 - at.x) & 1u) == 1u;
}

fn ascii(id: u32, cell: vec2i, at: vec2i, middle: vec2i) -> vec3f {
    let paper = vec3f(0.004, 0.010, 0.008);
    // . - : = + * % # @
    var ramp = array<u32, 10>(0u, 14u, 13u, 26u, 29u, 11u, 10u, 5u, 3u, 32u);
    var code = 0u;
    var c = color_at(middle);
    var light = lightness(c);
    if id == 0u {
        // Stars.
        let star = random(vec2f(cell) + 7.0);
        light = 0.25 + 0.3 * sin(params.time * 2.0 + star * 900.0);
        c = vec3f(0.5, 0.7, 1.0);
        code = select(0u, select(14u, 11u, star > 0.985), star > 0.95);
    } else {
        let word = id >> 2u & 63u;
        let packed = vec2u(letters[128u + word * 2u], letters[129u + word * 2u]);
        var length = 0u;
        while length < 8u && (packed[length / 4u] >> (length % 4u * 8u) & 255u) != 0u { length++; }
        if length == 0u {
            code = ramp[u32(clamp(light * 9.5 + random(vec2f(cell)) * 0.9, 1.0, 9.0))];
        } else {
            let i = u32(cell.x + cell.y * 1024) % length;
            code = (packed[i / 4u] >> (i % 4u * 8u) & 255u) - 1u;
            light = light * 0.8 + 0.35;
        }
    }
    let hue = c / max(max(c.r, max(c.g, c.b)), 0.001);
    let glow = mix(vec3f(0.12, 1.0, 0.42), hue, params.color.x) * light * light;
    return paper + glow * select(0.07, 1.25, lit_dot(code, at));
}

fn bayer(p: vec2i) -> f32 {
    let q = vec2u(p) & vec2u(3u);
    var order = array<f32, 16>(0., 8., 2., 10., 12., 4., 14., 6., 3., 11., 1., 9., 15., 7., 13., 5.);
    return (order[q.y * 4u + q.x] + 0.5) / 16.0 - 0.5;
}

fn pixel(id: u32, cell: vec2i, middle: vec2i, step: i32) -> vec3f {
    var c = color_at(middle);
    if id == 0u {
        let size = vec2f(textureDimensions(id_map)) / f32(step);
        let up = 1.0 - f32(cell.y) / size.y;
        c = mix(vec3f(0.85, 0.75, 0.62), vec3f(0.10, 0.32, 0.75), clamp(up * 1.3 - 0.2, 0.0, 1.0));
        let cloud = smooth_noise(vec2f(f32(cell.x) * 0.03 + params.time * 0.12, f32(cell.y) * 0.09));
        if cloud > 0.62 { c = vec3f(0.9, 0.92, 0.95); }
    } else {
        // One dark pixel around everything.
        let near = array<vec2i, 2>(vec2i(step, 0), vec2i(0, step));
        for (var i = 0; i < 2; i++) {
            let other = id_at(middle - near[i]);
            if other >> 8u != id >> 8u { c *= 0.18; break; }
        }
    }
    let dither = bayer(cell);
    let tone = i32(clamp(lightness(c) * 3.6 + dither * 0.9, 0.0, 3.0));
    var green = array<vec3f, 4>(vec3f(0.005, 0.040, 0.012), vec3f(0.030, 0.122, 0.035),
        vec3f(0.24, 0.40, 0.03), vec3f(0.45, 0.62, 0.12));
    let gray = dot(c, vec3f(0.3333));
    let rich = max(mix(vec3f(gray), c, 1.35), vec3f(0.0));
    let steps = floor(sqrt(rich) * 5.0 + dither * 0.8 + 0.5) / 5.0;
    return mix(green[tone], steps * steps, params.color.y);
}

fn edge_at(p: vec2i, reach: i32) -> f32 {
    let limit = vec2i(textureDimensions(id_map)) - 1;
    let q = clamp(p, vec2i(0), limit);
    let id = textureLoad(id_map, q, 0).r;
    let normal = textureLoad(normal_map, q, 0).xyz;
    let depth = textureLoad(depth_map, q, 0);
    var line = 0.0;
    for (var axis = 0; axis < 2; axis++) {
        let offset = select(vec2i(0, reach), vec2i(reach, 0), axis == 0);
        var bend = -2.0 * depth;
        for (var side = -1; side <= 1; side += 2) {
            let r = clamp(q + offset * side, vec2i(0), limit);
            bend += textureLoad(depth_map, r, 0);
            if textureLoad(id_map, r, 0).r != id { line = 1.0; }
            if id != 0u && dot(textureLoad(normal_map, r, 0).xyz, normal) < 0.75 { line = max(line, 0.7); }
        }
        if abs(bend) > 0.08 * depth { line = 1.0; }
    }
    return line;
}

fn stroke(p: vec2f, angle: f32, gap: f32, width: f32) -> f32 {
    let way = vec2f(cos(angle), sin(angle));
    let along = dot(p, vec2f(-way.y, way.x));
    let across = dot(p, way) / gap + smooth_noise(vec2f(along * 0.012, dot(p, way) * 0.02)) * 1.1;
    let pressure = 0.55 + 0.45 * smooth_noise(vec2f(along * 0.03, floor(across) * 7.7));
    return (1.0 - smoothstep(width * 0.6, width, abs(fract(across) - 0.5) * 2.0)) * pressure;
}

fn pencil(p: vec2i) -> vec3f {
    let n = f32(params.supersample);
    let at = vec2f(p) / n;
    let id = id_at(p);
    // Redrawn a few times a second, never quite the same.
    let take = floor(params.time * 5.0) * 19.7;
    let shake = vec2f(smooth_noise(at * 0.035 + take), smooth_noise(at * 0.035 - take + 50.0)) - 0.5;
    let again = vec2f(smooth_noise(at * 0.02 - take + 90.0), smooth_noise(at * 0.02 + take + 30.0)) - 0.5;
    let grain = random(floor(at) + 3.0);
    let paper = vec3f(0.86, 0.83, 0.76) * (0.93 + 0.09 * grain);
    let line = max(edge_at(p + vec2i(shake * 7.0 * n), max(i32(n * 0.8), 1)),
        0.55 * edge_at(p + vec2i(again * 16.0 * n), max(i32(n * 0.5), 1)));
    let depth = textureLoad(depth_map, clamp(p, vec2i(0), vec2i(textureDimensions(id_map)) - 1), 0);
    let clear = exp(-pow(params.near / max(depth, 1e-6) / params.fog_distance, 2.0));
    let graphite = vec3f(0.035, 0.035, 0.05);
    if id == 0u {
        let cloud = smooth_noise(at * vec2f(0.006, 0.014) + 4.0);
        let shade = stroke(at, 0.9, 9.0, 0.35) * smoothstep(0.5, 0.75, cloud) * 0.4;
        return mix(mix(paper, vec3f(0.25, 0.45, 0.8), params.color.z * shade), graphite, max(line, shade * 0.4));
    }
    let c = color_at(p);
    let light = lightness(c);
    let normal = textureLoad(normal_map, p, 0).xyz;
    let angle = 0.75 + floor(atan2(normal.z, normal.x + 0.01) * 1.3) * 0.45;
    var shade = 0.0;
    if light < 0.92 { shade = stroke(at + shake * 3.0, angle, 7.0, 0.62 - light * 0.4) * 0.6; }
    if light < 0.55 { shade = max(shade, stroke(at, angle + 1.1, 6.0, 0.55) * 0.75); }
    if light < 0.3 { shade = max(shade, stroke(at, angle + 0.5, 4.0, 0.8) * 0.9); }
    shade *= 0.65 + 0.35 * grain;
    let hue = c / max(max(c.r, max(c.g, c.b)), 0.001);
    let sheet = mix(paper, paper * mix(vec3f(1.0), hue, 0.55), params.color.z);
    let lead = mix(graphite, hue * hue * 0.3, params.color.z);
    return mix(paper, mix(mix(sheet, lead, shade), graphite, line * (0.75 + 0.25 * grain)), clear);
}

// Lines of text along the bottom, over everything.
fn write_over(at: vec2i, behind: vec3f) -> vec3f {
    let size = vec2i(textureDimensions(id_map)) / params.supersample;
    let dot_size = max(size.y / 450, 1);
    let letter = vec2i(6, 9) * dot_size;
    let top = size.y - i32(params.lines) * letter.y - dot_size * 4;
    if params.lines == 0u || at.y < top - dot_size * 3 { return behind; }
    let p = at - vec2i(dot_size * 6, top);
    let place = vec2i(floor(vec2f(p) / vec2f(letter)));
    if all(place >= vec2i(0)) && place.y < i32(params.lines) && place.x < 100 {
        let code = letters[256 + place.y * 100 + place.x];
        if lit_dot(code, (p - place * letter) / dot_size) { return params.text.rgb; }
    }
    return mix(behind, params.text_box.rgb, params.text_box.a);
}

fn media(at: vec2i) -> vec3f {
    let n = params.supersample;
    let size = vec2i(textureDimensions(id_map)) / n;
    let dot_size = max(size.y / 450, 1);
    let letter = vec2i(6, 9) * dot_size;
    let cell = at / letter;
    let middle = (cell * letter + letter / 2) * n;
    let id = id_at(middle);
    if medium_of(id) == 1u { return ascii(id, cell, (at - cell * letter) / dot_size, middle); }

    let block = 3 * dot_size;
    let square = at / block;
    let inside = (square * block + block / 2) * n;
    let other = id_at(inside);
    if medium_of(other) == 2u { return pixel(other, square, inside, block * n); }

    var sum = vec3f(0.0);
    for (var y = 0; y < n; y++) {
        for (var x = 0; x < n; x++) {
            let p = at * n + vec2i(x, y);
            let own = id_at(p);
            if medium_of(own) != 0u {
                sum += pencil(p);
            } else if own != 0u {
                sum += color_at(p);
            } else {
                sum += params.background.rgb;
            }
        }
    }
    return sum / f32(n * n);
}

// Light passing a black hole is bent towards it, by an angle that falls off with
// distance. What is seen at r is really at r - e * e / r, e being where something
// exactly behind it is spread out into a ring.
fn behind_hole(p: vec2i) -> vec3f {
    let size = params.hole.z;
    if size <= 0.0 { return shade(p); }
    let offset = vec2f(p) + 0.5 - params.hole.xy;
    let r = length(offset);
    let limit = vec2i(textureDimensions(id_map)) - 1;
    // Nothing happens to what is in front.
    if r > size * 12.0 || textureLoad(depth_map, p, 0) > params.hole.w { return shade(p); }
    if r < size { return vec3f(0.0); }
    if r < size * 1.05 + 1.5 { return vec3f(1.0, 0.86, 0.62); }
    let einstein = size * 1.75;
    let fade = 1.0 - smoothstep(size * 6.0, size * 12.0, r);
    // Its surroundings are not on the screen unless the hole nearly is.
    let outside = max(-params.hole.xy, params.hole.xy - vec2f(limit));
    let shown = 1.0 - smoothstep(0.0, size * 2.0, max(outside.x, outside.y));
    let bend = -offset * fade * shown * einstein * einstein / (r * r);
    // Never past the edge of the picture, as nothing beyond it is known.
    let here = vec2f(p);
    let room = select(here, vec2f(limit) - here, bend > vec2f(0.0)) / max(abs(bend), vec2f(0.001));
    let near = max(min(room.x, room.y), 0.001);
    // Close to it, the view is squeezed rather than cut off.
    return shade(vec2i(here + bend * pow(1.0 + pow(near, -3.0), -1.0 / 3.0)));
}

// FINISH
// What a pixel of the finished picture looks like. A game can bring its own.
fn finish(pixel: vec2i) -> vec3f {
    let n = params.supersample;
    var sum = vec3f(0.0);
    for (var y = 0; y < n; y++) {
        for (var x = 0; x < n; x++) {
            sum += behind_hole(pixel * n + vec2i(x, y));
        }
    }
    return sum / f32(n * n);
}
// END OF FINISH

@fragment
fn fs_main(@builtin(position) position: vec4f) -> @location(0) vec4f {
    let pixel = vec2i(position.xy);
    if params.sky != 0u { return vec4f(write_over(pixel, media(pixel)), 1.0); }
    return vec4f(write_over(pixel, finish(pixel)), 1.0);
}
