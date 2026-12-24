Notes on game.rs: a sheep walking, pulling and knitting, and the drawing of it all.

## file
at: file
kind: overview subgoals
concepts: game-loop fixed-step yarn-conserved
hash: d0e0e4874994
up: 633a5fb6

The game as the engine sees it: `Selvedge` implements [[winter:crates/winter-app/src/run.rs#game-trait|Game]]. It decides *where* and *when*. The rules decide *whether* ([[rules/selvedge.grg]]), and [[src/world.rs]] carries it out.

In reading order:
1. **State**: [[#constants]], [[#work]], [[#stages]], [[#selvedge-struct]], [[#new]].
2. **Walking** on ground made of stitches: [[#walk]].
3. **Pulling**: [[#loose-end]], [[#pull]].
4. **Knitting**, the longest part: [[#edge]], [[#lands]], [[#row-after]], [[#knit]], [[#knit-one]], [[#too-far]], [[#finish-row]].
5. **The moth**: [[#fly]]. **Finding things**: [[#find]].
6. **The end**: [[#begin-the-end]], [[#end]], [[#knit-whole]].
7. **What is seen**: [[#view-from]], [[#hint]], [[#draw-cloth]], [[#draw-things]].
8. The trait itself: [[#tick]], [[#view]], and [[#bindings]].

There is a bug to know about, in [[#finish-row]]: a bridge pulled back part of the way and knitted on can count as joined in mid-air.

## constants
at: 20-29
sym: const GRAVITY
kind: invariant
hash: 77c8d5d71620
up: 63c1df51

`HOP` is a speed. With this gravity it gives a hop of 0.5 m, which is also `STEP`, the most it can walk up. The two add up: at the top of a hop you can step on to something a metre above where you started, and get over small gaps that you'd refuse to walk into ([[#walk]]).

`SILL` is where the sheep stands once there's no land, and the bottom of the last picture is measured from it. The wood itself is placed by a number of its own in [[src/look.rs#window]]: a box 2 m thick at -5.2, so its top is at -4.2 as well.

## work
at: 31-42
sym: /// Something you have knitted
kind: purpose invariant pitfall
concepts: two-copies
hash: 3ea87f83bca4
up: 75d66004

What the game remembers of a bridge so that it can go on with it. The stitches are in the cloth ([[src/world.rs#cloth-struct]]). This holds the *plan*: which way it goes, what it was cast on to, and the middle of each row.

**`rows` can be longer than the bridge.** Pulling takes stitches from the cloth and doesn't touch `rows`. It's cut to size only when a new row is begun ([[#knit-one]]). So how far a bridge goes must be worked out from the count of stitches, and never from `rows.last()` or `rows.len()`. [[#finish-row]] gets that wrong.

`works` only ever grows. A bridge wholly pulled back stays in the list with an empty cloth, so whoever goes through it checks for that first.

## stages
at: 43-58
sym: enum Errand
kind: purpose
hash: 1334c8c80f81

Two small state machines. `Errand` is the moth's: away, eating, full, fleeing ([[#fly]]). `Stage` is the story's: play on the land, the last pull, the last knitting, done. It only goes forwards. Much of this file is a `match` on `Stage`, as camera, light, hints and controls all differ by it.

## selvedge-struct
at: 60-105
sym: pub struct Selvedge
kind: purpose
concepts: blend
hash: 9267deeba954
up: fde0aeed

Some that aren't clear from their names:
- `feet` and `eye` hold the last tick's value and this one's, for `view` to blend ([[winter:concept:blend]]).
- `owed` and `effort` turn a rate into whole stitches ([[concept:owed-stitches]]).
- `fresh` is false once something is finished, until knit is pressed anew. So holding the button to the end of a bridge doesn't start another one.
- `known` is how many patterns you know, and `chosen` an index into `PATTERNS`. The known ones are always its first few ([[src/world.rs#pattern]]).
- `dry` is the last place on *land* you stood on, where the sea returns you to. Your own bridges don't count, since you may have pulled them in.
- `picture` and `left` are for the last blanket ([[#knit-whole]]), and `order` for the last pull.
- `news` is what was said last, and when. `shown` is what's on the screen, so that a label is only knitted again when its words change.

## new
at: 108-170
sym: pub fn new(along
kind: runtime usage
hash: 0e481619427c
up: 9eba792d

Builds the world and puts the sheep in it. With `along` it also gives you what you'd have found: everything loose more than 4 m to the west is unravelled into your ball by the ordinary [[src/world.rs#pull]], and patterns are known up to there.

The last picture is designed here, before a stitch is moved ([[src/land.rs#blanket]]). It can be, since no yarn will be made or lost from now on ([[concept:yarn-conserved]]).

## walk
at: 188-270
sym: fn walk(&mut self
kind: subgoals runtime
concepts: stitch-everything
hash: 43824a0eacf1
up: 66027561

There are no solid shapes to bump into, only [[src/world.rs#floor]] at a point. Everything follows from asking it in several places:
1. **Turn** towards where you push, the short way round.
2. **Climb?** If a stitch of *rib* is just ahead, between 0.15 and 0.9 above the feet, you go up at 2.7 m/s. It asks whose stitch it is, so a rib you knitted is a ladder and a cliff isn't.
3. **Step**, east-west and north-south apart, so that you slide along a wall. A step is refused if there's a wall (floor more than 0.5 up), or an **edge**: a drop both just ahead and 0.9 further on. A sheep doesn't walk off, but it can hop off.
4. **Fall or hop**, then **land**. Being lifted is limited to 5 m/s, so bumps are felt as slopes.
5. **Remember** dry land, and go back there from the sea.

Two different drops are asked for (0.35 near, 1.3 further on) so that you can walk down a slope or on to a bridge that sags a little.

The way you push is by the compass and not by the camera, which always looks towards the hills and is only turned a little aside.

## loose-end
at: 281-304
sym: fn end_of
kind: runtime rationale
concepts: loose-end
hash: b88512657f99

What `pull` takes hold of. It's the nearest loose end within 3.7 m. For a tree or knoll the distance is taken to its middle, as its end is up at the top.

If there's none, it's whatever you knitted last that still has stitches, **however far away**: "you still hold the other end of it". That is a kindness with a purpose. You cross a bridge, and then need its yarn on this side. A test sees to it (`a_bridge_can_be_taken_back_from_anywhere`). It also means that pull is almost never without effect once you've built something.

## pull
at: 306-336
sym: fn pull(&mut self
kind: runtime
concepts: owed-stitches loose-end
hash: 5a06ba8ab730
up: 7ec60b25

Press beside the last loose end and the end begins, at once and for good. Otherwise the button picks a cloth, and holding it takes stitches faster and faster: 28 a second at first, up to 210 after 1.7 seconds. The first is immediate, as `owed` starts at 1.

When [[src/world.rs#pull]] gives `None` there are two possible reasons. If the cloth still has stitches, something hangs from its end, and the player is told.

## edge
at: 340-377
sym: /// Looks ahead for an edge
kind: runtime
hash: 483d0fafc520
up: 3963e437

Finds where a new piece should start. It feels its way ahead from the feet, 18 steps of 10 cm in one of four directions:
- a **drop** of more than 0.6: there is the edge, start 0.3 before it;
- a **wall**: stop looking. Only rib starts here, 0.35 before the wall;
- nothing within 1.7 m: none, except that rib starts just ahead, on flat ground.

East-west is favoured a little (the 0.8), as the way lies east.

Then it takes the nearest *stitch* within 0.6 of that point. That's the one everything hangs from, and whose row decides how far you may go ([[rules/selvedge.grg#cast-on]]).

## lands
at: 379-387
sym: /// Whether there is land
kind: invariant
concepts: joined
hash: ef71e5812bf0

The height of the highest stitch at a place that belongs neither to this bridge nor to **what it was cast on to**. The second exclusion keeps a bridge from counting as joined to the edge it starts from. It also means that a bridge can never join back on to the same island.

Another of your own bridges does count as land.

## row-after
at: 389-411
sym: /// Where the next row
kind: runtime
hash: 9817715ecade

Where the next row goes. For all but rib it's one row on. **Plain droops** more with each row, by about 34 cm in all at its full 12 rows. That is for the eye, and it's the reason a sagging bridge can end too low to join. The limit itself is in the rules.

Rib looks for a wall:
- wall ahead whose top is higher: go straight up;
- been up a wall, and now level with its top: go on over it;
- no wall yet: lean, like a ladder.

Whether it has been up a wall is read from the rows themselves: is there one, after the first, that faces straight up? The first doesn't count, as every rib begins facing up. So nothing has to be set back when a rib is pulled back to below where it met the wall. [[#knit-one]] has cut `rows` by then, and the rib leans again.

## knit
at: 414-431
sym: fn knit(&mut self
kind: runtime
concepts: owed-stitches
hash: e6fcf41a7a78

The same shape as [[#pull]], a little slower: 34 stitches a second at first, 105 at most. Pulling wins if both are held. `self.fresh` is in the loop's condition as well, since [[#knit-one]] may end it half way through a tick's share.

## knit-one
at: 433-515
sym: fn knit_one(&mut self)
kind: subgoals invariant
concepts: there-and-back reach pattern-number
hash: ced6c4b3c084
up: 601cc2c3

Knits one stitch, wherever it should go:
1. **Which piece?** The newest of this pattern that isn't joined and whose end is within 3.9 m. Otherwise find an [[#edge]] and cast on. If there's no edge either, you may be standing at the start of a piece whose end is far ahead. Then it waits, for you to catch up, without complaint.
2. **Which row and place?** From the number of stitches: `n = made / each`, `k = made % each`.
3. **A new row?** Cut `rows` to what is really there, ask the rules ([[src/world.rs#next-row]]), and plan where it goes ([[#row-after]]).
4. **Where, and on what?** `stitches[n * each - 1 - k]` is the stitch right underneath. The row below was worked the other way, so its last is under this one's first ([[concept:there-and-back]]).
5. Knit it, and at a row's last stitch, [[#finish-row]].

All of the first row hangs from the *one* stitch of the edge that was found. That is enough to pin the edge.

What you knit with is not chosen here or anywhere: it's the end of your ball ([[concept:winding]]).

## too-far
at: 515-526
sym: fn too_far
kind: usage
concepts: reach
hash: d316ab0636bd

What the player hears when a rule doesn't match. The rules know only that a row is too far out. This turns it into a reason, pattern by pattern.

## finish-row
at: 528-553
sym: /// What a whole row can lead to
kind: runtime pitfall
concepts: joined reach
ask: activity:modify-rejoin
hash: ab0363c3ca0f
up: 3017e36b

After each whole row, two questions about the world around it: is there a flower under it ([[src/world.rs#bloom]]), and is there land just beyond? If there's land at about the right height (45 cm up or down, though a rib must be nearly level with the top), the bridge is **joined** ([[concept:joined]]), and knitting stops until the button is pressed again.

**Pitfall, and a bug:** it takes `w.rows.last()` for the row just finished. After some has been pulled back that may be the *old* last row, far ahead ([[#work]]). Begin with a bridge of 9 rows that has reached land. Pull back until the end is in the middle of a row, and knit. When that row is full, the land beyond the old ninth row is found, and the bridge counts as joined with 6 rows. It stops in mid-air and won't go on from there, since [[#knit-one]] passes over joined pieces. Whatever is cast on to it starts at a reach of 1, as if from land. Flowers are looked for in the wrong place in the same way.

If the pull happens to end exactly between two rows, `rows` is cut in time and all is well. In a run of the first gap, of 59 lengths of pull 34 went wrong. `w.rows[n]`, with the number of the row just finished, is what is meant. See it for yourself, and mend it, in [[activity:modify-rejoin]].

## fly
at: 557-631
sym: fn fly(&mut self
kind: runtime
concepts: yarn-conserved
hash: 80c6fa6beb57
up: 734241b7

The moth's round:
1. **Away** until its time comes, you've learnt lace (`known > 2`), and there's food: a piece *you* knitted, of more than 12 stitches, whose end is within 15 m of you. The newest first.
2. **Eating** from its loose end, 6 stitches a second, up to 40 or until it can't. It uses the same rule as you, so it can't eat what something hangs from, and what it eats is only moved ([[rules/selvedge.gm#holders]]). A joined bridge that it nibbles is no longer joined.
3. **Full**: it hovers by you until you baa.
4. **Fleeing**, after a baa within 10 m: gives it all back, 2 stitches a tick, and stays away for 13 seconds more.

It never eats the land, whatever the hint says. And `tick.number % 20` is one of the few places that count ticks and not seconds, so it depends on there being 120 a second.

## find
at: 633-665
sym: fn find(&mut self)
kind: runtime invariant pitfall
concepts: pattern-number
hash: 90b4dc8fa5ba

Buttons, patterns to learn, and the growing of flowers.

Only the **next** swatch is ever looked for: `SWATCHES[known - 1]`. Then `known` goes up by one, and `chosen` becomes `pattern as usize`. That is right only as long as `SWATCHES`, `PATTERNS` and the enum are in one order. The last arm of the `match` says "YOU LEARNT CABLE" for anything new.

## begin-the-end
at: 669-687
sym: pub fn begin_the_end
kind: runtime invariant
concepts: loose-end
hash: eefc319b4539

The moth's share comes back, everything becomes loose, and the order of the great pull is settled. The next is **last** in the list, for `pop`.

The order isn't only for show. Something with a bridge hanging from it can't be pulled up, so what you made has to go first, and the newest first of all, for a bridge may hang from an older one. `-1000 - c` does both. After that it goes from west to east by the middle of each cloth, and the island you stand on last.

If the order were wrong, [[#end]] would drop a cloth at the first stitch it can't pull, and the last blanket would be too small. The test of the whole game would notice.

## end
at: 689-770
sym: fn end(&mut self, tick
kind: runtime
concepts: owed-stitches
hash: 53d872f19fcd
up: c2774557

Takes the place of walking, pulling and the rest once the last pull has begun. The rate climbs to 2,900 stitches a second, 24 a tick, if you hold on. Let go and it starts again from 200: "DO NOT LET GO!".

`None` from a pull means that this cloth is done, and the next one is taken. When there are none, it counts what you have of each dye, and the last cloth begins ([[src/world.rs#begin]]).

The sheep falls to the sill as soon as its island has gone from under it, by the same gravity.

## knit-whole
at: 772-816
sym: /// Knits one stitch of the picture
kind: runtime
concepts: winding there-and-back yarn-conserved
hash: 70f6b7579bd2
up: fe4e2426

For each stitch of the picture:
1. which dye is wanted here. If there's none left, the closest there is, which doesn't happen, as the picture was made to fit ([[src/land.rs#blanket]]);
2. find the **outermost** stitch of that dye in the ball, and splice it to the end ([[src/world.rs#splice]]);
3. knit it, on top of the one below.

It never asks for a stitch's old place or number. A bit of sky may end up in a heart.

## view-from
at: 820-866
sym: /// Where the view should be
kind: runtime
hash: 75f7acfa882d
up: 66027561

The camera for each stage. On the land it's behind and above, further off the bigger your fleece is. It tries five directions in turn and takes the first from which nothing is in the way, testing ten points along the line of sight against [[src/world.rs#floor]]. As that knows only what can be stood on, a tree can hide you, and does.

It gives a goal. [[#tick]] moves the eye towards it, a part of the way each tick.

## hint
at: 868-918
sym: /// What to say, unless
kind: usage pitfall
hash: 4ac7829fe74e
up: 1fdc9b3a

The tutorial: a list of cases, the first that fits wins. Most go by `x`, with numbers that follow the islands in [[src/land.rs#sheets]] and have to be moved with them. All in capitals, since [[src/label.rs#letters]] has no others.

`YOU WILL NEED 500` is rounded up: the last gap takes about 470 stitches of cable. It can be done for less by starting with plain ([[activity:trace-reach]]).

## draw-cloth
at: 920-994
sym: fn draw_cloth
kind: runtime
concepts: stitch-everything
hash: 7c032981f0ab

Goes through every stitch of every cloth, each frame, and draws those in view that face the eye. No list is kept between frames.

Movement is only put on here and changes nothing: waves in the sea, wool giving way under a foot, trees swaying, a new stitch dropping into place, and the last 26 stitches of a thread shaking as they're about to go. What you *walk* on stays still. So the sheep is drawn 7 cm lower, to stand in the dent it makes ([[#view]]).

## draw-things
at: 1026-1161
sym: fn draw_things
kind: runtime
hash: 072ff0bf483e

All that isn't cloth: needles, tails on loose ends, swatches, buttons, flowers, the last loose end, the moth. Most are left out if they're too far off in x.

The waving yellow tail marks what [[#loose-end]] can take. Trees and knolls always have one, but of your own pieces only the newest.

## describe
at: 1163-1183
sym: pub fn describe
kind: usage pitfall
hash: 9fb59c28c189

One line about the state of play, printed after a script and shown by tests that fail.

**Pitfall:** the number in `made` is `rows.len()`, the length of the plan and not of the bridge ([[#work]]). A bridge pulled in altogether is still listed with its 9 rows. To find how long a bridge is, use `yarn`.

## tick
at: 1196-1253
sym: fn tick(&mut self, tick
kind: runtime subgoals
concepts: game-loop fixed-step
hash: 9885dafd92f4

120 times a second: restart if asked, look about, then for play walk → pull → knit → moth → find, or else [[#end]]. Then the camera and the words.

The order matters in one place. `pull` may begin the end, which is why the stage is asked for a second time straight after.

There is **no rule tick**, unlike in redraw. Rules run when something is done, once for each stitch, and otherwise the graph rests.

Starting again replaces the whole game and always goes back to the start, whatever `--at` said.

## view
at: 1255-1348
sym: fn view(&mut self
kind: runtime subgoals
concepts: blend finish-shader
hash: 90435810da60
up: 55d87cc5

Fills the scene for one frame:
1. feet and eye, blended between two ticks;
2. all instances, into a list that is taken out of the scene and put back so that its memory is used again;
3. the label's age, for being knitted in;
4. the light: `late` goes from 0 in the west to 0.85 in the east, so **time passes as you walk**, and back if you do;
5. `tune`, sixteen numbers for the shader, whose meanings are written down only there ([[src/wool.wgsl#tune]]);
6. shadows: in play, 19 m round what you look at, moved in steps of 3 m. That keeps shadow edges from crawling as you walk (inferred).

`timed` is for `--frames`, and is the only use of a real clock.

## bindings
at: 1367-1418
sym: pub fn bindings
kind: usage
hash: d6688926712d
up: 107f9b00

Names for what the player can do. Scripts use the same names ([[play.script]]), and a test checks that a gamepad can do everything. How bindings work: [[winter:crates/winter-app/src/input.rs#bindings]].

## tests
at: 1420-1517
sym: #[cfg(test)]
kind: usage
concepts: scripted-play yarn-conserved
hash: b3695734f1ae
up: 91a5ce8e

Each plays a script from some x and looks at where it ends. `play` checks each time that no yarn was made or lost.

Most come in pairs that prove a puzzle *needs* its pattern: lace gets over the flowers and plain doesn't, ribs climb the cliff and plain doesn't.

`a_rib_pulled_back_leans_again` plays only the beginning. Then it plans a rib row by row, cuts it back to three rows, and asks for the fourth again ([[#row-after]]).

What isn't tested is pulling part of a bridge back by hand and knitting on, which is where the bug in [[#finish-row]] is. Nor is anything drawn. A panic in `view` gets past all of these ([[src/look.rs#swatch]]).
