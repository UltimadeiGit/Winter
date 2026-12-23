// Flat pictures, drawn small and then made larger: sprites, how far each pixel is
// from something that casts shadows, light, and the enlargement.

struct Lamp {
    color: vec3f,
    range: f32,
    at: vec2f,
    strength: f32,
    // How large the light itself is, which softens shadows. Below 0, it casts none.
    radius: f32,
}

struct View {
    // The world at the bottom left corner.
    low: vec2f,
    // World units to a pixel.
    pixel: f32,
    lamps: f32,
    // In pixels: the picture, and how much of it is shown.
    size: vec2f,
    shown: vec2f,
    ambient: vec3f,
    zoom: f32,
    // Where the middle of what is shown is, in pixels from the top left.
    middle: vec2f,
    contrast: f32,
    glare: f32,
    background: vec4f,
    vignette: vec4f,
    rim: vec4f,
    half: vec2f,
    nothing: vec2f,
    lamp: array<Lamp, 32>,
}

@group(0) @binding(0) var<uniform> view: View;

fn world_of(pixel: vec2f) -> vec2f {
    return view.low + vec2f(pixel.x, view.size.y - pixel.y) * view.pixel;
}

fn pixel_of(world: vec2f) -> vec2f {
    let p = (world - view.low) / view.pixel;
    return vec2f(p.x, view.size.y - p.y);
}

// ---- Sprites

@group(1) @binding(0) var colors: texture_2d<f32>;
@group(1) @binding(1) var normals: texture_2d<f32>;

struct Corner {
    @builtin(position) clip: vec4f,
    @location(0) uv: vec2f,
    @location(1) @interpolate(flat) part: vec4f,
    @location(2) @interpolate(flat) tint: vec4f,
    // Which way the picture's own right and up are.
    @location(3) @interpolate(flat) right: vec2f,
    @location(4) @interpolate(flat) up: vec2f,
    @location(5) @interpolate(flat) kind: u32,
}

@vertex
fn vs_sprite(
    @builtin(vertex_index) v: u32,
    // Bottom left and right, then top left and right.
    @location(0) bottom: vec4f,
    @location(1) top: vec4f,
    @location(2) part: vec4f,
    @location(3) tint: vec4f,
    @location(4) kind: u32,
) -> Corner {
    var corners = array(bottom.xy, bottom.zw, top.xy, top.zw);
    let p = pixel_of(corners[v]) / view.size;
    var out: Corner;
    out.clip = vec4f(p.x * 2.0 - 1.0, 1.0 - p.y * 2.0, 0.0, 1.0);
    out.uv = vec2f(f32(v & 1u), 1.0 - f32(v >> 1u));
    out.part = part;
    out.tint = tint;
    out.right = normalize(bottom.zw - bottom.xy + vec2f(1e-9, 0.0));
    out.up = normalize(top.xy - bottom.xy + vec2f(0.0, 1e-9));
    out.kind = kind;
    return out;
}

struct Painted {
    @location(0) color: vec4f,
    @location(1) normal: vec4f,
    @location(2) caster: vec4f,
}

const EDGES = 1u;
const BUMPS = 2u;
const CASTS = 4u;

fn texel(part: vec4f, at: vec2f) -> vec4f {
    if any(at < vec2f(0.0)) || any(at >= part.zw) {
        return vec4f(0.0);
    }
    return textureLoad(colors, vec2i(part.xy + at), 0);
}

@fragment
fn fs_sprite(in: Corner) -> Painted {
    let at = min(floor(in.uv * in.part.zw), in.part.zw - 1.0);
    let own = texel(in.part, at);
    if own.a == 0.0 {
        discard;
    }
    var rgb = own.rgb;
    var normal = vec2f(0.0);
    if (in.kind & BUMPS) != 0u {
        let n = textureLoad(normals, vec2i(in.part.xy + at), 0).xy * 2.0 - 1.0;
        normal = n.x * in.right + n.y * in.up;
    }
    if (in.kind & EDGES) != 0u {
        rgb = edges(in, at, own);
    }
    var out: Painted;
    out.color = vec4f(rgb + in.tint.rgb, own.a * in.tint.a);
    out.normal = vec4f(saturate(normal * 0.5 + 0.5), 0.0, own.a * in.tint.a);
    out.caster = vec4f(select(0.0, own.a, (in.kind & CASTS) != 0u));
    return out;
}

// A rim of light on the side of a sprite that faces a lamp.
fn edges(in: Corner, at: vec2f, own: vec4f) -> vec3f {
    let world = world_of(in.clip.xy);
    let outward = normalize(2.0 * at / in.part.zw - 1.0 + vec2f(1e-5));
    var most = 0.0;
    var color = vec3f(0.0);
    var away = vec2f(0.0);
    var light = vec3f(0.0);
    for (var i = 0; i < i32(view.lamps); i++) {
        let lamp = view.lamp[i];
        let d = world - lamp.at;
        let far = length(d) / lamp.range;
        if far > 1.0 {
            continue;
        }
        let strength = (1.0 - far) * (1.0 - far) * lamp.strength;
        let on_picture = normalize(vec2f(dot(d, in.right), -dot(d, in.up)) + vec2f(1e-9));
        let facing = dot(outward, on_picture);
        let rim = 0.5 * (1.0 - facing) * pow(1.0 - saturate(facing), 5.0);
        if strength > most {
            most = strength;
            color = lamp.color;
            away = on_picture;
        }
        light = max(light, saturate(rim) * strength * lamp.color);
    }
    let edge = abs(own.a - texel(in.part, at - round(away)).a);
    return own.rgb * (0.75 + saturate(0.5 * light)) + 0.05 * most * edge * color;
}

// ---- How far it is to the nearest edge of something that casts shadows

struct Step { jump: vec4i }
@group(1) @binding(0) var source: texture_2d<f32>;
@group(1) @binding(1) var<uniform> step: Step;

const NOTHING = vec2f(-16384.0);

@vertex
fn vs_screen(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0);
}

fn clamped(p: vec2i) -> vec2i {
    return clamp(p, vec2i(0), vec2i(view.size) - 1);
}

fn casts(p: vec2i) -> bool {
    return textureLoad(source, clamped(p), 0).r > 0.5;
}

@fragment
fn fs_seed(@builtin(position) at: vec4f) -> @location(0) vec4f {
    let p = vec2i(at.xy);
    let inside = casts(p + vec2i(1, 0)) && casts(p - vec2i(1, 0))
        && casts(p + vec2i(0, 1)) && casts(p - vec2i(0, 1));
    return vec4f(select(NOTHING, at.xy, casts(p) && !inside), 0.0, 0.0);
}

@fragment
fn fs_flood(@builtin(position) at: vec4f) -> @location(0) vec4f {
    let p = vec2i(at.xy);
    var best = NOTHING;
    var nearest = 1e20;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let seed = textureLoad(source, clamped(p + vec2i(x, y) * step.jump.x), 0).xy;
            let d = at.xy - seed;
            if dot(d, d) < nearest {
                nearest = dot(d, d);
                best = seed;
            }
        }
    }
    return vec4f(best, 0.0, 0.0);
}

@group(1) @binding(2) var casters: texture_2d<f32>;

// In world units, and below 0 inside.
@fragment
fn fs_distance(@builtin(position) at: vec4f) -> @location(0) vec4f {
    let p = vec2i(at.xy);
    let d = distance(at.xy, textureLoad(source, p, 0).xy) * view.pixel;
    return vec4f(select(d, -d, textureLoad(casters, p, 0).r > 0.5));
}

// ---- Light

@group(1) @binding(0) var painted: texture_2d<f32>;
@group(1) @binding(1) var bumps: texture_2d<f32>;
@group(1) @binding(2) var field: texture_2d<f32>;
@group(1) @binding(3) var smooth_sampler: sampler;

// Casters are made smaller by this many pixels, so that thin ones cast nothing.
const SHRINK = 1.5;

fn clearance(world: vec2f) -> f32 {
    let uv = pixel_of(world) / view.size;
    return textureSampleLevel(field, smooth_sampler, uv, 0.0).r + view.pixel * SHRINK;
}

// How much of a lamp's light gets to a place.
fn reaches(place: vec2f, lamp: vec2f, radius: f32) -> f32 {
    if radius < 0.0 {
        return 1.0;
    }
    // Neighbours that walked in step would leave bands, so each starts a little off.
    let room = min(abs(clearance(place)), view.pixel * 0.25);
    let grid = floor(place / view.pixel);
    let angle = fract(52.9829189 * fract(dot(grid, vec2f(0.06711056, 0.00583715)))) * 6.2831853;
    let start = place + vec2f(cos(angle), sin(angle)) * room;

    let to_lamp = lamp - start;
    let far = length(to_lamp);
    let least = view.pixel;
    if far < least {
        return 1.0;
    }
    let toward = to_lamp / far;
    var t = 0.0;
    // What casts a shadow does not lie in its own.
    for (var i = 0; i < 8; i++) {
        let d = clearance(start + toward * t);
        if d > least * 0.5 {
            break;
        }
        t += least - d;
    }

    let end = far - radius;
    var seen = 1.0;
    var blocker = 0.0;
    var weight = 0.0;
    var last = 1e20;
    var stride = 0.0;
    for (var i = 0; i < 256 && t < end; i++) {
        let d = clearance(start + toward * t);
        if d <= 0.0 {
            seen = 0.0;
            blocker += t;
            weight += 1.0;
            break;
        }
        // The closest the ray came, somewhere along the stride just taken.
        let back = clamp(d * d / (2.0 * last), 0.0, stride);
        let closest = sqrt(max(d * d - back * back, 0.0));
        let there = t - back;
        let blur = radius * there / (far - there);
        let clear = saturate(closest / max(blur, least * 0.5));
        seen = min(seen, clear);
        blocker += (1.0 - clear) * there;
        weight += 1.0 - clear;
        if seen < 0.01 {
            break;
        }
        last = d;
        stride = max(d, least);
        t += stride;
    }
    // Something right by a lamp hardly shadows at all.
    let from_lamp = saturate((far - blocker / max(weight, 1e-6)) / far);
    return 1.0 - (1.0 - seen) * from_lamp * from_lamp;
}

fn to_lab(c: vec3f) -> vec3f {
    let l = dot(c, vec3f(0.4122214708, 0.5363325363, 0.0514459929));
    let m = dot(c, vec3f(0.2119034982, 0.6806995451, 0.1073969566));
    let s = dot(c, vec3f(0.0883024619, 0.2817188376, 0.6299787005));
    let q = pow(max(vec3f(l, m, s), vec3f(0.0)), vec3f(1.0 / 3.0));
    return vec3f(
        dot(q, vec3f(0.2104542553, 0.7936177850, -0.0040720468)),
        dot(q, vec3f(1.9779984951, -2.4285922050, 0.4505937099)),
        dot(q, vec3f(0.0259040371, 0.7827717662, -0.8086757660)),
    );
}

fn of_lab(c: vec3f) -> vec3f {
    let l = c.x + 0.3963377774 * c.y + 0.2158037573 * c.z;
    let m = c.x - 0.1055613458 * c.y - 0.0638541728 * c.z;
    let s = c.x - 0.0894841775 * c.y - 1.2914855480 * c.z;
    let q = vec3f(l * l * l, m * m * m, s * s * s);
    return vec3f(
        dot(q, vec3f(4.0767416621, -3.3077115913, 0.2309699292)),
        dot(q, vec3f(-1.2684380046, 2.6097574011, -0.3413193965)),
        dot(q, vec3f(-0.0041960863, -0.7034186147, 1.7076147010)),
    );
}

@fragment
fn fs_light(@builtin(position) at: vec4f) -> @location(0) vec4f {
    let p = vec2i(at.xy);
    let place = world_of(at.xy);
    let own = saturate(textureLoad(painted, p, 0).rgb);
    let normal = textureLoad(bumps, p, 0).xy * 2.0 - 1.0;

    var lit = vec3f(0.0);
    var facets = vec3f(0.0);
    for (var i = 0; i < i32(view.lamps); i++) {
        let lamp = view.lamp[i];
        let d = place - lamp.at;
        let far = length(d) / lamp.range;
        if far > 1.0 {
            continue;
        }
        let strength = (1.0 - far) * (1.0 - far) * lamp.strength
            * reaches(place, lamp.at, lamp.radius);
        lit += lamp.color * strength;
        let facing = saturate(dot(normal, -d / max(length(d), 1e-4)));
        let facet = facing * facing * facing;
        facets += (round(facet) * strength + round(facet * strength)) * lamp.color;
    }
    let light = to_lab(lit + view.ambient + facets);

    // Light changes how bright a colour is, and lends it some of its own.
    var lab = to_lab(own);
    let chroma = max(length(lab.yz), 1e-4);
    lab = vec3f(lab.x * clamp(light.x, 0.0, 2.0), lab.yz * mix(1.0, 0.05 / chroma, 0.4));
    let colored = of_lab(lab) * of_lab(vec3f(1.0, light.yz));

    // What is brightest takes on the colour of the lamps.
    var bright = to_lab(colored);
    var hue = to_lab(lit);
    let strong = length(hue.yz);
    hue = vec3f(hue.x, hue.yz / select(1.0, strong, strong > 0.001));
    bright += smoothstep(0.495, 0.5, saturate(bright.x)) * hue * view.glare;

    let x = saturate(of_lab(bright));
    let power = vec3f(1.0 / (1.0 - view.contrast));
    let high = pow(x * 0.5, power);
    return vec4f(high / (high + pow((1.0 - x) * 0.5, power)), 1.0);
}

// ---- Enlargement

@group(1) @binding(0) var small: texture_2d<f32>;
@group(1) @binding(1) var small_sampler: sampler;

struct Shown {
    @builtin(position) clip: vec4f,
    @location(0) at: vec2f,
}

@vertex
fn vs_enlarge(@builtin(vertex_index) i: u32) -> Shown {
    let c = vec2f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0);
    return Shown(vec4f(c, 0.0, 1.0), view.middle + c * vec2f(0.5, -0.5) * view.shown / view.zoom);
}

// Pixels stay square and sharp, with a soft edge one pixel of the screen wide.
@fragment
fn fs_enlarge(in: Shown) -> @location(0) vec4f {
    let width = fwidth(in.at);
    let nearest = floor(in.at - 0.5) + 0.5;
    let across = saturate((in.at - nearest - 0.5) / width + 0.5);
    let own = textureSampleLevel(small, small_sampler, (nearest + across) / view.size, 0.0).rgb;
    if view.vignette.a == 0.0 {
        return vec4f(own, 1.0);
    }
    // Grainy, one pixel of the picture at a time.
    let on_screen = (in.at - view.middle) * view.zoom;
    let grain = hash(floor(on_screen) / view.shown + fract(view.rim.z)) * 0.1 - 0.05;
    let far = length(on_screen / view.shown.y + grain * vec2f(view.shown.x / view.shown.y, 1.0));
    let much = smoothstep(view.rim.x, view.rim.y, far) * view.vignette.a;
    return vec4f(mix(own, view.vignette.rgb, much), 1.0);
}

fn hash(p: vec2f) -> vec2f {
    let q = vec2f(dot(p, vec2f(127.1, 311.7)), dot(p, vec2f(269.5, 183.3)));
    return fract(sin(q) * 43758.5453);
}

// ---- What lies over everything

struct Above {
    @builtin(position) clip: vec4f,
    @location(0) uv: vec2f,
    // Where it is, from 0 to 1 on its mask.
    @location(1) on_mask: vec2f,
    @location(2) @interpolate(flat) part: vec4f,
    @location(3) @interpolate(flat) color: vec4f,
    @location(4) @interpolate(flat) mask: vec4f,
    // Whether it is smooth, and whether there is a mask.
    @location(5) @interpolate(flat) kind: vec2f,
}

@vertex
fn vs_over(
    @builtin(vertex_index) v: u32,
    @location(0) bottom: vec4f,
    @location(1) top: vec4f,
    @location(2) part: vec4f,
    @location(3) color: vec4f,
    @location(4) anchor: vec4f,
    @location(5) mask: vec4f,
    @location(6) place: vec4f,
) -> Above {
    var corners = array(bottom.xy, bottom.zw, top.xy, top.zw);
    let p = corners[v];
    var out: Above;
    out.clip = vec4f(anchor.xy + p / view.half, 0.0, 1.0);
    out.uv = vec2f(f32(v & 1u), 1.0 - f32(v >> 1u));
    let low = place.xy;
    let size = max(place.zw - low, vec2f(1e-6));
    out.on_mask = vec2f((p.x - low.x) / size.x, 1.0 - (p.y - low.y) / size.y);
    out.part = part;
    out.color = color;
    out.mask = mask;
    out.kind = anchor.zw;
    return out;
}

fn sheet(part: vec4f, at: vec2f) -> vec4f {
    let inside = clamp(at, vec2f(0.5), max(part.zw - 0.5, vec2f(0.5)));
    let size = vec2f(textureDimensions(small));
    return textureSampleLevel(small, small_sampler, (part.xy + inside) / size, 0.0);
}

fn square(part: vec4f, at: vec2f, width: vec2f) -> vec4f {
    let nearest = floor(at - 0.5) + 0.5;
    return sheet(part, nearest + saturate((at - nearest - 0.5) / width + 0.5));
}

@fragment
fn fs_over(in: Above) -> @location(0) vec4f {
    let at = in.uv * in.part.zw;
    let width = max(fwidth(at), vec2f(1e-4));
    let on_mask = in.on_mask * in.mask.zw;
    let mask_width = max(fwidth(on_mask), vec2f(1e-4));
    var own: vec4f;
    if in.kind.x > 0.5 {
        // Four times, as it may be shown much smaller than it is.
        own = vec4f(0.0);
        for (var i = 0u; i < 4u; i++) {
            let off = vec2f(f32(i & 1u), f32(i >> 1u)) * 0.5 - 0.25;
            own += sheet(in.part, at + off * width) * 0.25;
        }
    } else {
        own = square(in.part, at, width);
    }
    own *= in.color;
    if in.kind.y > 0.5 {
        if any(in.on_mask < vec2f(0.0)) || any(in.on_mask > vec2f(1.0)) {
            discard;
        }
        own.a *= square(in.mask, on_mask, mask_width).a;
    }
    return own;
}
