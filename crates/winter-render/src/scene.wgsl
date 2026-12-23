struct Globals {
    view_proj: mat4x4f,
    light_view_proj: mat4x4f,
    // And whether the view is a mirror image: 1, or -1 if so.
    to_light: vec4f,
    // Only what is on the front of this plane is drawn.
    clip: vec4f,
    size: vec2f,
    time: f32,
    // Whether windows can be looked through. They cannot from inside another.
    windows_open: f32,
    // How much each window shows, and how it ripples.
    windows: array<vec4f, 3>,
    lamp_color: vec4f,
    // Position and reach.
    lamps: array<vec4f, 8>,
}

@group(0) @binding(0) var<uniform> globals: Globals;
@group(1) @binding(0) var shadow_map: texture_depth_2d;
@group(1) @binding(1) var shadow_sampler: sampler_comparison;
@group(2) @binding(0) var view_0: texture_2d<f32>;
@group(2) @binding(1) var view_1: texture_2d<f32>;
@group(2) @binding(2) var view_2: texture_2d<f32>;
@group(2) @binding(3) var view_sampler: sampler;

struct Input {
    @location(0) position: vec3f,
    @location(1) normal: vec3f,
    @location(2) m0: vec4f,
    @location(3) m1: vec4f,
    @location(4) m2: vec4f,
    @location(5) m3: vec4f,
    @location(6) color: vec3f,
    @location(7) id: u32,
    @location(8) tint: vec4f,
    @location(9) glow: f32,
    @location(10) window: u32,
    // Where the vertex goes and when it left, its velocity then and how long it
    // takes, its velocity on arrival, and its normal then.
    @location(11) to: vec4f,
    @location(12) leaves: vec4f,
    @location(13) arrives: vec4f,
    @location(14) end_normal: vec4f,
}

// The same as Motion::at in mesh.rs.
fn place(in: Input) -> vec3f {
    let duration = in.leaves.w;
    if duration <= 0.0 { return in.position; }
    let part = (globals.time - in.to.w) / duration;
    let s = clamp(part, -0.5, 1.5);
    let s2 = s * s;
    let s3 = s2 * s;
    return in.position * (2.0 * s3 - 3.0 * s2 + 1.0) + in.to.xyz * (3.0 * s2 - 2.0 * s3)
        + (in.leaves.xyz * (s3 - 2.0 * s2 + s) + in.arrives.xyz * (s3 - s2)) * duration
        + in.arrives.xyz * max(part - s, 0.0) * duration;
}

fn facing(in: Input) -> vec3f {
    let duration = in.leaves.w;
    if duration <= 0.0 { return in.normal; }
    return mix(in.normal, in.end_normal.xyz, clamp((globals.time - in.to.w) / duration, 0.0, 1.0));
}

struct Varying {
    @builtin(position) clip: vec4f,
    @location(0) world: vec3f,
    @location(1) normal: vec3f,
    @location(2) color: vec4f,
    @location(3) @interpolate(flat) id: u32,
    @location(4) @interpolate(flat) window: u32,
    @location(5) mark: vec2f,
}

struct Targets {
    @location(0) color: vec4f,
    @location(1) normal: vec4f,
    @location(2) id: u32,
}

@vertex
fn vs_shadow(in: Input) -> @builtin(position) vec4f {
    return globals.light_view_proj * mat4x4f(in.m0, in.m1, in.m2, in.m3) * vec4f(place(in), 1.0);
}

fn seen(in: Input) -> Varying {
    let world = mat4x4f(in.m0, in.m1, in.m2, in.m3) * vec4f(place(in), 1.0);
    // The cofactor matrix keeps normals right under non-uniform scale.
    let cofactor = mat3x3f(
        cross(in.m1.xyz, in.m2.xyz),
        cross(in.m2.xyz, in.m0.xyz),
        cross(in.m0.xyz, in.m1.xyz),
    );
    return Varying(globals.view_proj * world, world.xyz, cofactor * facing(in),
        vec4f(in.color * in.tint.rgb, max(in.glow, in.tint.a)), in.id, in.window, vec2f(in.arrives.w, in.end_normal.w));
}

fn lit(world: vec3f, normal: vec3f) -> f32 {
    let p = globals.light_view_proj * vec4f(world + normal * 0.03, 1.0);
    let uv = p.xy * vec2f(0.5, -0.5) + 0.5;
    // Nothing casts shadows outside what the map covers.
    if any(uv < vec2f(0.0)) || any(uv > vec2f(1.0)) || p.z > 1.0 { return 1.0; }
    return step(0.5, textureSampleCompareLevel(shadow_map, shadow_sampler, uv, p.z));
}

fn lamplight(world: vec3f, normal: vec3f) -> f32 {
    var light = 0.0;
    for (var i = 0; i < 8; i++) {
        let lamp = globals.lamps[i];
        let to = lamp.xyz - world;
        let distance = length(to);
        if distance < lamp.w {
            // Wraps around a little, so that ground at a low angle is lit too.
            let facing = dot(normal, to / max(distance, 0.001)) * 0.6 + 0.4;
            light = max(light, facing * (1.0 - distance / lamp.w));
        }
    }
    return light;
}

// What a window shows here. The place on the screen says it all, as the other
// view was drawn from the matching point.
fn seen_through(window: u32, pixel: vec2f, world: vec3f, distance: f32) -> vec3f {
    // Smaller far away, like the ripples themselves.
    let ripple = globals.windows[window].y * min(8.0 / distance, 1.0);
    let t = globals.time;
    let wave = vec2f(
        sin(world.x * 1.7 + world.z * 0.6 + t * 1.3) + sin(world.z * 3.1 - t * 1.9) * 0.5,
        sin(world.z * 1.3 - world.x * 0.9 + t * 1.1) + sin(world.x * 2.7 + t * 1.6) * 0.5,
    );
    let uv = pixel / globals.size + wave * ripple;
    switch window {
        case 0u: { return textureSampleLevel(view_0, view_sampler, uv, 0.0).rgb; }
        case 1u: { return textureSampleLevel(view_1, view_sampler, uv, 0.0).rgb; }
        default: { return textureSampleLevel(view_2, view_sampler, uv, 0.0).rgb; }
    }
}

// A point of a surface, before it is lit.
struct Surface {
    world: vec3f,
    normal: vec3f,
    // Of the instance and the vertex together. The last is how much shows unlit.
    color: vec4f,
    // Where on the surface it is, if its mesh says so. See Motion.
    mark: vec2f,
    // object << 8 | surface.
    id: u32,
    pixel: vec2f,
}

// SURFACE
// What a surface looks like in its light, and how much light that is. A game can
// bring its own.
fn surface(s: Surface) -> vec4f {
    let light = dot(s.normal, globals.to_light.xyz) * lit(s.world, s.normal);
    // Three flat tones: shadow, half-light and full light.
    let tone = select(select(0.05, 0.36, light > 0.1), 1.0, light > 0.7);
    let lamp = lamplight(s.world, s.normal);
    let lamp_tone = select(select(0.0, 0.3, lamp > 0.12), 0.85, lamp > 0.42);
    let lighting = max(vec3f(max(tone, s.color.a)), globals.lamp_color.rgb * lamp_tone);
    // The light before it was made into flat tones is for finishes that want it.
    return vec4f(s.color.rgb * lighting, max(max(light, lamp), s.color.a));
}
// END OF SURFACE

@vertex
fn vs_main(in: Input) -> Varying { return seen(in); }

// For washes, whose vertices say how much of what is behind them they cover. In
// place of a glow they have a strength.
@vertex
fn vs_wash(in: Input) -> Varying {
    var out = seen(in);
    out.color = vec4f(in.color * in.tint.rgb, in.tint.a * in.glow);
    return out;
}

@fragment
fn fs_wash(in: Varying) -> @location(0) vec4f {
    if dot(globals.clip, vec4f(in.world, 1.0)) < 0.0 { discard; }
    return in.color;
}

@fragment
fn fs_main(in: Varying, @builtin(front_facing) front: bool) -> Targets {
    // Of the flat triangle, for vertices without one of their own.
    let flat = cross(dpdy(in.world), dpdx(in.world)) * globals.to_light.w;
    if dot(globals.clip, vec4f(in.world, 1.0)) < 0.0 { discard; }
    let normal = normalize(select(select(-in.normal, in.normal, front), flat, dot(in.normal, in.normal) < 1e-8));
    let look = surface(Surface(in.world, normal, in.color, in.mark, in.id, in.clip.xy));
    var color = look.rgb;
    if in.window > 0u && globals.windows_open > 0.0 {
        let window = in.window - 1u;
        let view = seen_through(window, in.clip.xy, in.world, 1.0 / in.clip.w);
        color = mix(color, view, globals.windows[window].x);
    }
    return Targets(vec4f(color, saturate(look.a)), vec4f(normal, 0.0), in.id);
}
