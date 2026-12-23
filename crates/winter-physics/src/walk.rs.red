Notes on travelling over surfaces: floors, walls, corners.

## file
at: file
kind: overview rationale
concepts: walker
hash: 80c796f33394
up: 58f14bbb

Moves a *point* over surfaces, turning with them: along the floor, up the wall, over the top. Up is wherever the surface faces.

The obvious way would be to follow a mesh from triangle to triangle. This doesn't, because a level is made of many separate things, a wall standing on a floor, a crate against the wall, whose triangles aren't joined. So it feels its way with short rays, as an insect does ([[#look-ahead]]). It's enough for things to touch.

No demo uses it so far. The CLI's character does when it dives into snow ([[crates/winter-cli/src/sandbox.rs#swim]]), and `sandbox/climb.script` shows it going up a wall ([[activity:predict-climb]]). [[horizon:src/walk.rs]] does follow a mesh from face to face, since its land is one mesh.

## stop
at: 18-34
sym: #[derive(Clone, Copy, Debug)]
kind: usage
hash: 821d995a96f8

A walk that ends early says why. `Blocked` carries the point that `can_enter` turned down, so the game can say what is in the way. `Edge` means that nothing was found to go on to. That is right at the rim of an open sheet. On solid things, which always have another side, it's a sign of a ledge too low to feel, up or down ([[#look-ahead]]).

`stop: None` means that the whole distance was covered, or that there was no direction to go in. In that case `direction` is zero too, so check it before you keep it for later.

## walk
at: 44-107
sym: impl World {
kind: runtime subgoals usage
ask: activity:predict-climb
hash: 2131ec1716ed

1. **Flatten the direction** into the surface. One that points straight out of it gives a walk of no length.
2. **Step** by at most 10 cm: look ahead ([[#look-ahead]]), ask `can_enter`, and go on. At a fold, go exactly to the join and turn.
3. **If nothing is found, or the level ground ahead isn't allowed, halve the step** and try again, down to 1 mm. (A fold that isn't allowed ends the walk at once, just short of the join.) That finds the edge of things to within a millimetre without small steps everywhere. After a success the step grows again.
4. **Settle** onto the surface at the end, as joins on a ball lie a little outside it.

`can_enter` is asked at every step, not only on new faces, so it should be cheap. It sees the whole `SurfacePoint`, and usually decides by `surface`.

Give `direction` back in on the next tick. After a corner the old one points into the wall or away from it. A test takes 200 short walks round a cube and comes within 2 cm of one long one.

## look-ahead
at: 109-154
sym: fn look_ahead
kind: runtime subgoals
concepts: walker
ask: activity:predict-climb
hash: 9b348126fd35

Three rays, in this order:
1. **Ahead**, 2 cm above the surface: a wall rising in front.
2. **Down**, at the end of the step: more ground. If it faces the same way at the same height it is `Flat`; if it slopes it is a `Fold`.
3. **Back**, from 2 cm *below* the surface beyond the edge: the side that was just passed, at an outside corner.

A hit alone isn't enough for a fold. `join` works out where the *plane* of the new face crosses this one, and only a crossing within this step counts. The plane is used, not the hit, because the ray flies 2 cm off the surface and so meets a sloping face in the wrong place.

**Pitfall: a ledge lower than about 2 cm stops a walk**, with `Stop::Edge`, as if the world ended there.
- *Going up*, the first ray flies over the ledge, the second finds ground at another height, which is neither `Flat` nor `Fold`, and the third has nothing behind it to find.
- *Going down*, the third ray looks back from 2 cm below. If the ledge is a mat that merely lies on the floor, that is below the mat too, and it finds nothing. If its box reaches further down into the floor, the ray meets its side and the walk goes on.

Tried with 5, 10 and 15 mm: a mat lying on the floor can be neither climbed nor left, and one sunk 20 cm into the floor can be left but not climbed. At 25 and 30 mm all of it works. So let anything thinner lie flush with the floor.

The 0.02 (`LIFT`) and 0.1 are metres. A world built at another scale would need others.

## turn
at: 156-160
sym: /// Turns a direction by the angle
kind: rationale
hash: deabf71c4784

Turns the direction as if the two faces were hinged. Unfold them flat and the path is a straight line, so crossing an edge at a slant goes on at the same slant (`crosses_edges_at_an_angle_in_a_straight_line`). The last line takes out what rounding has left pointing off the surface, which would otherwise add up over many corners.

[[#walk]] turns at every fold, and hands you the last direction.

## tests
at: 162-327
sym: #[cfg(test)]
kind: usage
concepts: walker
hash: 1e27e9bdfe2a

`climbs_a_wall_that_begins_exactly_where_the_floor_ends` is there for a hard case: the wall starts at the very line where the floor stops, so two rays can each just miss. It tries 100 step lengths, so that a tick ends at every possible distance from the join, for boxes and meshes both. If you change `SLACK` or `LIFT`, that's the test that will tell you.
