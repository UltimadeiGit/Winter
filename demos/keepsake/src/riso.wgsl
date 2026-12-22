// A risograph has one drum for each ink. Every ink is printed on its own, as dots or
// solid, never quite in the same place as the last one, and shows through the next.
//
// The surface of a thing is its recipe: two bits for each of pink, teal, yellow and
// blue. Blue also draws the shadows and the outlines.

// How far the plates have slipped, how far away things are at scale 1, how much of
// the night there is, and unused.
fn slip() -> f32 { return params.tune[0].x; }

fn unit() -> f32 { return f32(textureDimensions(id_map).y / u32(params.supersample)) / 900.0; }

fn recipe(id: u32) -> vec4f {
    return vec4f(vec4u(id, id >> 2u, id >> 4u, id >> 6u) & vec4u(3u)) / 3.0;
}

// Where this pass of the paper put the plate of an ink.
fn shifted(ink: i32) -> vec2f {
    var ways = array<vec2f, 4>(vec2f(-1.7, 0.9), vec2f(1.5, 1.2), vec2f(0.6, -1.8), vec2f(0.0, 0.0));
    let take = floor(params.time * 4.0);
    let shake = vec2f(random(vec2f(take, f32(ink) * 3.1)), random(vec2f(f32(ink) * 5.7, take))) - 0.5;
    return (ways[ink] * (1.0 + slip() * 9.0) + shake * (0.7 + slip() * 8.0)) * unit();
}

// Dots on a grid that is turned by a different angle for each ink.
fn dots(at: vec2f, ink: i32, amount: f32) -> f32 {
    if amount > 0.97 { return 1.0; }
    if amount < 0.03 { return 0.0; }
    var angles = array<f32, 4>(1.309, 0.262, 0.0, 0.785);
    var sizes = array<f32, 4>(6.2, 6.2, 5.6, 5.0);
    let c = cos(angles[ink]);
    let s = sin(angles[ink]);
    let p = vec2f(at.x * c - at.y * s, at.x * s + at.y * c) / (sizes[ink] * unit()) * 3.14159265;
    let level = 0.5 + 0.25 * (cos(p.x * 2.0) + cos(p.y * 2.0));
    return smoothstep(-0.10, 0.10, amount - 1.0 + level * 0.94 + 0.03);
}

fn outline(p: vec2i, id: u32) -> f32 {
    let object = id >> 8u;
    let reach = max(i32(1.1 * unit() * f32(params.supersample)), 1);
    let depth = textureLoad(depth_map, p, 0);
    var line = 0.0;
    var near = array<vec2i, 4>(vec2i(1, 0), vec2i(0, 1), vec2i(-1, 0), vec2i(0, -1));
    let limit = vec2i(textureDimensions(id_map)) - 1;
    for (var i = 0; i < 4; i++) {
        let q = clamp(p + near[i] * reach, vec2i(0), limit);
        let other = textureLoad(id_map, q, 0).r;
        // The nearer of the two draws the line. Snow and glass have none.
        if other >> 8u != object && object > 9u && textureLoad(depth_map, q, 0) < depth { line = 1.0; }
    }
    return line;
}

// How much of an ink there should be at a sample.
fn amount(p: vec2i, ink: i32) -> f32 {
    let limit = vec2i(textureDimensions(id_map)) - 1;
    let q = clamp(p, vec2i(0), limit);
    let id = textureLoad(id_map, q, 0).r;
    let size = vec2f(limit);
    if id == 0u {
        // The sky fades upwards.
        let up = 1.0 - f32(q.y) / size.y;
        return params.tune[1][ink] * (1.0 - smoothstep(0.1, 1.0, up)) + params.tune[2][ink] * smoothstep(0.3, 1.0, up);
    }
    let light = textureLoad(color_map, q, 0).a;
    let away = params.near / max(textureLoad(depth_map, q, 0), 1e-7) * params.tune[0].y;
    let fade = 1.0 - 0.70 * smoothstep(17.0, 40.0, away);
    let own = recipe(id)[ink];
    if ink < 3 {
        // The brightest side lets some paper through.
        return own * fade * (1.0 - 0.25 * smoothstep(0.82, 1.0, light));
    }
    let shade = (1.0 - smoothstep(0.02, 0.72, light)) * 0.62;
    return max(max(own, shade) * fade, outline(q, id) * 0.99 * fade);
}

fn finish(pixel: vec2i) -> vec3f {
    let n = params.supersample;
    let u = unit();
    let size = vec2f(textureDimensions(id_map)) / f32(n);
    let at = vec2f(pixel) + 0.5;

    let fibre = smooth_noise(at * vec2f(0.35, 0.11) / u) * 0.5 + random(at) * 0.5;
    var color = vec3f(0.905, 0.862, 0.765) * (0.955 + 0.06 * fibre);

    var drums = array<vec3f, 4>(vec3f(1.0, 0.075, 0.30), vec3f(0.0, 0.40, 0.42),
        vec3f(1.0, 0.76, 0.0), vec3f(0.030, 0.040, 0.215));

    // The inks stop short of the edge of the sheet.
    let margin = 15.0 * u;
    let run = floor(params.time * 4.0);
    // Light inks first, as a printer would.
    var order = array<i32, 4>(2, 0, 1, 3);
    for (var k = 0; k < 4; k++) {
        let ink = order[k];
        let shift = shifted(ink);
        let inside = min(min(at.x - shift.x, at.y - shift.y), min(size.x - at.x + shift.x, size.y - at.y + shift.y)) - margin;
        if inside < 0.0 { continue; }
        var cover = 0.0;
        for (var y = 0; y < n; y++) {
            for (var x = 0; x < n; x++) {
                let p = vec2f(pixel * n + vec2i(x, y)) - shift * f32(n);
                cover += dots(p / f32(n), ink, amount(vec2i(p), ink));
            }
        }
        cover /= f32(n * n);
        // Ink lies unevenly: specks where the paper refused it, and bands of the drum.
        let grain = random(floor(at / max(u, 1.0)) + f32(ink) * 37.0);
        let patch_ = smooth_noise(at * 0.013 / u + f32(ink) * 11.0);
        let band = 0.5 + 0.5 * sin(at.y * 0.031 / u + f32(ink) * 2.0 + run * 0.02);
        cover *= 0.97 - 0.26 * grain * grain - 0.13 * patch_ * band;
        if grain > 0.992 { cover *= 0.35; }
        color *= mix(vec3f(1.0), drums[ink], cover);
    }
    return color;
}
