struct Globals {
    view_proj: mat4x4f,
    light_view_proj: mat4x4f,
    to_light: vec4f,
}

@group(0) @binding(0) var<uniform> globals: Globals;
@group(1) @binding(0) var shadow_map: texture_depth_2d;
@group(1) @binding(1) var shadow_sampler: sampler_comparison;

struct Input {
    @location(0) position: vec3f,
    @location(1) normal: vec3f,
    @location(2) m0: vec4f,
    @location(3) m1: vec4f,
    @location(4) m2: vec4f,
    @location(5) m3: vec4f,
    @location(6) color: vec3f,
    @location(7) id: u32,
}

struct Varying {
    @builtin(position) clip: vec4f,
    @location(0) world: vec3f,
    @location(1) normal: vec3f,
    @location(2) @interpolate(flat) color: vec3f,
    @location(3) @interpolate(flat) id: u32,
}

struct Targets {
    @location(0) color: vec4f,
    @location(1) normal: vec4f,
    @location(2) id: u32,
}

@vertex
fn vs_shadow(in: Input) -> @builtin(position) vec4f {
    return globals.light_view_proj * mat4x4f(in.m0, in.m1, in.m2, in.m3) * vec4f(in.position, 1.0);
}

@vertex
fn vs_main(in: Input) -> Varying {
    let world = mat4x4f(in.m0, in.m1, in.m2, in.m3) * vec4f(in.position, 1.0);
    // The cofactor matrix keeps normals right under non-uniform scale.
    let cofactor = mat3x3f(
        cross(in.m1.xyz, in.m2.xyz),
        cross(in.m2.xyz, in.m0.xyz),
        cross(in.m0.xyz, in.m1.xyz),
    );
    return Varying(globals.view_proj * world, world.xyz, cofactor * in.normal, in.color, in.id);
}

fn lit(world: vec3f, normal: vec3f) -> f32 {
    let p = globals.light_view_proj * vec4f(world + normal * 0.03, 1.0);
    let uv = p.xy * vec2f(0.5, -0.5) + 0.5;
    return step(0.5, textureSampleCompareLevel(shadow_map, shadow_sampler, uv, p.z));
}

@fragment
fn fs_main(in: Varying) -> Targets {
    let normal = normalize(in.normal);
    let light = dot(normal, globals.to_light.xyz) * lit(in.world, normal);
    // Three flat tones: shadow, half-light and full light.
    let tone = select(select(0.05, 0.36, light > 0.1), 1.0, light > 0.7);
    return Targets(vec4f(in.color * tone, 1.0), vec4f(normal, 0.0), in.id);
}
