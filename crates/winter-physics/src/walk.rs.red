Notes on travelling over surfaces: floors, walls, corners.

## file
at: file
kind: overview rationale
concepts: walker
hash: baefe36ccc40
up: 58f14bbb

Moves a *point* over surfaces, turning with them: along the floor, up the wall, over the top. Up is wherever the surface faces.

The obvious way would be to follow a mesh from triangle to triangle. This doesn't, because a level is made of many separate things, a wall standing on a floor, a crate against the wall, whose triangles aren't joined. So it feels its way with short rays, as an insect does ([[#look-ahead]]). It's enough for things to touch.

No demo uses it so far. The CLI's character does when it dives into snow ([[crates/winter-cli/src/sandbox.rs#swim]]), and `sandbox/climb.script` shows it going up a wall ([[activity:predict-climb]]). [[horizon:src/walk.rs]] does follow a mesh from face to face, since its land is one mesh.

## stop
at: 20-36
sym: #[derive(Clone, Copy, Debug)]
kind: usage
hash: 821d995a96f8

A walk that ends early says why. `Blocked` carries the point that `can_enter` turned down, so the game can say what is in the way. `Edge` means that nothing was found to go on to. That is right at the rim of an open sheet. On solid things, which always have another side, it means that the feelers missed something ([[#look-ahead]]).

`stop: None` means that the whole distance was covered, or that there was no direction to go in. In that case `direction` is zero too, so check it before you keep it for later.

## walk
at: 46-109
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
at: 111-156
sym: fn look_ahead
kind: runtime subgoals
concepts: walker
ask: activity:predict-climb
hash: e230cce33136

Short rays, in this order, until one gives an answer:
1. **Ahead**, 2 cm above the surface: a wall rising in front.
2. **Down**, at the end of the step: more ground. If it faces the same way at the same height it is `Flat`; if it slopes it is a `Fold`.
3. **Ahead** again, half a millimetre above the surface: a ledge so low that the first ray flew over it.
4. **Back**, from half a millimetre *below* the surface beyond the edge, and then from 2 cm below: the side that was just passed, at an outside corner.

A hit alone isn't enough for a fold. `join` works out where the *plane* of the new face crosses this one, and only a crossing within this step counts. The plane is used, not the hit, because the first ray flies 2 cm off the surface and so meets a sloping face in the wrong place.

**The low rays are for ledges under 2 cm**, such as a mat on a floor. Looking back starts just under the surface for the same reason: 2 cm down is below the mat, and if the floor is made of tiles, the ray would find the side of one in a join hidden under the mat, and the walk would go down into the floor. `climbs_onto_low_ledges_and_down_again` tries ledges from 1.5 mm to 5 cm with such joins under them. What differs by less than a millimetre (`SLACK`) counts as level.

The 0.02 (`LIFT`), 0.0005 (`LOW`) and 0.1 are metres. A world built at another scale would need others.

## turn
at: 175-179
sym: /// Turns a direction by the angle
kind: rationale
hash: deabf71c4784

Turns the direction as if the two faces were hinged. Unfold them flat and the path is a straight line, so crossing an edge at a slant goes on at the same slant (`crosses_edges_at_an_angle_in_a_straight_line`). The last line takes out what rounding has left pointing off the surface, which would otherwise add up over many corners.

[[#walk]] turns at every fold, and hands you the last direction.

## tests
at: 181-346
sym: #[cfg(test)]
kind: usage
concepts: walker
hash: 0aa4cd4c7d4c

`climbs_a_wall_that_begins_exactly_where_the_floor_ends` is there for a hard case: the wall starts at the very line where the floor stops, so two rays can each just miss. It tries 100 step lengths, so that a tick ends at every possible distance from the join, for boxes and meshes both. If you change `SLACK`, `LOW` or `LIFT`, that test and `climbs_onto_low_ledges_and_down_again` will tell you.
