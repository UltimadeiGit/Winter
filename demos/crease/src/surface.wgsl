// Paper in the light of a desk lamp. The low byte of an ID says what it is.
const FRONT = 1u;   // patterned paper, whose vertex colour says where water is
const BACK = 2u;    // its plain side
const DESK = 3u;
const PLAIN = 4u;   // paper with a colour of its own, or ink
const SIGN = 5u;    // the same, but always easy to see
const LABEL = 6u;   // held up to the eye, not lying in the light

fn hash21(p: vec2f) -> f32 {
    var q = fract(p.xyx * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

fn noise2(p: vec2f) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash21(i), hash21(i + vec2f(1.0, 0.0)), u.x),
        mix(hash21(i + vec2f(0.0, 1.0)), hash21(i + 1.0), u.x), u.y);
}

// Long fibres pressed into the sheet: about one in each cell, at any angle.
fn fibres(p: vec2f, blur: f32) -> f32 {
    var sum = 0.0;
    let home = floor(p);
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let cell = home + vec2f(f32(x), f32(y));
            let a = hash21(cell + 3.1);
            let middle = cell + vec2f(hash21(cell + 7.7), hash21(cell + 1.9));
            let angle = a * 6.283;
            let d = p - middle;
            let along = dot(d, vec2f(cos(angle), sin(angle)));
            let bow = along * along * (hash21(cell + 5.5) - 0.5) * 0.9;
            let across = dot(d, vec2f(-sin(angle), cos(angle))) + bow;
            let thin = 0.012 + 0.022 * hash21(cell + 9.2);
            let line = (1.0 - smoothstep(thin, thin + blur, abs(across))) * (1.0 - smoothstep(0.35, 0.8, abs(along)));
            sum += line * (hash21(cell + 2.2) * 2.0 - 0.85);
        }
    }
    return sum;
}

fn line(d: f32, wide: f32, blur: f32) -> f32 {
    return 1.0 - smoothstep(wide - blur, wide + blur, abs(d));
}

// Overlapping fans of rings: the traditional pattern for waves.
fn waves(p: vec2f, blur: f32) -> f32 {
    let r = 0.5;
    let row = floor(p.y / (r * 0.5));
    for (var k = -2; k <= 1; k++) {
        let y = row + f32(k);
        let shift = select(0.0, r, (i32(y) & 1) != 0);
        let x = round((p.x - shift) / (2.0 * r)) * 2.0 * r + shift;
        let d = length(p - vec2f(x, y * r * 0.5));
        if d < r {
            var ink = line(d - r, 0.03, blur);
            ink = max(ink, line(d - r * 0.72, 0.022, blur));
            ink = max(ink, line(d - r * 0.46, 0.022, blur));
            return max(ink, 1.0 - smoothstep(r * 0.18, r * 0.18 + blur, d));
        }
    }
    return 0.0;
}

// Hemp leaves: every triangle of a grid joined to its middle.
fn leaves(p: vec2f, blur: f32) -> f32 {
    let size = 0.72;
    let q = p / size;
    let v = q.y * 1.1547;
    let u = q.x - v * 0.5;
    var f = fract(vec2f(u, v));
    if f.x + f.y > 1.0 { f = 1.0 - f; }
    let w = vec3f(f.x, f.y, 1.0 - f.x - f.y);
    let side = min(w.x, min(w.y, w.z)) * 0.866;
    var inner = 9.0;
    if w.x >= w.y || w.x >= w.z { inner = min(inner, select(9.0, abs(w.y - w.z), w.x >= max(w.y, w.z))); }
    inner = min(inner, select(9.0, abs(w.x - w.z), w.y >= max(w.x, w.z)));
    inner = min(inner, select(9.0, abs(w.x - w.y), w.z >= max(w.x, w.y)));
    return max(line(side * size, 0.014, blur), line(inner * 0.5 * size, 0.011, blur));
}

// Circles, each through the middles of its neighbours.
fn circles(p: vec2f, blur: f32) -> f32 {
    let size = 0.5;
    var ink = 0.0;
    for (var k = 0; k < 2; k++) {
        let shift = f32(k) * size * 0.5;
        let q = (fract((p + shift) / size) - 0.5) * size;
        var near = array<vec2f, 5>(vec2f(0.0), vec2f(1.0, 0.0), vec2f(-1.0, 0.0), vec2f(0.0, 1.0), vec2f(0.0, -1.0));
        for (var j = 0; j < 5; j++) {
            ink = max(ink, line(length(q - near[j] * size) - size * 0.5, 0.011, blur));
        }
    }
    return ink;
}

fn blossoms(p: vec2f, blur: f32) -> f32 {
    var ink = 0.0;
    for (var k = 0; k < 2; k++) {
        let q = p / 0.8 + f32(k) * 0.5;
        let cell = floor(q);
        let turn = hash21(cell + f32(k) * 31.0) * 6.283;
        let d = (fract(q) - 0.5) * 0.8;
        let petals = 0.12 + 0.05 * abs(cos((atan2(d.y, d.x) + turn) * 2.5));
        let far = length(d);
        let flower = (1.0 - smoothstep(petals - blur, petals + blur, far)) * smoothstep(0.03 - blur, 0.03 + blur, far);
        ink = max(ink, flower);
    }
    return ink;
}

// Arrow feathers, in stripes.
fn feathers(p: vec2f, blur: f32) -> f32 {
    let x = p.x / 0.4;
    let column = floor(x);
    let slope = abs(fract(x) - 0.5) * 0.4;
    let y = fract((p.y + slope + select(0.0, 0.4, (i32(column) & 1) != 0)) / 0.8);
    let inside = smoothstep(0.0, blur / 0.8, y) * (1.0 - smoothstep(0.5, 0.5 + blur / 0.8, y));
    let gap = 1.0 - line((fract(x) - 0.5) * 0.4, 0.008, blur);
    return inside * gap;
}

fn light_depth(uv: vec2f) -> f32 {
    let size = vec2f(textureDimensions(shadow_map));
    return textureLoad(shadow_map, vec2i(clamp(uv, vec2f(0.0), vec2f(0.9999)) * size), 0);
}

// How much of the lamp can be seen, softer the further away what hides it is.
fn soft_light(world: vec3f, pixel: vec2f) -> f32 {
    let m = globals.light_view_proj;
    let at = (m * vec4f(world, 1.0)).xyz;
    let uv = at.xy * vec2f(0.5, -0.5) + 0.5;
    if any(uv < vec2f(0.0)) || any(uv > vec2f(1.0)) || at.z < 0.0 || at.z > 1.0 { return 1.0; }
    // How large a metre is on the map, and in its depth.
    let across = length(vec3f(m[0].x, m[1].x, m[2].x)) * 0.5;
    let deep = length(vec3f(m[0].z, m[1].z, m[2].z));
    let spin = hash21(pixel) * 6.283;
    var hidden = 0.0;
    var count = 0.0;
    for (var i = 0; i < 9; i++) {
        let angle = spin + f32(i) * 2.39996;
        let r = sqrt((f32(i) + 0.5) / 9.0) * 0.55;
        let depth = light_depth(uv + vec2f(cos(angle), sin(angle)) * r * across);
        if depth < at.z - 0.004 * deep { hidden += (at.z - depth) / deep; count += 1.0; }
    }
    if count == 0.0 { return 1.0; }
    let wide = clamp(hidden / count * 0.13, 0.018, 0.55);
    var lit = 0.0;
    for (var i = 0; i < 16; i++) {
        let angle = spin + f32(i) * 2.39996;
        let r = sqrt((f32(i) + 0.5) / 16.0) * wide;
        let near = uv + vec2f(cos(angle), sin(angle)) * r * across;
        lit += textureSampleCompareLevel(shadow_map, shadow_sampler, near, at.z);
    }
    return lit / 16.0;
}

fn desk(p: vec2f) -> vec3f {
    // A cutting mat on a wooden desk.
    let edge = abs(p) - vec2f(15.5, 10.5);
    let outside = max(edge.x, edge.y);
    if outside < 0.0 {
        let blur = length(fwidth(p)) * 0.7 + 0.004;
        let grid = abs(fract(p - 0.5) - 0.5);
        var ink = line(min(grid.x, grid.y), 0.012, blur) * 0.3;
        let wide = abs(fract(p / 5.0 - 0.5) - 0.5) * 5.0;
        ink = max(ink, line(min(wide.x, wide.y), 0.02, blur) * 0.6);
        ink = max(ink, line(outside + 0.35, 0.03, blur) * 0.8);
        ink *= f32(outside < -0.32);
        let worn = noise2(p * 0.7) * 0.25 + noise2(p * 9.0) * 0.12 + 0.75;
        return mix(vec3f(0.024, 0.088, 0.088) * worn, vec3f(0.22, 0.40, 0.36), ink * 0.55);
    }
    let plank = floor(p.y / 4.2);
    let along = p.x * 0.16 + hash21(vec2f(plank, 3.0)) * 40.0;
    let grain = noise2(vec2f(along * 1.5, p.y * 3.0)) * 0.5 + noise2(vec2f(along * 5.0, p.y * 14.0)) * 0.35 + noise2(vec2f(along * 14.0, p.y * 46.0)) * 0.2;
    let joint = line(fract(p.y / 4.2) * 4.2, 0.03, 0.03);
    return mix(vec3f(0.115, 0.046, 0.02), vec3f(0.27, 0.125, 0.052), grain) * (1.0 - 0.6 * joint);
}

fn surface(s: Surface) -> vec4f {
    let kind = s.id & 255u;
    let p = s.mark;
    let blur = length(fwidth(p)) * 0.6 + 0.002;
    var color = s.color.rgb;
    var rough = 0.0;
    var edge = 0.0;
    if kind == FRONT || kind == BACK {
        let wet = smoothstep(-1.0, 1.0, (s.color.r - 0.5) / max(fwidth(s.color.r), 0.001));
        let page = u32(p.x > 8.0) + u32(p.y > 8.0) * 2u;
        rough = fibres(p * 2.6, blur * 2.6);
        edge = smoothstep(0.55, 1.0, s.color.g);
        if kind == FRONT {
            var land: vec3f;
            var ink: vec3f;
            var print: f32;
            switch page {
                case 0u: { land = vec3f(0.50, 0.62, 0.30); ink = vec3f(0.80, 0.84, 0.54); print = leaves(p, blur); }
                case 1u: { land = vec3f(0.86, 0.55, 0.13); ink = vec3f(0.97, 0.78, 0.36); print = circles(p, blur); }
                case 3u: { land = vec3f(0.86, 0.36, 0.28); ink = vec3f(0.98, 0.72, 0.60); print = blossoms(p, blur); }
                default: { land = vec3f(0.40, 0.30, 0.56); ink = vec3f(0.66, 0.56, 0.78); print = feathers(p, blur); }
            }
            color = mix(land, ink, print * 0.85);
            let sea = mix(vec3f(0.035, 0.12, 0.34), vec3f(0.62, 0.78, 0.86), waves(p, blur));
            // A rim of bare paper where the inks meet.
            let shore = 1.0 - smoothstep(0.10, 0.16, abs(s.color.r - 0.5));
            color = mix(mix(color, sea, wet), vec3f(0.93, 0.88, 0.76), shore);
        } else {
            color = vec3f(0.88, 0.80, 0.66);
            let sea = mix(vec3f(0.20, 0.40, 0.62), vec3f(0.80, 0.84, 0.80), waves(p + 0.13, blur));
            color = mix(color, sea, wet);
        }
        color *= 0.90 + 0.13 * noise2(p * 3.1) + 0.05 * noise2(p * 41.0);
        color += rough * 0.10;
        color = mix(color, vec3f(1.0, 0.97, 0.90), edge * 0.8);
    } else if kind == DESK {
        color = desk(s.world.xz);
    } else {
        // Things too small to have places of their own marked on them.
        let q = select(p, s.world.xy * 2.0 + s.world.z * 1.3, dot(p, p) == 0.0);
        rough = fibres(q * 3.0, length(fwidth(q)) * 2.0 + 0.004);
        color *= 0.95 + 0.08 * noise2(q * 19.0);
        color += rough * 0.03;
    }
    if kind == LABEL { return vec4f(color, 1.0); }

    let lamp = globals.lamps[0].xyz - s.world;
    let far = length(lamp);
    let to_lamp = lamp / far;
    let facing = dot(s.normal, to_lamp);
    let warm = vec3f(1.12, 0.89, 0.62);
    // A pool of light around what the lamp is aimed at.
    let reach = globals.lamps[0].w;
    let pool = 1.0 - smoothstep(0.22, 0.95, length(s.world.xz - globals.lamps[1].xz) / reach) * 0.93;
    var light = vec3f(0.0);
    if facing > 0.0 {
        light = warm * pow(facing, 0.8) * soft_light(s.world + s.normal * 0.02, s.pixel);
    } else if kind != DESK {
        // Paper lets some light through.
        let through = soft_light(s.world - s.normal * 0.05, s.pixel);
        light = vec3f(1.0, 0.62, 0.34) * pow(-facing, 0.7) * 0.62 * through;
    }
    let sky = mix(vec3f(0.40, 0.27, 0.19), vec3f(0.22, 0.24, 0.32), s.normal.y * 0.5 + 0.5);
    var total = light * pool * 1.12 + sky * (0.35 + 0.65 * pool);
    // The far end of the desk is lost in the dark of the room.
    if kind == DESK { total *= 1.0 - smoothstep(0.7, 2.1, length(s.world.xz - globals.lamps[1].xz) / reach); }
    if kind == SIGN { total = max(total, vec3f(0.85)); }
    let bright = dot(total, vec3f(0.33));
    return vec4f(color * total, bright);
}
