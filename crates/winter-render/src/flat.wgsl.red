Notes on the shaders for flat pictures.

## file
at: file
kind: overview subgoals
concepts: flat-picture
hash: b612a666b63b
up: d5ff8844

Six stages in one file, in the order they run: [[#sprites]], [[#seed]] and [[#flood]], [[#distance]], [[#light]] with [[#reaches]], [[#enlarge]], [[#over]]. [[crates/winter-render/src/flat.rs#passes]] calls them.

Each has bindings of its own in group 1, so the same numbers appear several times under other names. That's allowed as long as no one shader uses two of them.

Three kinds of coordinates are about: the *world* (y up), *pixels* of the small picture (y down, from the top left), and *uv* (0 to 1). `world_of` and `pixel_of` go between the first two. They and the `View` are in [[crates/winter-render/src/flat_view.wgsl]], which is put before this file, and before each of a game's shaders, when they are compiled.

## sprites
at: 22-83
sym: @vertex
kind: runtime
hash: 6ef1a7ed84c4

`floor` in `fs_sprite` picks one texel, with no smoothing, so a turned sprite has the ragged edge of pixel art. A pixel with alpha 0 is dropped; any other counts as covered, and as a caster if its own alpha is above a half ([[#seed]]).

A picture's normals are measured along its own right and up, so they turn with the sprite, and `flip` mirrors them as well.

`shade` multiplies the texel first, and `edges` is given the shaded colour, so a rim keeps it. `tint` is added after `edges`, so a white flash is white in the dark of the rim too, though [[#light]] still darkens it. Something that must be bright in the dark goes in `over`, gets a lamp, or is `unlit`, which sets the blue of its normal so that [[#light]] passes it by.

## edges
at: 102-130
sym: // A rim of light on the side
kind: runtime
hash: 5d13b2d3c23a
up: 64946847

Two effects in one: a soft gradient over the *whole sprite's rectangle*, by whether that part of it faces the lamp, and a thin line where the picture itself ends towards the strongest lamp. The first knows nothing of the picture's outline, so it suits things that nearly fill their rectangle.

It takes no notice of shadows: a rim shows even if a wall is between.

It's switched on by `Sprite::edges` ([[crates/winter-render/src/flat.rs#sprite]]).

## seed
at: 132-159
sym: // ---- How far it is
kind: runtime
hash: a1b7069be294

The first step of a **jump flood**, a way to find the nearest edge for all pixels at once. Each pixel on the *rim* of a caster writes down its own place, and all others write "nothing yet", a place so far away that anything is nearer.

Only the rim, because then the distance is right inside a caster too.

[[#flood]] spreads these places over the whole picture.

## flood
at: 161-177
sym: @fragment
kind: runtime
hash: 3b925b324d16
up: 2b1e88ec

Each pixel asks nine others, itself and eight at some distance: "which edge is the nearest you know of?", and keeps the best answer. The distance starts at about half the picture and halves each time, down to 1. So 512 pixels take 9 passes, where asking everybody would take 262,144 reads for each pixel.

It is now and then wrong by a pixel, which nobody sees in a shadow.

The distances are written into a buffer once, in [[crates/winter-render/src/flat.rs#new]].

## distance
at: 179-187
sym: @group(1) @binding(2) var casters
kind: runtime
hash: 4110c8364a9a

Turns "where is the nearest edge" into "how far is it", in world units, negative inside. That's a *signed distance field*. What makes it worth having: from any point you can go that far in **any** direction without hitting something.

[[#reaches]] is what uses it.

## reaches
at: 196-265
sym: // Casters are made smaller
kind: runtime subgoals rationale
concepts: flat-picture
hash: f201c4d3d70a

How much of a lamp can be seen from a place, by walking towards it:
1. **Start a little off**, differently for each pixel, by no more than a quarter of one. Neighbours that walked in step would show as bands.
2. **Get out of whatever it stands in**, at most 8 steps, so that a caster isn't dark from its own shadow.
3. **Stride** as far as the field says is free. If it says 0, the way is blocked.
4. **Keep the narrowest pass.** A ray that just missed an edge is partly in shadow, the more so the larger the lamp is. That gives the soft edge, with one ray instead of many.
5. **Weaken** shadows whose caster is close to the lamp, or a torch by a wall would black out half a room.

**`SHRINK` makes casters 1.5 pixels thinner on every side, so anything up to 3 pixels thick casts next to no shadow.** Tried with walls 1 to 8 pixels wide: from 4 on there was one. Thinner ones gave none from a small lamp, and a faint one from a large lamp (`radius` of 4 pixels: 103 became 99).

This is the expensive part: pixels × lamps with shadows × strides, at most 256.

## light
at: 267-333
sym: fn to_lab(c: vec3f)
kind: runtime subgoals pitfall
concepts: flat-picture
hash: ab2cc9ef6600
up: 64946847

1. **Add up** all lamps in range, with their shadows. Normals add *facets*, rounded to whole steps, so bumps catch the light in flat patches and not in smooth shades.
2. **Change the colour in Oklab**, a colour space where lightness is apart from hue. Light changes the lightness, and then tints the result.
3. **Glare**: whatever is lighter than about a half takes on some of the lamps' colour.
4. **Contrast**: an S-curve that does nothing at 0 and divides by zero at 1.

A pixel whose normal has blue above a half skips 1 to 3 and only gets the contrast: that is an `unlit` sprite, which writes 1 there where every other sprite and lit effect writes 0 ([[crates/winter-render/src/flat.rs#sprite]]). The normals target blends like the colours, so the mark survives exactly as long as nothing opaque is painted over it.

**Pitfall: colours don't come out as painted.** In step 2 each colour's strength is pulled 40% of the way to a fixed, rather low one: strong colours get paler, and faint ones a little stronger. That ties art from many sources together, but it also happens in plain white light with no lamps. Tried with contrast and glare at 0: pure red (255, 0, 0) is shown as (222, 85, 69), a warm grey (140, 130, 120) as (145, 129, 112), and true greys don't change. If a colour must be exact, draw it as an `Over`, or as an `unlit` sprite.

The many digits are Oklab's published matrices.

## enlarge
at: 340-377
sym: // ---- Enlargement
kind: runtime rationale
hash: e76009746529
up: 0fba043f

Enlarging by a number that isn't whole makes some pixels wider than others if you take the nearest, and blurs all if you smooth. This does neither: inside a pixel the colour is flat, and only at its border is there a blend, one *screen* pixel wide (`fwidth`).

The vignette is laid on here. Its grain is as large as a pixel of the picture, and it stays with the screen when the view moves.

The odd part of a pixel that it shifts by comes from [[crates/winter-render/src/flat.rs#whole-pixels]].

## over
at: 379-455
sym: // ---- What lies over everything
kind: runtime
hash: b397b6846ad6

For what is in `Flat::over`. It's drawn straight onto the screen, after light and vignette, so its colours are exact. `square` is the trick of [[#enlarge]] once more. With `smooth`, four readings are averaged, which is enough down to about half size; below that, thin lines begin to break up (inferred from the four readings).

`sheet` keeps every reading inside the picture's own part, so neighbours on the sheet never bleed in.

## glow
at: 93-102
sym: fn fs_glow(
kind: runtime
hash: 3d139da92d7e
up: 64946847

The same sprite as [[#sprites]], but drawn into the lit picture after [[#light]], and added, not blended over: what is behind shows through and gets brighter. So it needs no normal, casts nothing, and is never darkened. Used for a sprite with `glow` ([[crates/winter-render/src/flat.rs#sprite]]).
