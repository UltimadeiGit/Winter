// A woodcut, printed from three blocks: black, red and blue. Black is what is left
// standing where nothing was cut. All the shading is cuts, which taper as a gouge
// goes in and comes out, and follow the form of what they are on.

const GROUND = 1u;
const CROWN = 2u;
const BARK = 3u;
const FLAME = 4u;
const WATER = 5u;
const STONE = 6u;
const FRAME = 7u;
const CLOTH = 8u;
const HAT = 9u;
const HILL = 10u;
const SKIN = 11u;
const CHIP = 12u;
const UNCUT = 13u;
// From here on, what is printed flat: signs, letters and pictures.
const INK = 40u;
const PAPER = 41u;
const RED = 42u;
const BLUE = 43u;
const PLANK = 44u;

const paper_color = vec3f(0.82, 0.745, 0.60);
const black = vec3f(0.014, 0.011, 0.012);
const red = vec3f(0.66, 0.045, 0.02);
const blue = vec3f(0.025, 0.20, 0.36);
const sun = vec3f(-0.40, 0.085, -0.91);

fn chance(x: f32, y: f32) -> f32 {
    var h = bitcast<u32>(i32(floor(x))) * 374761393u + bitcast<u32>(i32(floor(y))) * 668265263u;
    h = (h ^ (h >> 13u)) * 1274126177u;
    return f32((h ^ (h >> 16u)) & 0xffffu) / 65535.0;
}

fn hills(p: vec2f) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(chance(i.x, i.y), chance(i.x + 1.0, i.y), u.x),
        mix(chance(i.x, i.y + 1.0), chance(i.x + 1.0, i.y + 1.0), u.x), u.y);
}

// How blurred the edge of a cut is, as part of the way between two cuts.
var<private> soft: f32 = 0.10;

// How much a gouge has taken away: 1 is bare paper. `u` runs along the cuts and `v`
// across them, one cut to each whole number. `tone` is how wide they are.
fn gouge(u: f32, v: f32, tone: f32, long: f32, seed: f32) -> f32 {
    let bent = v + (hills(vec2f(u * 0.13 + seed, v * 0.17)) - 0.5) * 0.9;
    let row = floor(bent);
    let off = abs(fract(bent) - 0.5) * 2.0;
    let x = u / long + chance(row, seed) * 19.0;
    let part = fract(x);
    let luck = chance(row * 7.0 + 3.0, floor(x) + seed);
    let taper = smoothstep(0.0, 0.16, part) * (1.0 - smoothstep(0.45, 1.0, part));
    let deep = mix(tone * taper, tone, smoothstep(0.6, 1.0, tone));
    let wide = deep * (0.72 + 0.62 * luck) - 0.05;
    return 1.0 - smoothstep(wide - soft, wide + soft, off);
}

struct Spot {
    id: u32,
    kind: u32,
    far: f32,
}

fn spot(p: vec2i) -> Spot {
    let q = clamp(p, vec2i(0), vec2i(textureDimensions(id_map)) - 1);
    let id = textureLoad(id_map, q, 0).r;
    let depth = textureLoad(depth_map, q, 0);
    return Spot(id, id & 255u, params.near / max(depth, 1e-6));
}

// The coloured blocks never quite line up with the black one.
fn plate(p: vec2i, press: f32, scale: f32) -> u32 {
    return spot(p + vec2i(vec2f(3.0 + press * 9.0, 2.0 - press * 14.0) * scale)).kind;
}

fn ray(p: vec2f, size: vec2f) -> vec3f {
    let s = (p / size * 2.0 - 1.0) * vec2f(size.x / size.y, -1.0) * params.tune[3].w;
    return params.tune[3].xyz + params.tune[1].xyz * s.x + params.tune[2].xyz * s.y;
}

fn flat_print(kind: u32, at: vec2f, ink: vec3f, sheet: vec3f) -> vec3f {
    switch kind {
        case INK: { return ink; }
        case RED: { return red * (0.92 + 0.12 * hills(at * 0.5)); }
        case BLUE: { return blue; }
        case PLANK: {
            let grain = gouge(at.x * 0.10, at.y * 0.13 + sin(at.x * 0.011) * 0.8, 0.17, 9.0, 5.0);
            return mix(ink, sheet, grain);
        }
        default: { return sheet; }
    }
}

// What changes too slowly to be worked out more than once for each pixel.
struct Sheet {
    // The paper, and the ink as it lies on it.
    paper: vec3f,
    ink: vec3f,
    fibre: f32,
    // How far a knife is from the line it follows.
    shaky: vec2f,
    // How heavily the lines are cut here.
    heavy: f32,
    // How far it is to the edge of the picture.
    inside: f32,
}

fn sheet_at(pixel: vec2i) -> Sheet {
    let size = vec2f(textureDimensions(id_map)) / f32(params.supersample);
    let scale = size.y / 900.0;
    let at = (vec2f(pixel) + 0.5) / scale;
    let fibre = chance(at.x * 1.4, at.y * 1.4);
    let sheet = paper_color * (0.955 + 0.05 * hills(at * vec2f(0.05, 0.35)) + 0.035 * fibre);
    // Ink lies thinner in some places, and misses the deepest dents of the paper.
    let worn = hills(at * 0.03 + 40.0) * 0.6 + hills(at * 0.4) * 0.4;
    let ink = mix(black, vec3f(0.012, 0.055, 0.17), params.tune[0].w);
    let missed = step(0.985 - 0.05 * smoothstep(0.45, 0.8, worn), fibre) * 0.55;
    let shaky = (vec2f(hills(at * 0.11), hills(at * 0.11 + 71.0)) - 0.5) * 3.4
        + (vec2f(hills(at * 0.33 + 9.0), hills(at * 0.33 + 33.0)) - 0.5) * 1.2;
    // Outside the picture there is only paper, with room for words below it.
    let rough = (hills(at * 0.045 + 12.0) - 0.5) * 9.0 + (hills(at * 0.3) - 0.5) * 3.0;
    let margin = 17.0 + params.tune[2].w * 40.0;
    let end = size / scale - at;
    let inside = min(min(at.x, end.x) - margin, min(at.y - margin, end.y - 96.0)) + rough;
    return Sheet(sheet, mix(ink, sheet, missed + 0.035 * worn), fibre, shaky,
        0.75 + 0.9 * hills(at * 0.05 + 5.0), inside);
}

fn id_near(p: vec2i) -> u32 {
    return textureLoad(id_map, clamp(p, vec2i(0), vec2i(textureDimensions(id_map)) - 1), 0).r;
}

fn printed(p: vec2i, on: Sheet) -> vec3f {
    let whole = vec2f(textureDimensions(id_map));
    let scale = whole.y / 900.0;
    let at = vec2f(p) / scale;
    let press = params.tune[1].w;
    let free = params.tune[2].w;
    let sheet = on.paper;
    let ink = on.ink;

    let little = spot(p + vec2i(on.shaky * 0.45 * scale));
    if little.kind >= INK && little.far < 0.5 { return flat_print(little.kind, at, ink, sheet); }
    if on.inside < 0.0 { return sheet; }

    let q = p + vec2i(on.shaky * scale);
    let here = spot(q);

    // Lines are left standing around things, and a little is cut away beyond them,
    // so that black stays apart from black.
    var line = 0.0;
    var halo = 0.0;
    let near_by = clamp(16.0 / here.far, 0.45, 1.25);
    let thin = max(1.5 * on.heavy * near_by, 0.8) * scale;
    let normal = textureLoad(normal_map, clamp(q, vec2i(0), vec2i(whole) - 1), 0).xyz;
    for (var i = 0; i < 8; i++) {
        let angle = f32(i) * 0.7854 + 0.3;
        let way = vec2f(cos(angle), sin(angle));
        let other = id_near(q + vec2i(way * thin));
        if other != here.id { line = 1.0; }
        if here.kind != GROUND && here.kind != UNCUT && here.id != 0u && other == here.id && (here.kind == STONE || here.kind >= FRAME) {
            let n = textureLoad(normal_map, clamp(q + vec2i(way * thin * 0.6), vec2i(0), vec2i(whole) - 1), 0).xyz;
            if dot(n, normal) < 0.8 { line = max(line, 0.8); }
        }
        let to = q + vec2i(way * thin * 2.9);
        if halo > 0.0 || id_near(to) == here.id { continue; }
        let beyond = spot(to);
        if beyond.far < here.far * 0.97 && beyond.kind != CHIP { halo = 1.0; }
    }

    let look = ray(vec2f(p), whole);
    if here.kind >= INK {
        if line > 0.5 { return ink; }
        return flat_print(here.kind, at, ink, sheet);
    }

    let colored = plate(q, press, scale);
    var under = sheet;
    var cut = 0.0;
    var bare = false;
    if here.id == 0u {
        // Everything in the sky leads away from the sun.
        let d = normalize(look);
        let middle = normalize(sun);
        let away = acos(clamp(dot(d, middle), -1.0, 1.0));
        let side = normalize(cross(middle, vec3f(0.0, 1.0, 0.0)));
        let around = atan2(dot(d, cross(side, middle)), dot(d, side)) / 6.28318;
        let shaken = away + (hills(vec2f(around * 40.0 + 80.0, 3.0)) - 0.5) * 0.006;
        if shaken < 0.105 {
            under = red;
            // A few cuts across it.
            cut = 1.0 - gouge(d.x * 24.0, d.y * 95.0, 0.36 * smoothstep(0.03, -0.06, d.y - middle.y), 3.0, 2.0);
            if cut < 0.5 { return sheet; }
        } else if shaken < 0.122 {
            cut = 0.0;
        } else {
            let doubled = clamp(floor(log2(away / 0.17)), 0.0, 3.0);
            let rays = 76.0 * exp2(doubled);
            soft = clamp(rays / (away * 2500.0), 0.02, 0.10);
            let tone = mix(0.86, 0.40, smoothstep(0.12, 1.0, away));
            cut = gouge(away * 20.0, (around + 0.5) * rays, tone, 4.0 + doubled, 1.0 + doubled);
            soft = 0.10;
            cut = max(cut, step(shaken, 0.150));
        }
        cut = max(cut, free);
    } else {
        let place = params.tune[0].xyz + look * here.far;
        let light = textureLoad(color_map, clamp(q, vec2i(0), vec2i(whole) - 1), 0).a;
        // Tools have one size, so what is further off gets fewer cuts.
        let gap = exp2(ceil(log2(here.far * params.tune[3].w * 2.0 / 900.0 * 10.0)));
        let steep = normalize(vec3f(0.0, 1.0, 0.0) - normal * normal.y + vec3f(1e-4, 0.0, 0.0));
        let level = cross(steep, normal);
        let turn = atan2(normal.z, normal.x) / 6.28318 + 0.5;
        let rows = clamp(exp2(round(log2(5.4 / gap))), 5.0, 40.0);
        let round_cut = vec2f(place.y / gap, turn * rows);
        switch here.kind {
            case GROUND: {
                // Long furrows, that sway a little.
                let sway = sin(place.x * 0.21 + place.z * 0.05) * 1.1 + sin(place.x * 0.07 - 1.0) * 1.7;
                let tone = mix(0.14, 1.06, smoothstep(0.15, 0.6, light));
                let patches = hills(place.xz * 0.16);
                cut = gouge(place.x / gap, (place.z + sway) / gap * 0.62, tone - 0.42 * patches * patches * step(0.3, light), 9.0, 0.0);
            }
            case UNCUT: {
                // What nobody has cut yet, but for a few slips of the tool.
                let slips = gouge(place.x / gap + place.z * 0.3, (place.z - place.x * 0.35) / gap * 0.6, 0.20, 5.0, 3.0);
                cut = slips * step(0.62, hills(place.xz * 0.11 + 7.0));
                // Once somebody has got out, all of it is cleared away.
                let cleared = clamp(free * 2.4 - 1.2 * hills(at * 0.006 + 3.0), 0.0, 1.0) * 1.3;
                if cleared > 0.0 { cut = max(cut, gouge(at.x * 0.05 + at.y * 0.02, (at.y - at.x * 0.3) * 0.07, cleared, 5.0, 13.0)); }
            }
            case CROWN: {
                let tone = 0.10 + 0.78 * smoothstep(0.02, 0.85, light) + 0.10 * hills(round_cut * vec2f(0.4, 1.0));
                cut = gouge(round_cut.x + f32(here.id >> 8u) * 0.37, round_cut.y, tone, 5.5, f32((here.id >> 8u) & 31u));
            }
            case BARK: { cut = gouge(round_cut.x, turn * 6.0, 0.15 + 0.5 * light, 7.0, 3.0); }
            case FLAME: {
                // The heart of a fire is bare paper.
                let facing = -dot(normal, normalize(look));
                let lick = hills(vec2f(turn * 14.0, place.y * 2.0 - floor(params.time * 8.0) * 0.7));
                bare = facing > 0.86 + 0.13 * lick && place.y < 1.3;
                cut = 1.0 - gouge(round_cut.x * 0.7, turn * 9.0, 0.34 * (1.0 - facing), 4.0, 8.0);
            }
            case WATER: {
                let t = floor(params.time * 5.0) * 0.16;
                let swell = sin(place.x * 1.1 + t * 2.0 + sin(place.z * 0.9) * 1.2) * 0.17;
                let lines = gouge(place.x / gap + t * 2.0, (place.z + swell) / gap * 0.55, 0.42, 7.0, 4.0);
                cut = 1.0 - lines * 0.98;
                bare = gouge(place.x / gap - t * 3.0, (place.z + swell) / gap * 0.55 + 0.5, 0.36 * light - 0.10, 5.0, 6.0) > 0.5;
            }
            case STONE: {
                let tone = 0.10 + 0.85 * smoothstep(0.0, 0.8, light);
                cut = gouge(dot(place, level) / gap, dot(place, steep) / gap + normal.x * 3.0, tone, 6.0, floor(turn * 9.0));
                if normal.y > 0.75 { cut = gouge(place.x / gap, place.z / gap, 0.9 * light, 5.0, 2.0); }
            }
            case FRAME: {
                // A border of teeth, as cut into the edge of a block.
                let along = dot(place, level) * 0.95;
                let tooth = abs(fract(along) - 0.5) * 2.0;
                let up = place.y / 1.7;
                cut = step(tooth, 1.0 - (up - 0.18) / 0.55) * step(0.18, up);
                cut = max(cut, step(0.83, up) * step(up, 0.91));
                if normal.y > 0.7 {
                    cut = gouge(place.x / gap, place.z / gap, 0.40, 7.0, 7.0);
                }
            }
            case CLOTH: { cut = gouge(place.y / gap * 0.8, turn * 13.0, 0.42 + 0.5 * light, 6.0, 1.0); }
            case HAT: {
                cut = 1.0 - gouge(place.y / gap, turn * 12.0, 0.4 * (1.0 - light), 6.0, 2.0);
            }
            case HILL: {
                let far_gap = gap * 0.8;
                let tone = 0.06 + 0.8 * smoothstep(0.0, 0.8, light) * smoothstep(-5.0, 9.0, place.y);
                cut = gouge(dot(place, steep) / far_gap, dot(place, level) / far_gap, tone, 7.0, floor(turn * 13.0));
            }
            default: { cut = 1.0; }
        }
    }
    // The plates lie under the black, and slip out from under it.
    if here.id != 0u || colored != 0u {
        under = sheet;
        if colored == FLAME || colored == HAT { under = red; }
        if colored == WATER { under = blue; }
        if bare { under = sheet; }
    }
    if halo > 0.0 { cut = 1.0; }
    cut = min(cut, 1.0 - line);
    // Chatter: ridges the gouge left behind in the big clearings.
    if here.kind == GROUND && cut > 0.9 && gouge(at.x * 0.06, at.y * 0.16, 0.10, 5.0, 11.0) > 0.6 && on.fibre > 0.35 {
        cut = 0.25;
    }
    return mix(ink, under * mix(vec3f(1.0), sheet / paper_color, 0.6), cut);
}

fn finish(pixel: vec2i) -> vec3f {
    let n = params.supersample;
    let on = sheet_at(pixel);
    // Bare paper is the same all over.
    if on.inside < -8.0 && pixel.y < i32(textureDimensions(id_map).y) / n * 7 / 8 { return on.paper; }
    var sum = vec3f(0.0);
    for (var y = 0; y < n; y++) {
        for (var x = 0; x < n; x++) { sum += printed(pixel * n + vec2i(x, y), on); }
    }
    return sum / f32(n * n);
}
