// Ink on paper. What was drawn says how much ink went where. This is what the
// paper makes of it: ink creeps along its fibres, and settles where it dries last.
//
// tune[0]: the middle of the view, and how much of the world is in it from top to bottom.

fn ink_at(p: vec2i) -> vec3f {
    return -log(max(color_at(p), vec3f(0.006)));
}

fn octaves(p: vec2f) -> f32 {
    return smooth_noise(p) * 0.6 + smooth_noise(p * 2.7 + 9.1) * 0.4;
}

fn finish(pixel: vec2i) -> vec3f {
    let n = params.supersample;
    let size = vec2f(textureDimensions(id_map)) / f32(n);
    // How much of the world a pixel is.
    let scale = params.tune[0].z / size.y;
    let middle = pixel * n + n / 2;
    let kind = id_at(middle) & 255u;
    let at = params.tune[0].xy + (vec2f(pixel) + 0.5 - size * 0.5) * vec2f(scale, -scale);
    let plain = (color_at(pixel * n) + color_at(pixel * n + vec2i(1, 0))
        + color_at(pixel * n + vec2i(0, 1)) + color_at(pixel * n + vec2i(1, 1))) * 0.25;
    if kind != 1u {
        if kind == 2u {
            // Silk: a woven lattice of small lozenges.
            let q = at * 3.4;
            let weave = 0.92 + 0.12 * smooth_noise(at * vec2f(60.0, 9.0));
            let a = abs(fract(q.x + q.y) - 0.5);
            let b = abs(fract(q.x - q.y) - 0.5);
            let line = smoothstep(0.40, 0.46, max(a, b)) * 0.22 + smoothstep(0.17, 0.11, max(a, b)) * 0.16;
            return plain * weave * (1.0 + line);
        }
        if kind == 4u {
            let far = length((vec2f(pixel) / size - 0.5) * vec2f(1.1, 1.2));
            let wood = 0.8 + 0.4 * octaves(at * vec2f(0.25, 5.0));
            return plain * wood * (1.15 - far * 0.9);
        }
        return plain;
    }

    // The paper: long fibres, a little unevenness, a few specks.
    let near = clamp(0.034 / scale, 0.0, 1.0);
    let fibre = smooth_noise(at * vec2f(3.0, 41.0) + octaves(at * 1.7) * 6.0);
    let grain = smooth_noise(at * 27.0);
    let stain = octaves(at * 0.23);
    var paper = vec3f(0.838, 0.775, 0.655) * (0.94 + 0.09 * stain);
    paper *= 1.0 - near * (0.045 * fibre + 0.035 * grain);
    if smooth_noise(at * 9.0 + 70.0) > 0.965 { paper *= 1.0 - 0.10 * near; }

    // Ink creeps a little way out, further along some fibres.
    let creep = (vec2f(octaves(at * 6.0), octaves(at * 6.0 + 40.0)) - 0.5) * 0.085
        + (vec2f(smooth_noise(at * 31.0), smooth_noise(at * 31.0 + 20.0)) - 0.5) * 0.045;
    let p = middle + vec2i(creep / scale * f32(n) * vec2f(1.0, -1.0));
    if (id_at(p) & 255u) != 1u { return paper; }
    let here = (ink_at(p) + ink_at(p + vec2i(1, 1)) + ink_at(p + vec2i(1, 0)) + ink_at(p + vec2i(0, 1))) * 0.25;
    var around = vec3f(0.0);
    let reach = clamp(0.085 / scale, 1.5, 9.0) * f32(n);
    for (var i = 0; i < 8; i++) {
        let angle = f32(i) * 0.7854 + grain;
        let far = reach * select(1.0, 0.55, (i & 1) == 1);
        let q = p + vec2i(vec2f(cos(angle), sin(angle)) * far);
        around += select(ink_at(q), here, (id_at(q) & 255u) != 1u);
    }
    around *= 0.125;
    // More at the edges, where it dries last, and a halo of water beyond them.
    let edge = here - around;
    var ink = here + max(edge, vec3f(0.0)) * 0.55 * smoothstep(vec3f(0.02), vec3f(0.25), here);
    ink = max(ink, around * 0.30 * smoothstep(0.35, 0.8, fibre * 0.5 + grain * 0.5));
    // Pigment gathers in the hollows of the paper. Thin ink shows it most.
    let hollows = 0.72 + 0.56 * mix(0.5, grain * 0.55 + fibre * 0.45, near);
    let thin = exp(-here * 0.9);
    ink *= mix(vec3f(1.0), vec3f(hollows), thin);
    ink *= 0.86 + 0.3 * mix(vec3f(0.5), vec3f(octaves(at * 0.9 + 30.0)), thin);
    return paper * exp(-ink);
}
