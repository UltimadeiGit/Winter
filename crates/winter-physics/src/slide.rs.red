Notes on moving an upright capsule through solid things.

## file
at: file
kind: overview subgoals
concepts: walker
hash: 6e6d7d699450

How a body gets about without passing through walls. It's the usual "collide and slide":
1. push the body out of anything that has moved into it ([[#push-out]]);
2. sweep it along the motion until it touches something ([[#sweep]]);
3. take away the part of the motion that goes into that surface ([[#keep-clear]]);
4. go on with what's left, up to six times.

[[#slide]] does all that. Everything else about walking is up to you: gravity, jumping, stopping on slopes ([[concept:walker]]).

## skin-gap
at: 13-14
sym: /// The gap kept between a capsule
kind: invariant
hash: 6fb642088979

Five millimetres that are always left between a body and what it touches. Without a gap, rounding would put the body a hair inside the wall now and then, and the next sweep would start in contact.

You'll notice it as a body at rest standing at y = 0.005 on a floor at 0. Don't test for `feet.y == 0.0`. The name has nothing to do with [[concept:skin]] in winter-mesh.

## capsule
at: 16-22
sym: /// An upright capsule
kind: usage
concepts: walker
hash: fd6df3df96d7

The position is that of the **feet**, the lowest point, not the middle. `height` is all of it, both rounded ends included, so a capsule can't be less than twice its radius high; if you ask for less you get a ball.

The rounded foot does something useful for nothing: it rides up small steps. A capsule of radius 0.4, going 2 cm forwards and 1 cm down each tick, went up steps of 0.1 and 0.2 and was stopped by 0.25. With 2 cm down each tick, 0.2 stopped it too. So how high it gets depends on the radius *and* on how hard it is being pulled down. There is no `step_offset` to set, as in Unity.

## sweep
at: 46-81
sym: /// The first thing a capsule touches
kind: runtime
hash: 9f3b4e8fb545

The whole path is tested, not just its end, so no speed is too great: 500 m in one tick stops at the first wall. The answer is a *fraction* of the motion, from 0 to 1.

Two settings keep a body from getting stuck. `stop_at_penetration: false` lets one that starts out touching something move away. And a surface counts as hit only if the motion goes *into* it (`normal · motion < −1e-6`), so walking along a wall you lean on isn't a collision.

[[#slide]] calls it up to six times a tick.

## slide
at: 83-103
sym: /// Moves a capsule, sliding along
kind: usage pitfall
concepts: walker
hash: 4702e57dd879
up: 2edd1a0c

`motion` is a distance, so give it speed × seconds. The answer has the new place and everything touched on the way, in order.

What to do with the contacts, every tick:
- **take the speed out of each surface** you ran into. `slide` bends this tick's motion only. If you leave your velocity alone, falling speed builds up while you stand on the ground, and you drop like a stone at the next ledge;
- **decide whether you're standing**: some contact with `normal.y` above 0.6 or so.

**Pitfalls:**
- With no downward motion nothing below is touched, so "am I on the ground" is false. Keep gravity on while standing.
- What [[#push-out]] did isn't among the contacts. A body lifted out of a floor and otherwise still reports none.
- After six surfaces in one tick, what's left of the motion is dropped.

Used in [[crates/winter-cli/src/sandbox.rs#walk]] and [[seasons:src/game.rs]].

## push-out
at: 105-122
sym: fn push_out
kind: runtime
hash: ac587e23baba
up: bbc6e183

For when the world moved into the body, or it was put somewhere badly. It takes the deepest contact, moves out along its normal by that depth and the gap, and looks again, at most four times. In a narrow place, where the way out of one wall leads into another, it can end still inside.

It goes out by the *shortest* way. Tried with a wall 0.1 thick: a body whose middle is 0.1 past the wall's middle comes out on the far side.

It's what makes [[crates/winter-physics/src/world.rs#set-pose]] bearable for slow doors.

## keep-clear
at: 125-150
sym: /// Removes the part of a motion
kind: rationale subgoals
hash: c29ad5993ceb

Taking the motion out of one surface may send it into another met earlier in the same tick. So it tries, in this order:
1. nothing, if the motion clears every surface so far;
2. along one surface, if that clears all the others;
3. along the line where two surfaces meet, such as the foot of a wall;
4. stopping.

The simple version, which looks only at the latest surface, trembles in corners: it goes back and forth between the two walls until its tries run out.

Your own velocity needs the same treatment, but simpler: see [[#slide]].

## tests
at: 152-223
sym: #[cfg(test)]
kind: usage
concepts: walker
hash: f3c35f590bee

A room with a floor and two walls at x and z = 5. The capsule's radius is 0.4, so 4.6 is as far as its middle can go, less the gap. `slides_along_a_wall_and_stops_in_a_corner` is the best description of what a walker should feel like.
