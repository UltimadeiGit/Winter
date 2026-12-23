Ideas particular to Leadlight. General ideas about Winter and its rules are in the engine's concepts: [[winter:red/concepts.red#host-graph]].

## window-graph
kind: concept rationale
needs: winter:concept:host-graph winter:concept:graph-model
up: 2e54b7fe

**The shape of the window is a graph, and there is no other copy of it.** Corners (`Spot`), the lines between them (`Side`), pieces of glass (`Chip`) and pieces of one colour (`Pane`) are nodes:

```text
Spot <-End- Side -Rim-> Chip -In-> Pane -Of-> Shape or Tier
```

A side has two spots and at most two chips. So everything about where things are can be asked by following edges:
- the neighbours of a chip: over each of its sides, the other chip;
- the outer edge of the window: sides with one chip;
- the corners of a chip: the ends of its sides.

Nothing says "these two are neighbours" outright, and so nothing can be wrong about it after a cut. A crack makes a few nodes and moves a few edges, and flying ([[src/game.rs#walls]]), light ([[rules/leadlight.grg#catch]]) and drawing ([[src/glaze.rs#make]]) are right at once, as they all ask the same graph.

The usual way in a game would be arrays of polygons with lists of neighbours to repair. If you know computational geometry: this is a half-edge mesh with the bookkeeping left out. What a sound window is, is written down as a test: [[src/world.rs#tests]].

## colour-bits
kind: concept
up: 030cfb98

**A colour is three bits: red 1, yellow 2, blue 4.** Mixing keeps every bit that either colour has:

| | bits | |
|---|---|---|
| orange | 1 + 2 | 3 |
| violet | 1 + 4 | 5 |
| green | 2 + 4 | 6 |
| clear | none | 0 |
| no light at all | 1 + 2 + 4 | 7, never allowed |

Three things follow:
- you can add colours by melting, but **never take one away** by melting. For that you crack the glass, which gives each half one of the two bits ([[rules/leadlight.grg#unmix]]), or let it fall and start from 0 ([[rules/leadlight.grg#drop]]);
- two mixtures never go together unless they are the same, as two different ones always have all three bits between them;
- 8 stands for "any colour" in what a shape wants, and is not a colour.

The rules work it out with division, as `mixed` ([[rules/leadlight.grg#mixed]]), and Rust with `|`. Fill in the table yourself: [[activity:trace-mixed]].

## lead-life
kind: concept
needs: winter:concept:retype
up: 786bce05

**What is between two chips is a state, and the state is the class of the `Side`.**

```text
Bar --(part opens)--> Hot (80) --\
          crack ----> Hot (36) ----> Lead --(melt)--> Drip (14) --> Weld
                                      ^                              |
                                      +------ Hot <----(crack)-------+
```

The numbers are rule ticks, 30 to a second. The node stays the same throughout, with its spots and chips ([[winter:concept:retype]]).

You can pass where there is no set lead: `Hot`, `Drip`, `Weld` ([[src/game.rs#across]]). The moment in which new lead is still hot is the heart of the game's one difficult move, choosing a side after a crack. A crack through glass that was welded turns the `Weld` into `Hot` again ([[rules/leadlight.grg#border]]).

## pane-life
kind: concept
needs: winter:concept:retype
up: 8304e2df

**What a pane is just now is its class**, and rules change it in place:

| class | what it is | becomes |
|---|---|---|
| `Shut` | background of a part not open yet | `Loose`, when the part opens |
| `Loose` | yours to melt and crack | `Gap`, `Murk` |
| `Gap` | fallen out | `Loose`, after 14 seconds or when you melt from it |
| `Murk` | taken by night | `Loose`, when freed |
| `Dark` | part of a figure, waiting | `Lit` |
| `Lit` | finished: open to every colour, and can't be changed by you | |
| `Crowned` | reached by the last light | |

At the very end every one of them becomes `Crowned` ([[rules/leadlight.grg#crown]]).

Classes instead of a `state` attribute let a pattern say `q:Dark` and search only dark panes. `Gap extends Loose` means that whatever takes loose glass takes gaps too ([[rules/leadlight.gm#panes]]).

## crack-line
kind: concept
needs: concept:window-graph
up: d585a476

**A cut is a point and a direction, and every spot is left of the line, right of it, or on it.** `off` gives the distance to the right ([[rules/leadlight.grg#off-along]]). Anything within **0.14** counts as *on* the line.

That margin does two things. Without it a cut close to a corner would leave a sliver too thin to see or fly in. And since a new spot is on the line, the rules that look for "one end left, one end right" don't find it again, so they stop by themselves.

Because the line goes through a spot nearby and not through the exact place, a crack is a little crooked, as the glass allows.

The left part stays the old pane, and the right becomes a new one ([[rules/leadlight.grg#crack]]). The same rule serves you ([[rules/leadlight.grg#strike]]) and the light, which cuts finished glass finer for decoration ([[rules/leadlight.grg#adorn]]).

## spark-wave
kind: concept
needs: concept:window-graph winter:concept:all-bracket
up: eab4b536

**Light spreads from the panes it has just reached, and only from those.** A `Spark` marks one. After 3 ticks it passes light to the neighbours, each with a new spark of its own, and goes out.

Compare the plain way, "a dark pane next to a lit one becomes lit". It would be tried for every lit pane for ever, and with `*` it would fill a whole figure in a single tick. Sparks give:
- **a speed**: one pane every 0.1 seconds;
- **a cost** that follows the edge of the wave and not the size of the window;
- **an end**: when the last spark has nowhere to go.

Four rules spread this way, each through its own kind of pane: [[rules/leadlight.grg#catch]], [[rules/leadlight.grg#lift]], [[rules/leadlight.grg#dawn]] and [[rules/leadlight.grg#crown]]. What a wave can't get to is changed after a time ([[rules/leadlight.grg#late]]).

## tiers
kind: concept
up: 148d806f

**The window opens in five parts, from the bottom up**, and each needs every shape of the one before:

| tier | | shapes |
|---|---|---|
| 1 | sea, open from the start | whale, weed, coral |
| 2 | hills | tree, house, boat |
| 3 | sky | comet, cloud, moon |
| 4 | rose | eight petals, any colour, no two neighbours alike |
| 5 | heart | one, any colour: you |

A closed tier's glass is `Shut` and iron bars run along its edge. When the last shape of a tier is lit, `Bring` finds the tier finished and opens the next: the bars glow, and light comes in along them ([[rules/leadlight.grg#unbar]]).

Tier 5 has no bars and no background of its own. The heart opens with the last petal and lies in the middle of finished glass.

## night
kind: concept
needs: concept:pane-life concept:tiers
up: a15392fd

**A dark shape slowly takes the loose glass around it.** The pane becomes `Murk`, which you can't enter, with a `By` edge that says whose night it is ([[rules/leadlight.grg#seep]]).

It presses you a little and can't beat you:
- it starts 5 seconds after a part opens, and each shape tries once every 1.7 seconds. The first pane takes luck in 15 tries of 100, and later ones, next to murk that is there, in about 40 ([[rules/leadlight.grg#leak]]);
- a shape takes at most 14 panes, and never the one you are in;
- any colour burns one pane free, and the colour the shape waits for lights the shape from there ([[src/game.rs#fly]]).

The last point means that murk also brings the shape *nearer*: touching its night counts as touching the shape.

A quick player may never see any. In the recorded game, looked at every 50 ticks, there was none.

## place-patch
kind: concept
needs: winter:concept:changes-since
up: 831f76ef

**Everything that is drawn has a fixed place in the mesh, so a change is a small patch.** The unit is the side. Side number k has corners 6k to 6k + 5 of the glass mesh, and its own piece of the lead mesh. When it changes, those are written again and sent, and nothing else is.

It takes two questions:
1. *What changed in the graph?* The engine answers that ([[winter:concept:changes-since]]).
2. *What was drawn from it?* That is the game's own knowledge: a chip's sides, a pane's chips' sides ([[src/glaze.rs#update]]).

The second is where such code goes wrong. If the drawing starts to depend on something that isn't on the list, it shows old glass.

The price is room that stays empty: a weld has a place for lead that is never seen.

## voronoi-pairs
kind: concept
up: 057af53f

**Scatter points, and give each the part of the window that is nearer to it than to any other point.** Those parts are the cells of a *Voronoi diagram*: convex, fitting together with no gaps, and about as irregular as cut glass.

The trick here is how it follows a drawing. The border between two cells runs exactly halfway between their points. So along each outline points are put **in pairs**, one inside and one outside at the same distance, and the border between them *is* the outline ([[src/picture.rs#middles]]).

Worked example: points at (0, 0.33) and (0, -0.33) have their border on y = 0. A row of such pairs along y = 0 draws that line, whatever else is around.

Each cell is found by cutting the whole window by one line after another ([[src/picture.rs#nearer]]), and then their corners are joined up ([[src/picture.rs#joined]]).

## light-on-screen
kind: concept
needs: winter:concept:finish-shader
up: b6713c62

**To know what light falls on something, the shader looks at the window as it is on the screen.** From a place in the room it goes back along the sun to where the light came in, works out which pixel shows that bit of window, and reads its colour ([[src/finish.wgsl#stone-kinds]]). Beams, columns and the reflection in the floor are made this way.

So nothing has to know how the glass is cut. A new crack changes the picture, and the beams with it.

The rest is limits:
- glass that isn't in the picture gives no light ([[src/finish.wgsl#through]]);
- all else has to be black in the flat colours, or it would shine;
- the camera has to be known to the shader exactly ([[src/finish.wgsl#look]]).

The pool on the floor needs none of it. It is the mesh of the window again, laid flat ([[src/game.rs#draw]]).
