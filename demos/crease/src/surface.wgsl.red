Notes on crease's surface shader: paper, its prints, and the light of the lamp.

## file
at: file
kind: overview subgoals
concepts: finish-shader surface-numbers
hash: e437ad6cd932
up: f13e6c55

What every point of every surface looks like. This text takes the place of the engine's own `surface` function ([[winter:concept:finish-shader]]), so it can use what stands there: `globals`, `shadow_map`, `Surface`. In reading order:
1. [[#kinds|What kinds there are]].
2. **Noise**: chance that stays in its place, and [[#fibres]].
3. **Patterns**, one for the water and one for each page ([[#patterns]]).
4. **Light**: [[#soft-light]].
5. **The desk** ([[#desk]]).
6. **All together** ([[#surface]]).

There isn't a single picture file: all is worked out from where on the paper a point is, `s.mark`, which is made in [[src/sheet.rs#mesh]].

It is built into the program, so a change needs compiling. A mistake in it is only found when the game first draws.

## kinds
at: 1-7
sym: // Paper in the light of a desk lamp
kind: invariant
concepts: surface-numbers
hash: 325dc1af5d08
up: a0107857

The same six numbers as in [[src/game.rs#surface-numbers]]. The low byte of `s.id` is the kind, the rest is the object's number.

## fibres
at: 23-43
sym: // Long fibres pressed
kind: runtime
hash: e213b9780eca

One bent fibre for each cell of a grid, at a random place and angle. Fibres reach into the cells next to theirs, so for each point nine cells are looked at. That is the usual way to scatter things in a shader without seams.

## patterns
at: 49-124
sym: // Overlapping fans of rings
kind: usage runtime
hash: 8eda29989f35

Five patterns from Japanese paper: waves for water, then hemp leaves (page 1), circles (page 2), blossoms (page 3) and arrow feathers (page 4). Each takes a point of the paper and gives how much ink there is, 0 to 1.

`blur` is about how much of the paper one pixel covers. Edges are softened by that much, so they are sharp near by and don't flicker far away.

## soft-light
at: 131-159
sym: // How much of the lamp
kind: runtime subgoals
hash: 1479e72fa929

Soft shadows from one shadow map:
1. Look at 9 points around: is anything nearer to the lamp, and by how much?
2. The further away it is, the wider the shadow's edge.
3. Look at 16 points spread that wide, and take the share that is lit.

So a tree's shadow is sharp at its foot and soft at its top, and a raised flap shows how high it is.

The points are turned by a different angle at every pixel. That swaps bands for grain, which goes unnoticed on paper.

## desk
at: 161-181
sym: fn desk(p
kind: runtime
hash: 21ba53ca08af

A cutting mat, 31 by 21 squares, on planks. It goes by place in the world and not on a mesh, as the desk is one square stretched 400 times.

The mat's lines are one apart, like the squares of the page. As the page slides about, the two don't stay in line.

## surface
at: 183-252
sym: fn surface(s: Surface)
kind: runtime subgoals
concepts: surface-numbers finish-shader
hash: 875894245958
up: 3e9060e0

1. **Colour by kind.** For paper, the vertex colour is data: red is water, green is wear ([[src/sheet.rs#paper]]). For anything else it's a colour.
2. **Words** stop here: they are as bright as they are.
3. **The lamp**, with [[#soft-light]] on the side towards it.
4. **Through the paper**: a side turned away from the lamp still gets an orange light, if the *other* side is lit. That is what makes a flap glow as it goes over.
5. **A pool of light** round what the lamp is aimed at. The aim comes in as the position of `lamps[1]`, which isn't a lamp at all ([[src/game.rs#view]]).
6. Signs are never dark.

The last number given back is how light it is here, for [[src/finish.wgsl#finish]].

## page-switch
at: 192-204
sym: let page = u32
kind: invariant pitfall
hash: 3608570647ae
up: 64b3935a

Which pattern? By which quarter of the big sheet the point is in: 0 near left, 1 near right, 2 far left, 3 far right. So **page 3 is `case 3u`** and page 4 is the `default`, 2, as pages go round in a circle ([[src/game.rs#corners]]).

8.0 is the size of a page. It is `SIZE` in [[src/pages.rs]], written out here because WGSL can't see it.
