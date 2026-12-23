Ideas particular to redraw. General ideas about Winter and GrGen are in the engine's concepts: [[winter:red/concepts.red#host-graph]].

## graph-is-truth
kind: concept rationale
needs: concept:host-graph
up: 49b958c6

**The graph is the only true record of the world; everything else is a copy made from it.** In redraw:
- the world changes *only* by applying rules ([[src/world.rs#apply]]);
- after each change, [[src/world.rs#read]] copies what the game needs into plain Rust `cells`;
- walking, drawing and the camera read only `cells`, never the graph.

Why bother, rather than keeping a `Vec<Cell>` and changing it directly?
- **The rules are the design document.** Every law of the world that can be stated as "this may change into that" is in [[rules/redraw.grg]], in one short, declarative place.
- **Forecasting for free.** Copy the graph, apply the same rules, and you know exactly what will happen ([[src/game.rs#lens]]).
- **Tools see everything.** The stepper demo ([[demo:stepper]]) can show and drive the real world because the world is one graph.

The price is the copying in `read`, and a discipline: never change `cells` directly, or the two disagree. Unity's equivalent would be keeping all gameplay state in one ScriptableObject-like model that components only read, and changing it only through a small set of commands.

## media-cycle
kind: concept
needs: concept:rule
up: 63d9867f

The three media form a cycle of "beats", like rock-paper-scissors: **pencil beats ASCII, ASCII beats pixels, pixels beat pencil.** With media numbered 1 to 3, "x beats y" is `x == (y + 1) % 3 + 1`, and redrawing a plot turns it into the medium that beats it ([[rules/redraw.grg#cast]]).

Three consequences run through the game:
- a wave spreads only into ground of the medium it replaced ([[rules/redraw.grg#spread]]);
- redrawing the same ground **twice** turns it into the third medium, and each region's obstacle is built so that only its third medium lets you past ([[src/world.rs#premade]]);
- with no one medium on top, the final war can't end ([[rules/redraw.grg#war]]).

## double-buffer
kind: concept
needs: concept:all-bracket
up: ff45163b

**Update everything from the old state, then switch to the new state all at once.** Cellular automata (Conway's Life, spreading fire, water) need it. If cells updated one at a time from a partly updated grid, a change could race across the whole grid in one step, and the result would depend on update order.

redraw does it with two attributes and two rules:
- `wet` is the front **now**, `soon` is the front **next tick**;
- [[rules/redraw.grg#spread]] reads `wet` and writes `soon`;
- [[rules/redraw.grg#dry]] copies `soon` into `wet`.

`[Spread]` helps too: all its matches are found before any is applied ([[winter:concept:all-bracket]]), so nothing written during the pass is read in the same pass. `soon` is still needed, for the reason given in [[activity:explain-soon]].

## media-laws
kind: concept rationale
up: 7d400bad

"Each medium has its own laws" (README). The laws are **not** in the rules. They are in Rust, in exactly two places:

| Medium | Law | Where |
|---|---|---|
| Pencil | water is only drawn: stand on it | [[src/world.rs#cell-floor]] |
| Pixels | jump 4.9 high instead of 1.0 | [[src/game.rs#walk]] |
| ASCII | a wall is only a word: walk through it | [[src/world.rs#cell-floor]] |
| ASCII | words can be carried | [[rules/redraw.grg#take]], [[rules/redraw.grg#put]] |

The split follows what each part of Winter is good at. Rules decide discrete facts about the world a few times a second. Rust runs continuous motion 120 times a second ([[winter:concept:fixed-step]]). To add a law, ask first: is it a *fact that changes* (a rule), or a *consequence for bodies* (Rust)? See [[activity:make-erase]].
