// Shade where layers meet, bright cut edges, and the warmth of the lamp.
// tune[0] is the size of the view, the light to fade to, and how deep the shade is.
// The others are which way is right, up and back.

fn spot(p: vec2i, size: vec2f) -> vec3f {
    let depth = textureLoad(depth_map, clamp(p, vec2i(0), vec2i(size) - 1), 0);
    let far = params.near / max(depth, 1e-5);
    let at = (vec2f(p) + 0.5) / size * 2.0 - 1.0;
    return vec3f(at.x * params.tune[0].x * size.x / size.y, -at.y * params.tune[0].x, -1.0) * far;
}

fn finish(pixel: vec2i) -> vec3f {
    let n = params.supersample;
    let size = vec2f(textureDimensions(id_map));
    var sum = vec3f(0.0);
    for (var y = 0; y < n; y++) {
        for (var x = 0; x < n; x++) {
            let p = pixel * n + vec2i(x, y);
            if id_at(p) == 0u { sum += params.background.rgb; } else { sum += color_at(p); }
        }
    }
    var color = sum / f32(n * n);
    let p = pixel * n + n / 2;
    let id = id_at(p);
    let uv = vec2f(pixel) * f32(n) / size;
    if id != 0u && (id & 255u) != 6u {
        let here = spot(p, size);
        let normal = textureLoad(normal_map, p, 0).xyz;
        let facing = vec3f(dot(normal, params.tune[1].xyz), dot(normal, params.tune[2].xyz), dot(normal, params.tune[3].xyz));
        let spin = random(vec2f(pixel)) * 6.283;
        var shade = 0.0;
        // Near, for paper on paper, and wider, for things that stand.
        for (var i = 0; i < 16; i++) {
            let angle = spin + f32(i) * 2.39996;
            let wide = select(0.16, 0.75, i >= 8) * sqrt((f32(i % 8) + 0.6) / 8.0);
            let reach = wide / -here.z / params.tune[0].x * 0.5 * size.y;
            let q = p + vec2i(vec2f(cos(angle), sin(angle)) * reach);
            if (id_at(q) & 255u) == 6u { continue; }
            let to = spot(q, size) - here;
            let d = length(to);
            let rise = max(dot(to, facing) / max(d, 1e-4) - 0.08, 0.0);
            shade += rise * (1.0 - smoothstep(wide * 0.8, wide * 2.5, d));
        }
        shade = min(shade / 16.0 * 2.3, 0.85) * params.tune[0].z;
        // Shade between sheets is brown, never black.
        color *= mix(vec3f(1.0), vec3f(0.34, 0.20, 0.16), shade);
        // The near side of an edge catches the light.
        var step = 0.0;
        var near = array<vec2i, 4>(vec2i(1, 0), vec2i(-1, 0), vec2i(0, 1), vec2i(0, -1));
        for (var k = 0; k < 4; k++) {
            let to = spot(p + near[k] * n, size) - here;
            step = max(step, smoothstep(0.02, 0.05, -dot(to, facing)) * f32(to.z < 0.0));
        }
        let light = textureLoad(color_map, p, 0).a;
        if (id & 255u) != 3u { color = mix(color, vec3f(1.0, 0.94, 0.82) * light, step * 0.35); }
        let round = length((uv - 0.5) * vec2f(1.0, 0.8));
        color *= 1.0 - smoothstep(0.32, 0.72, round) * 0.45;
    }
    // Soft shoulders, a little warmth, and grain.
    color = color * (1.0 + color * 0.18) / (1.0 + color * 0.30);
    color *= 1.0 + (random(vec2f(pixel) + params.time) - 0.5) * 0.025;
    return mix(color, vec3f(0.0), params.tune[0].y);
}
