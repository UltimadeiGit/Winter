// Each pixel of the finished picture. This is what the engine does by itself: the
// mean of a few samples in ink. See crates/winter-render/src/ink.wgsl.
fn finish(pixel: vec2i) -> vec3f {
    let n = params.supersample;
    var sum = vec3f(0.0);
    for (var y = 0; y < n; y++) {
        for (var x = 0; x < n; x++) {
            sum += shade(pixel * n + vec2i(x, y));
        }
    }
    return sum / f32(n * n);
}
