// Stained glass, lead, stone, and the light that comes through.
//
// The glass is in the plane z = 0 and the sun is behind it. Whatever is in front
// is lit by finding where the ray that reaches it came through the window, and
// reading the colour there off the picture.

const GLASS = 1u;
const LEAD = 2u;
const POOL = 3u;
const SHADE = 4u;
const WALL = 5u;
const FLOOR = 6u;
const BIRD = 7u;
const SHARD = 8u;
const COLUMN = 9u;

// The way sunlight travels, for each metre towards you.
const SUN = vec3f(0.22, -0.75, 1.0);

// Worked out once for each pixel.
var<private> size: vec2f;
var<private> ahead: vec3f;
var<private> side: vec3f;
var<private> up: vec3f;

fn look() {
    size = vec2f(textureDimensions(id_map));
    ahead = params.tune[1].xyz;
    side = normalize(cross(ahead, vec3f(0.0, 1.0, 0.0)));
    up = cross(side, ahead);
}

// The ray through a pixel, one metre long along the view.
fn ray(p: vec2f) -> vec3f {
    let q = (p / size * 2.0 - 1.0) * vec2f(size.x / size.y, -1.0) * params.tune[0].w;
    return ahead + side * q.x + up * q.y;
}

// Where a place is on the screen, and how far away.
fn onto(at: vec3f) -> vec3f {
    let to = at - params.tune[0].xyz;
    let z = max(dot(to, ahead), 0.01);
    let q = vec2f(dot(to, side), dot(to, up)) / (z * params.tune[0].w);
    return vec3f((q * vec2f(size.y / size.x, -1.0) * 0.5 + 0.5) * size, z);
}

fn kind_at(p: vec2i) -> u32 { return id_at(p) & 255u; }

// What the window lets through at a pixel. Stone is black in the picture this
// reads, and lead nearly so.
fn through(p: vec2f) -> vec3f {
    let q = vec2i(p);
    if any(q < vec2i(0)) || any(q >= vec2i(size)) { return vec3f(0.0); }
    return textureLoad(color_map, q, 0).rgb;
}

// The sky outside, as bright as it is behind a place on the window.
fn sky(w: vec2f) -> f32 {
    let day = params.tune[1].w;
    let sun = params.tune[2].zw;
    let d = distance(w, sun);
    let cloud = smooth_noise(w * vec2f(0.10, 0.17) + vec2f(params.time * 0.05, 3.0));
    let leaf = smooth_noise(w * 0.8 + vec2f(sin(params.time * 0.4) * 0.6, params.time * 0.05));
    let branches = 1.0 - 0.28 * smoothstep(0.50, 0.68, leaf) * smoothstep(22.0, 6.0, w.y);
    return (0.75 + 0.45 * cloud + day * 0.35 + (0.7 + day * 1.1) * exp(-d * d / 45.0)) * branches;
}

fn turned(p: vec2f, a: f32) -> vec2f {
    let c = cos(a);
    let s = sin(a);
    return vec2f(p.x * c - p.y * s, p.x * s + p.y * c);
}

// Bubbles caught in the glass: how much light one adds or takes away.
fn bubbles(p: vec2f, wide: f32) -> f32 {
    let cell = floor(p / wide);
    let pick = random(cell + 0.5);
    if pick < 0.72 { return 0.0; }
    let middle = vec2f(random(cell + 11.0), random(cell + 23.0)) * 0.6 + 0.2;
    let radius = (0.05 + 0.13 * random(cell + 5.0));
    let d = length((p / wide - cell - middle) * vec2f(1.0, 0.65)) / radius;
    return 0.5 * exp(-d * d * 3.0) - 0.55 * exp(-pow((d - 1.0) * 4.5, 2.0));
}

// How bright the light is that comes through at a place, how much of it is
// coloured, and how much is yours.
fn glass_at(p: vec2i, w: vec2f) -> vec3f {
    let n = textureLoad(normal_map, p, 0).xyz;
    let seed = n.y / n.z;
    let own = n.x / n.z;
    let q = turned(w, seed * 9.0) + own * 7.0;
    // Drawn out in streaks as it was made, and rippled.
    let streak = smooth_noise(q * vec2f(0.8, 6.0)) * 0.6 + smooth_noise(q * vec2f(1.7, 19.0) + 9.0) * 0.4;
    let wave = smooth_noise(q * 2.3 + 30.0) - smooth_noise(q * 2.3 + vec2f(30.12, 30.09));
    let seen = w + vec2f(wave, streak - 0.5) * 2.2;
    var light = sky(seen) * (0.72 + 0.55 * streak + wave * 2.2 + own * 0.12);
    light += bubbles(q, 0.55) * 0.8 + bubbles(q + 40.0, 0.23) * 0.45;
    let near = distance(w, params.tune[2].xy);
    return vec3f(max(light, 0.05) * (1.75 + 0.7 * params.tune[3].w), streak, exp(-near * near / 1.6));
}

fn glass(p: vec2i, here: vec3f) -> vec3f {
    let c = textureLoad(color_map, p, 0).rgb;
    // Thick glass takes out more of the light it does not like.
    let top = max(c.r, max(c.g, c.b));
    let pure = c / max(top, 0.0001);
    let tinted = pow(pure, vec3f(0.80 + 0.45 * (1.0 - here.y))) * top;
    let lamp = params.tune[3].rgb * 0.9 + 0.1;
    return tinted * here.x + (tinted * 2.2 + lamp * 0.05) * here.z;
}

fn lead(p: vec2i, bloom: vec3f, w: vec3f) -> vec3f {
    let c = textureLoad(color_map, p, 0).rgb;
    let n = textureLoad(normal_map, p, 0).xyz;
    let rough = smooth_noise(w.xy * 9.0) * 0.6 + smooth_noise(w.xy * 23.0) * 0.4;
    let shine = pow(max(dot(n, normalize(vec3f(-0.35, 0.62, 0.70))), 0.0), 14.0);
    let rim = 1.0 - clamp(n.z, 0.0, 1.0);
    let hot = max(c - 0.02, vec3f(0.0));
    return vec3f(0.0035, 0.0035, 0.0045) + vec3f(0.050, 0.055, 0.070) * shine * (0.4 + rough)
        + bloom * (0.03 + 0.22 * rim * rim) + hot * vec3f(2.4, 1.5, 1.0) * (0.35 + 1.5 * pow(clamp(n.z, 0.0, 1.0), 3.0));
}

// Light that has come through the window and reaches a place in front of it.
fn sunlit(at: vec3f, spread: f32, turn: f32) -> vec3f {
    if at.z < 0.05 { return vec3f(0.0); }
    let from_window = at - SUN * at.z;
    var sum = vec3f(0.0);
    for (var i = 0; i < 6; i++) {
        let a = turn + f32(i) * 2.4;
        let r = sqrt((f32(i) + 0.5) / 6.0) * spread;
        sum += through(onto(from_window + vec3f(cos(a) * r, sin(a) * r, 0.0)).xy);
    }
    return sum / 6.0;
}

fn stone(at: vec3f, flat: vec2f, block: vec2f) -> f32 {
    let row = floor(flat.y / block.y);
    let q = vec2f(flat.x + block.x * 0.5 * (row % 2.0), flat.y);
    let cell = floor(q / block);
    let f = abs(fract(q / block) - 0.5) * block;
    let joint = min(block.x * 0.5 - f.x, block.y * 0.5 - f.y);
    let grain = smooth_noise(flat * 3.0) * 0.5 + smooth_noise(flat * 11.0) * 0.5;
    return (0.62 + 0.3 * random(cell + 2.0) + 0.35 * (grain - 0.5)) * (0.45 + 0.55 * smoothstep(0.0, 0.07, joint));
}

fn finish(pixel: vec2i) -> vec3f {
    let n = params.supersample;
    let middle = pixel * n + n / 2;
    let p = vec2f(middle);
    look();
    let kind = kind_at(middle);
    let jitter = random(vec2f(pixel) + fract(params.time) * 17.0);
    let turn = jitter * 6.283;

    // Glow from the glass around, near and far, and how close the lead is.
    var bloom = vec3f(0.0);
    var wide = vec3f(0.0);
    var dark = 0.0;
    let reach = size.y / 1080.0;
    var sums = vec2f(0.0);
    for (var i = 0; i < 44; i++) {
        let a = turn + f32(i) * 2.39996;
        let k = (f32(i) + jitter) / 44.0;
        let r = k * k * 210.0;
        let c = through(p + vec2f(cos(a), sin(a)) * r * reach);
        // Each stands for more of the picture the further out it is.
        let weights = vec2f(exp(-r / 16.0), 0.05 + r / 210.0) * (0.03 + k);
        bloom += c * weights.x;
        wide += c * weights.y;
        sums += weights;
    }
    let scale = onto(vec3f(params.tune[2].xy, 0.0)).z * params.tune[0].w * 2.0 / size.y;
    for (var i = 0; i < 20; i++) {
        let a = turn + f32(i) * 2.39996;
        let r = sqrt((f32(i) + 0.5) / 20.0) * 0.26 / scale;
        dark += f32(kind_at(vec2i(p + vec2f(cos(a), sin(a)) * r)) == LEAD) / 20.0;
    }
    bloom /= sums.x;
    wide *= 0.9 / sums.y;

    let depth = textureLoad(depth_map, middle, 0);
    let eye = params.tune[0].xyz;
    let way = ray(p + 0.5);
    let far = select(params.near / max(depth, 1e-5), 160.0, kind == 0u);
    let at = eye + way * far;

    var sum = vec3f(0.0);
    var stony = vec3f(0.0);
    if kind == WALL || kind == COLUMN || kind == FLOOR || kind == POOL || kind == SHADE {
        let normal = textureLoad(normal_map, middle, 0).xyz;
        if kind == WALL {
            let rough = stone(at, at.xy + vec2f(0.0, at.z), vec2f(3.4, 1.7));
            let facing = 1.0 - normal.z;
            stony = rough * (vec3f(0.011, 0.012, 0.020) + wide * (0.16 + 0.9 * facing) + bloom * 0.25 * facing);
        } else if kind == COLUMN {
            let rough = stone(at, vec2f(atan2(normal.x, normal.z) * 1.6, at.y), vec2f(5.1, 2.6));
            let back = clamp(-normal.z * 0.8 + 0.25, 0.0, 1.0);
            let lit = sunlit(at, 0.7, turn) * max(dot(normal, -normalize(SUN)), 0.0);
            stony = rough * (vec3f(0.008, 0.009, 0.015) + lit * 1.5 + wide * back * 0.8);
        } else {
            let rough = stone(at, at.xz + vec2f(1.6, 0.0), vec2f(3.2, 3.2));
            // Straight off the copy of the window that lies there, blurred, as
            // the sun is not a point.
            var pool = vec3f(0.0);
            for (var i = 0; i < 14; i++) {
                let a = turn + f32(i) * 2.39996;
                let r = sqrt((f32(i) + 0.5) / 14.0) * (0.10 + at.z * 0.012);
                let q = vec2i(onto(at + vec3f(cos(a) * r, 0.0, sin(a) * r)).xy);
                if all(q >= vec2i(0)) && all(q < vec2i(size)) && kind_at(q) == POOL {
                    pool += color_at(q);
                }
            }
            pool *= sky(at.xz * 0.5) / 14.0;
            // The floor is polished by feet, and mirrors the window.
            let grain = smooth_noise(at.xz * 1.3) - 0.5;
            var mirror = vec3f(0.0);
            for (var i = 0; i < 6; i++) {
                let back = vec3f(way.x + grain * 0.05, -way.y + (f32(i) + jitter - 3.0) * 0.035, way.z);
                if back.z < -0.01 { mirror += through(onto(at + back * (at.z / -back.z)).xy) / 6.0; }
            }
            let graze = pow(1.0 - clamp(-normalize(way).y, 0.0, 1.0), 3.0);
            stony = rough * (vec3f(0.007, 0.008, 0.014) + pool * 1.5 + wide * 0.05) + mirror * (0.05 + 0.4 * graze) * rough;
        }
    }

    // Glass is much the same all over a pixel, but its edges are not.
    var in_glass = vec3f(-1.0);
    for (var y = 0; y < n; y++) {
        for (var x = 0; x < n; x++) {
            let q = pixel * n + vec2i(x, y);
            let here = kind_at(q);
            let w = eye + ray(vec2f(q) + 0.5) * (params.near / max(textureLoad(depth_map, q, 0), 1e-5));
            switch here {
                case GLASS: {
                    if in_glass.x < 0.0 { in_glass = glass_at(q, w.xy); }
                    sum += glass(q, in_glass) * (1.0 - 0.75 * smoothstep(0.0, 0.62, dark)); }
                case LEAD: { sum += lead(q, bloom, w); }
                case BIRD: { sum += color_at(q) * (2.0 + smooth_noise(w.xy * 9.0) * 1.2); }
                case SHARD: {
                    let normal = textureLoad(normal_map, q, 0).xyz;
                    let shine = pow(abs(dot(normal, normalize(vec3f(0.2, 0.5, 0.8)))), 20.0);
                    sum += color_at(q) * (0.55 + 1.2 * smooth_noise(w.xy * 3.0)) + shine * 0.5;
                }
                case 0u: { sum += vec3f(0.002, 0.002, 0.004); }
                default: { sum += stony; }
            }
        }
    }
    var c = sum / f32(n * n);

    // Beams: dust in front of the window, each speck lit by the glass its light
    // came through.
    let limit = select(far, eye.z / max(-way.z, 0.01), way.z < 0.0);
    let end = min(far, limit);
    let start = max(end - 34.0, 0.5);
    var beam = vec3f(0.0);
    for (var i = 0; i < 32; i++) {
        let k = (f32(i) + jitter) / 32.0;
        // Closer together near the window.
        let speck = eye + way * mix(end, start, k * k);
        let from_window = speck - SUN * speck.z;
        let dust = 0.6 + 0.8 * smooth_noise(speck.xy * 0.35 + vec2f(params.time * 0.08, speck.z * 0.3));
        beam += through(onto(from_window).xy) * dust * k;
    }
    let day = params.tune[1].w;
    c += beam * (0.0045 + 0.0105 * day + 0.0125 * params.tune[3].w);
    c += bloom * 0.16 + wide * (0.035 + 0.03 * day);

    // A halo around you, so that you are never lost.
    let you = onto(vec3f(params.tune[2].xy, 0.1));
    let off = distance(p, you.xy) * scale;
    c += (params.tune[3].rgb + 0.08) * (0.30 * exp(-off * off * 1.3) + 0.05 / (1.0 + off * off * 2.0)) * (1.0 - 0.7 * params.tune[3].w);

    let edge = length((p / size - 0.5) * vec2f(1.0, 0.8));
    c *= 1.0 - 0.55 * smoothstep(0.38, 0.72, edge);
    // Bright light washes out a little, as on film, but keeps its hue.
    let top = max(c.r, max(c.g, c.b));
    let shown = (1.0 - exp(-top * 1.25)) / max(top, 0.0001);
    c = mix(c * shown, 1.0 - exp(-c * 1.25), 0.45);
    return c + (jitter - 0.5) / 255.0;
}
