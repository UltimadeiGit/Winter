// Wool in the light of a window. This takes the place of the ink in ink.wgsl.
//
// tune[0]: the eye, and the tangent of half the angle of view
// tune[1]: which way it looks, and the distance that is sharp
// tune[2]: towards the light, and how late it is, from 0 to 1
// tune[3]: how strong the blur is, how much of the window's shape shows, how far
//          away the haze is, and how bright it all is

const NOTHING = 0u;
const LABEL = 2u;
const HARD = 3u;
const PANE = 4u;
const WOOD = 5u;

struct Seen {
    color: vec3f,
    distance: f32,
}

fn limit(p: vec2i) -> vec2i {
    return clamp(p, vec2i(0), vec2i(textureDimensions(id_map)) - 1);
}

// The room beyond the knitting.
fn room(uv: vec2f) -> vec3f {
    let low = vec3f(0.30, 0.17, 0.10);
    let high = vec3f(0.62, 0.44, 0.30);
    return mix(low, high, smoothstep(0.0, 1.0, uv.y)) * 0.55;
}

fn distance_at(p: vec2i) -> f32 {
    return params.near / max(textureLoad(depth_map, p, 0), 1e-5);
}

fn place_of(p: vec2i, distance: f32) -> vec3f {
    let size = vec2f(textureDimensions(id_map));
    let uv = (vec2f(p) + 0.5) / size * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0);
    let ahead = params.tune[1].xyz;
    let side = normalize(cross(ahead, vec3f(0.0, 1.0, 0.0)));
    let t = params.tune[0].w;
    let way = ahead + side * uv.x * t * size.x / size.y + cross(side, ahead) * uv.y * t;
    return params.tune[0].xyz + way * distance;
}

// At the end the whole sill is in view, and so is the light of the whole window.
fn window_size() -> f32 { return select(1.0, 5.0, params.tune[3].z > 200.0); }

// What is outside: trees and sky, far too near to see sharply.
fn garden(at: vec3f) -> vec3f {
    let bent = vec2f(smooth_noise(at.xy * 0.09), smooth_noise(at.yx * 0.09 + 40.0)) * 9.0;
    let q = (at.xy + bent) * vec2f(0.045, 0.06);
    let leaves = smooth_noise(q + 3.0) * 0.5 + smooth_noise(q * 2.1 + 11.0) * 0.3
        + smooth_noise(q * 4.7 + 23.0) * 0.2;
    let high = saturate((at.y + 2.0) / 46.0);
    let sky = mix(vec3f(1.15, 0.98, 0.76), vec3f(0.62, 0.85, 1.12), high);
    let green = mix(vec3f(0.42, 0.55, 0.22), vec3f(0.70, 0.74, 0.36), smooth_noise(q * 4.0));
    let tree = smoothstep(0.38, 0.66, leaves + 0.36 - high * 0.85);
    // Round spots of sun between the leaves.
    let cell = floor(at.xy / 3.2);
    let middle = (cell + 0.3 + 0.4 * vec2f(random(cell), random(cell + 9.0))) * 3.2;
    let spot = 1.0 - smoothstep(0.75, 1.0, distance(at.xy, middle) / (0.7 + 0.8 * random(cell + 4.0)));
    let color = mix(sky, green, tree);
    return color + vec3f(0.55, 0.48, 0.30) * spot * tree * step(0.45, random(cell + 2.0));
}

// Light through a window with bars across it.
fn panes(at: vec3f) -> f32 {
    let light = params.tune[2].xyz;
    let side = normalize(cross(light, vec3f(0.0, 1.0, 0.0)));
    let up = cross(side, light);
    let q = vec2f(dot(at, side) + params.time * 0.05, dot(at, up)) / vec2f(3.1, 3.4)
        / window_size();
    let bars = abs(fract(q) - 0.5) * 2.0;
    let edge = 1.0 - smoothstep(vec2f(0.80), vec2f(0.98), bars);
    // Every fourth is the wall between two windows.
    let wall = select(1.0, 0.0, i32(floor(q.x)) % 4 == 0);
    return edge.x * edge.y * wall;
}

fn wool(p: vec2i) -> Seen {
    let id = textureLoad(id_map, p, 0).r;
    if id == 0u {
        let size = vec2f(textureDimensions(id_map));
        return Seen(room(1.0 - vec2f(p) / size), 200.0);
    }
    let surface = id & 255u;
    let raw = textureLoad(color_map, p, 0);
    let normal = textureLoad(normal_map, p, 0).xyz;
    let distance = distance_at(p);
    let at = place_of(p, distance);
    let view = normalize(params.tune[0].xyz - at);
    // The colour comes multiplied by one of two tones, which the light tells apart.
    let dyed = raw.rgb / select(0.36, 1.0, raw.a > 0.7);
    if surface == PANE { return Seen(raw.rgb * garden(at) * 1.35, distance); }
    let facing = saturate(dot(normal, view));
    if surface == LABEL {
        return Seen(dyed * (0.35 + 0.75 * facing * facing), 0.0);
    }

    // Edges of shadows, made soft.
    var light = raw.a * 2.0;
    let reach = i32(clamp(9.0 * f32(params.supersample) * 10.0 / distance / 2.0, 1.0, 12.0));
    var around = array<vec2i, 4>(vec2i(1, 2), vec2i(-2, 1), vec2i(-1, -2), vec2i(2, -1));
    for (var i = 0; i < 4; i++) {
        light += textureLoad(color_map, limit(p + around[i] * reach / 2), 0).a;
    }
    light = saturate((light / 6.0 - 0.36) / 0.55);

    let late = params.tune[2].w;
    let window = mix(1.0, panes(at), select(params.tune[3].y, 0.0, at.z < -31.0));
    let sun = mix(vec3f(1.45, 1.18, 0.86), vec3f(0.95, 1.0, 1.25), late);
    let air = mix(vec3f(0.50, 0.50, 0.56), vec3f(0.30, 0.36, 0.58), late);
    let floor_light = vec3f(0.30, 0.20, 0.14);
    var ambient = mix(floor_light, air, normal.y * 0.5 + 0.5);
    ambient *= 0.55 + 0.6 * facing;
    var lit = ambient * 0.92 + sun * light * (0.12 + 1.18 * window);

    var color = dyed;
    if surface == WOOD {
        let along = smooth_noise(vec2f(at.x * 0.13, at.z * 2.1 + smooth_noise(at.xz * 0.12) * 5.0));
        let fine = smooth_noise(vec2f(at.x * 0.7, at.z * 15.0));
        let plank = random(vec2f(floor(at.z / 9.0), 3.0));
        color *= 0.55 + 0.55 * along + 0.16 * fine + 0.2 * plank;
        color *= 1.0 - 0.6 * (1.0 - smoothstep(0.0, 0.02, abs(fract(at.z / 9.0) - 0.5) * -1.0 + 0.5));
        let gleam = normalize(params.tune[2].xyz + view);
        lit += sun * pow(saturate(dot(normal, gleam)), 24.0) * 0.25 * light * window;
    } else if surface != HARD {
        // Fibres catch the light, most of all where the wool turns away.
        let q = vec2f(dot(at, vec3f(0.81, 0.33, 0.47)), dot(at, vec3f(-0.39, 0.90, 0.21)));
        let grain = smooth_noise(q * 70.0) * 0.6 + smooth_noise(q.yx * 190.0) * 0.4;
        color *= 0.80 + 0.42 * grain;
        let halo = pow(1.0 - facing, 2.2);
        lit += (sun * (0.10 + 0.25 * light * window) + air * 0.25) * halo * (0.6 + 0.8 * grain);
        color = mix(color, sqrt(max(color, vec3f(0.0))) * 0.75, halo * 0.35);
    } else {
        let half_way = normalize(params.tune[2].xyz + view);
        lit += sun * pow(saturate(dot(normal, half_way)), 40.0) * 0.8 * light;
    }
    color *= lit * params.tune[3].w;
    let haze = mix(vec3f(0.80, 0.62, 0.46), vec3f(0.16, 0.20, 0.38), late);
    let clear = exp(-pow(distance / params.tune[3].z, 2.0));
    return Seen(mix(haze, color, clear), distance);
}

// Loose hairs: what is seen here may belong a little to the side.
fn hairy(p: vec2i) -> vec2i {
    let id = textureLoad(id_map, p, 0).r;
    if id == 0u || (id & 255u) >= HARD { return p; }
    let distance = distance_at(p);
    if (id & 255u) == LABEL { return p; }
    let at = place_of(p, distance);
    let q = vec2f(dot(at, vec3f(0.9, 0.2, 0.4)), dot(at, vec3f(-0.3, 0.93, 0.2)));
    let way = vec2f(smooth_noise(q * vec2f(130.0, 38.0)), smooth_noise(q * vec2f(42.0, 120.0) + 31.0)) - 0.5;
    let size = f32(textureDimensions(id_map).y);
    let hair = 0.032 * size / (2.0 * params.tune[0].w * distance);
    return limit(p + vec2i(way * hair));
}

fn blur_of(distance: f32) -> f32 {
    if distance == 0.0 { return 0.0; }
    let size = f32(textureDimensions(id_map).y) / f32(params.supersample) / 900.0;
    return min(abs(1.0 / distance - 1.0 / params.tune[1].w) * params.tune[3].x * size, 9.0 * size);
}

fn finish(pixel: vec2i) -> vec3f {
    let n = params.supersample;
    let p = pixel * n;
    let own = distance_at(p);
    let label = (textureLoad(id_map, p, 0).r & 255u) == LABEL;
    let blur = select(blur_of(own), 0.0, label);
    var sum = vec3f(0.0);
    var total = 0.0;
    if blur < 1.0 {
        for (var y = 0; y < n; y++) {
            for (var x = 0; x < n; x++) {
                sum += wool(hairy(p + vec2i(x, y))).color;
                total += 1.0;
            }
        }
    } else {
        let turn = random(vec2f(pixel)) * 6.28;
        for (var i = 0; i < 14; i++) {
            let r = sqrt((f32(i) + 0.5) / 14.0) * blur * f32(n);
            let a = f32(i) * 2.399963 + turn * 0.3;
            let seen = wool(limit(p + vec2i(vec2f(cos(a), sin(a)) * r)));
            // What is sharp does not leak into what is not.
            let sharp = seen.distance < own - 1.0 && blur_of(seen.distance) < 1.0;
            let weight = select(1.0, 0.02, sharp || seen.distance == 0.0);
            // Bright points spread, as they do in a lens.
            let bright = 1.0 + 2.0 * max(seen.color.r - 0.8, 0.0);
            sum += seen.color * weight * bright;
            total += weight * bright;
        }
    }
    var color = sum / total;
    if label { return color; }
    let size = vec2f(textureDimensions(id_map)) / f32(n);
    let from_middle = (vec2f(pixel) / size - 0.5) * vec2f(1.1, 1.0);
    color *= 1.0 - dot(from_middle, from_middle) * 0.75;
    // Rolls off into white as film does.
    color = color * (1.0 + color * 0.12) / (1.0 + color * 0.42) * 1.18;
    return color;
}
