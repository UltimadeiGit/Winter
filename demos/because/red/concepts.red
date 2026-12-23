Ideas particular to Because. General ideas about graphs, rules and the engine are Winter's: start at [[winter:concept:host-graph]].

## event-node
kind: concept
needs: concept:node-class concept:pattern
up: cbb55118

**What happens is a node, joined by an `Of` edge to what it happened to.** "The cat leapt" is a `Leapt` node, then `Of`, then the `cat` node. It isn't a flag on the cat ([[rules/because.gm#event]]).

A node can be matched by the next rule, and that is all the game needs from it:
- as something **present**: `l:Leapt -:Of-> c:Cat` is what the vase needs in order to fall ([[rules/because.grg#topple]]);
- as something **absent**: `negative { :Leapt -:Of-> c; }` is what Mr. Grey needs in order to trip over the cat ([[rules/because.grg#falls]]).

Nothing is ever taken out of the graph, so after a run it holds the whole story. In Rust the same event is known by two strings, `("Leapt", "cat")`, its [[src/story.rs#key|key]].

## beat
kind: concept
needs: concept:event-node concept:sequence
up: 9efa3694

**Time in a story is counted in beats, and a cause is always at least one beat older than what it leads to.** `::now` is the number of the beat, every event keeps the one it happened on in `at`, and rules ask for `x.at < ::now` ([[rules/because.grg#beat]]). Without that, one beat would run the whole chain from the phone to the lamp going out, because each `Rule*` sees what the rules before it have just made.

Longer waits are written the same way: Mr. Grey reaches the stairs at `::now >= w.at + 5`.

**What is absent works differently.** A `negative` looks at the graph as it is *now*, this beat's events included. So if two rules could both act on the same beat and each rules the other out, the one that comes first in `Beat`'s list wins. An example is worked out in [[rules/because.grg#stab]], and [[activity:modify-patience]] turns on it.

Beats are not ticks and not seconds. A story is run from beginning to end inside a single tick, before anything is drawn ([[src/story.rs#tell]]).

## thread
kind: concept
needs: concept:event-node concept:recorded-causes
up: 04f623c0

**A thread from A to B means that the rule which made B matched A.** Nobody has written down what causes what. The engine records what every rule matched and made ([[winter:concept:recorded-causes]]), and [[src/story.rs#history]] keeps the matched things that are events. In the first story of page one, `Stumble` matched a `Woke` and an `Out`, so two threads run to the X at the foot of the stairs.

So the *way a rule is written* decides what the player sees. Mention an event in the pattern and there is a thread. Test it any other way and there is none: see [[concept:silent-cause]].

They are drawn by [[src/game.rs#draw-threads]].

## pulled-thread
kind: concept
needs: concept:event-node
up: 55dd8586

**To pull a thread is to run the story again in a world where one thing may never do one thing.** The game doesn't work out what to undo. It makes a new graph, writes the event's name into the `never` of the thing it happened to ([[rules/because.gm#thing]]), and runs all the rules from the first beat ([[src/story.rs#tell]]). The two stories are then compared to see what to show ([[src/game.rs#pull]]).

That is why taking something away can make things *happen*. Without the call that woke him, Mr. Grey burns in his chair. No rule says "if the phone doesn't ring, he burns". A rule says that a sleeper drops his cigarette on beat 5, and in the first story he was up by then ([[rules/because.grg#ember]]).

It is a real "what if", and cheap: three whole pages take about 1.4 ms (measured on one computer, release build).

## backup-cause
kind: concept
needs: concept:pulled-thread
up: 6bc5180b

**A second cause that stands ready, and acts only if the first doesn't.** It is what makes the pages puzzles: most threads can be pulled in vain. Page two is made of them:

| Pulled | What does it instead | Rule |
|---|---|---|
| the mover lets go of the rope | the wet rope slips, two beats later | [[rules/because.grg#slip]] |
| the piano falls | it swings into the hotel sign, and that falls | [[rules/because.grg#drop-swing-knock]] |
| the bullet cuts the cable (page three) | it hits the chandelier | [[rules/because.grg#shot-goes-somewhere]] |

They are all written alike: match the same cause, wait a beat or more longer, and have a `negative` for the first way. The wait is what lets the first way win when it can.

These rules don't look at `never`. They can't happen in a first story, so nobody can ever point at them and pull. See [[concept:one-answer]].

## silent-cause
kind: concept
needs: concept:thread concept:negative
up: bb09147e

**Something that didn't happen can be a cause, but it has no thread.** `Shock` needs a wet wire *and* a lamp that has not blown the fuse. The second is a `negative`, a `negative` matches nothing, and what matched nothing can't be in the engine's record ([[winter:crates/winter-graph/src/engine.rs#history]]).

The game says those causes in words instead, written by hand in [[src/cases.rs#line-struct|`Line::why`]]: "THE LAMP NEVER BLEW THE FUSE", "NOBODY WOKE HIM". Nothing checks these sentences against the rules. If you change a `negative`, read the `why` of its event again. A puzzle of its own: [[activity:explain-absence]].

## one-answer
kind: concept
needs: concept:pulled-thread
up: 44bf6919

**On each page exactly one event, pulled alone, ends it well, and every pull ends somehow.** That's the rule of the game's design, and it isn't written in the rules or in the Rust. It comes out of how all the rules work together, so any new rule can break it. A test tries every thread of every page and compares what it finds with [[src/cases.rs#case-struct|`Case::answer`]] ([[src/story.rs#tests]]).

| Page | The one | Its end | Beat |
|---|---|---|---|
| 1 | the vase fell | he answers the phone | 10 |
| 2 | she opened her umbrella | she looks up and steps aside | 7 |
| 3 | the boy held the lift | she steps out before it falls | 9 |
| last | you had cards printed | nobody ever knew | 10 |

"Well" means only that no `Harm` was made ([[rules/because.gm#kinds]]).

## how-far
kind: concept
needs: concept:event-node
up: d3890302

**Everything in a scene is drawn from one number for each event: how far it has come, from 0 (not at all) to 1 (done).** `a("Fell", "vase")` at 0.35 is a vase halfway down. No scene keeps any state between frames: no speeds, no particles, nothing that "has started" ([[src/sets.rs#file]]).

So an event can be undone by turning its number down again, and nobody had to write a "reverse" for any of them. It also means that a scene must look right for any mix of numbers that the stories can give, and that a new event is invisible until some drawing asks for it.

The numbers are kept in `Because::shown`. They follow the story, and are not the story ([[src/game.rs#follow]]). One thing more goes in: `clock`, for what flickers and falls all the time, and it stands still when the story does.

## pale-not-colour
kind: concept
needs: concept:finish-shader
up: 542b4c77

**In this game red means "how pale" and green means "how much light".** The picture is ink and paper only, so things need no colour, and the channels carry something else. [[src/draw.rs#put]] gives every solid thing the colour `(pale, 1, 0)`. The engine multiplies it by the light, and [[src/look.wgsl#value-at]] divides red by green to get `pale` back, with green left over as the light.

What must keep its true colour (threads, letters, boxes) has surface number 1 and is passed through. The numbers 1 and 2, and the colours of paper and ink, are written once in Rust and once in WGSL, and must agree ([[src/draw.rs#colours]], [[src/look.wgsl#surfaces]]).

## sheet
kind: concept
needs: concept:window
up: cb865454

**The comic page is made of real things that hang 16 cm in front of the camera.** Boxes, letters and panels are flat cards in the 3D scene, placed so that one unit is one pixel of a 1600 by 900 page ([[src/sheet.rs#at]]). The renderer needs no 2D mode for it, and the finish treats them like anything else.

The small panels and the pictures on the office wall are [[winter:concept:window|windows]] into a second scene. There are only three windows, which decides more than it seems to: at most three panels at once, and none on the last page, where the pictures have taken all three ([[src/game.rs#draw-sheet]]).
