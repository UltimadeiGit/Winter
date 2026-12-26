## file
at: file
kind: overview invariant
concepts: flat-picture
hash: 7a97ee878fa5
up: 13379af2

What every flat shader shares: the `View` with its lamps, its one binding, and `world_of` and `pixel_of`. It was part of [[crates/winter-render/src/flat.wgsl]] until games could write shaders of their own ([[crates/winter-render/src/flat.rs#effects]]); now the renderer puts it before both, so they can't disagree about the view.

## view
at: 4-37
sym: struct Lamp {
kind: invariant
hash: d437ff83f6b3
up: ed7ffd61

`RawView` and `RawLamp` in [[crates/winter-render/src/flat.rs#raw]], number for number. `lamps` is a count kept as `f32` only so that the numbers line up. `shown` is the part of `size` that reaches the screen, without the margin.
