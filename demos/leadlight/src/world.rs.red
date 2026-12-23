Notes on world.rs: the window as a graph, and ways to read it.

## file
at: file
kind: overview subgoals
concepts: window-graph winter:host-graph
hash: 7db6f3dfae44

The border between Rust and the rules. In reading order:
1. **Names**: class and attribute names looked up once ([[#names]], [[#slots]]).
2. **Reader**: small questions to ask of a graph, such as "the chips of this pane" ([[#reader]]).
3. **World**: the graph, the engine, and how the window is built ([[#new]]).
4. **Changing it**: only by [[#apply]], a rule at a time.
5. **Tests** of what must always be true of a window ([[#tests]]).

Unlike redraw, there is **no copy of the graph in Rust structs**. Flying, drawing and text all ask the graph each time. That's what allows a rule to cut the glass and nobody to be told.

The design it is built from is in [[src/picture.rs#file]].

## rules-path
at: 10-11
sym: const RULES
kind: runtime pitfall
concepts: winter:host-graph
hash: a86d66fe1f21

The rules are read from this path when the game *runs*. So you can change a rule and start the game again without building, and a mistake in them is an error at start and not when compiling.

**Pitfall:** the path is that of the source folder on the computer that built the program. A copied `.exe` still looks there. And two copies of this crate that share one cargo target folder can run each other's program, with each other's rules, as cargo doesn't notice that the path is different (seen with two sandboxes). Touch a source file to make it build again.

## kinds
at: 13-31
sym: pub enum PaneKind
kind: purpose invariant
concepts: pane-life lead-life
hash: b4db70c66698

The classes again, as Rust enums for `match`. `PaneKind` has six kinds for seven classes: `Crowned` counts as `Lit` ([[#pane-kind]]).

A new class of pane or side has to be added in the model, in the lists in [[#names]], and here. If you forget the list for panes, the game panics with "every pane is one of these". For sides it's quieter: an unknown side counts as `Lead`.

## names
at: 33-101
sym: /// The classes and attributes
kind: usage pitfall
concepts: winter:graph-model
hash: 00a7ba8a2ac0

Looks up every name once, at the start, so that a wrong name fails there and not in the middle of a game.

**Pitfall:** `within` is the edge class `In`, from chip to pane. The edge class `Within`, from shape to tier, is not in this struct.

The order in `sides` and `panes` is relied on by position: [[#pane-kind]] and `side_kind` turn an index into a kind, and [[#new]] takes `sides[3]` for `Bar` and `sides[1]` for `Lead`.

## slots
at: 54-64
sym: const SLOTS
kind: pitfall invariant
concepts: winter:attribute
hash: 2a0b7cfcf00e
up: f17a533a

One map from attribute name to slot, for **all** classes together. It can hold one slot for each name, which goes wrong when two unrelated classes use the same name:
- `hue` is in `Pane` and in `Shape`. Someone has seen to that: the shape's is stored as `"shape_hue"`.
- **`n` is in `Chip` and in `Tier`**, and the later one wins, so [[#reader|`middle`]] reads a chip's `n` with the tier's slot. It works because both happen to be third in their class, slot 2.

Tried: with one more attribute in `Part`, before the tier's `n`, the slot becomes 3. For a chip that is `size`, which isn't an `int`, so `n` reads as 0. All middles are then far off, and `cracks_run_on_and_undo_mixtures` fails with "from 766 to 766". Nothing in Rust reads the tier's `n`, so taking it out of the list would be the cure.

How slots are given out: [[winter:crates/winter-graph/src/model.rs#lay-out]].

## reader
at: 103-184
sym: /// Reads a graph by the names
kind: usage
concepts: window-graph
hash: 00cdc83d0792

A graph and its names, borrowed together, and cheap to copy. It can be made for any graph with this model, not only for the world's own.

The questions follow edges one step: `ends` (side to spots), `chips` (side to chips), `sides` (chip to sides), `pane` and `chips_of` (chip to pane and back). To get from a chip to its neighbours, chain two: for each of `sides(chip)`, the one of `chips(side)` that isn't `chip`. There is no edge for "neighbour" ([[concept:window-graph]]).

`int` and its like give 0 if a slot holds another type, with no error. That's what hides the trouble in [[#slots]].

## pane-kind
at: 186-210
sym: pub fn side_kind
kind: runtime
hash: f48014177883
up: b8b4c2d2

From class to kind by position in the lists of [[#names]]. `PaneKind::Lit` stands twice in `kinds` because `Crowned` is the seventh class.

**Asking about a pane that has been deleted panics** ("is gone"), here first of all. See [[src/game.rs#stale-ahead]] for a place where that happens.

## shape
at: 230-237
sym: /// The number of the shape
kind: runtime
concepts: night
hash: 858d208da36c

Looks along `By` **before** `Of`. A murky pane has both: its own part, and the shape whose night it is in. What you touch and what you light is the shape of the night, so `By` has to win.

A pane of the background gives `None`, as its part is a tier.

## world-struct
at: 240-249
sym: pub struct World
kind: invariant
concepts: winter:host-graph
hash: 9e2f29a53489

`shapes[k]`, `shape_nodes[k]` and the node with `number == k` are the same shape, for the whole game. No rule makes or deletes a shape or a tier, so these ids stay good. The same is true of `you`.

It is not true of panes, which come and go with every crack and melt. Don't keep the id of one from tick to tick.

## new
at: 251-394
sym: /// Builds the window, with you
kind: runtime subgoals
concepts: window-graph voronoi-pairs tiers
hash: db501e670746
up: 2127b7fc

Turns a design into a graph:
1. load the rules, seed chance with 11 and set the globals. **The same seed every time**, so a script always plays the same;
2. ask [[src/picture.rs#picture]] for the design;
3. make five tiers, of which only the first is open;
4. make the shapes, and join the eight petals in a ring ([[#petals]]);
5. make spots, then chips, each in a pane of its own;
6. make the sides, from corners that chips have in common ([[#side-nodes]]);
7. put you in the background chip nearest to `start`, and dye you.

The sums are doubled (`sum.x * 2.0`) because [[rules/leadlight.grg#middle]] counts each corner twice. The middle would be right without, but `n` would mean one thing before the first cut and another after.

The size of it: 1,273 spots, 2,038 sides and 766 chips.

## petals
at: 307-311
sym: for k in 0..8
kind: invariant
concepts: tiers
hash: 786b0599ad59
up: 1eefb3ab

Relies on the **last eight shapes being the petals, in order round the rose**. [[src/picture.rs#shapes]] adds them last, and [[src/picture.rs#shape-at]] counts from the end in the same way. Add a figure after them and the ring joins the wrong shapes.

Each pair gets an edge in both directions, for [[rules/leadlight.grg#bring]].

## side-nodes
at: 347-372
sym: for (k, &a) in cut.corners
kind: runtime invariant
concepts: window-graph tiers
hash: 0c4a1b08e15c
up: d856beae

Two chips share a side if they have the same two corner *numbers*. The key is the pair with the smaller first, as neighbours go round it in opposite directions. All of this depends on [[src/picture.rs#joined]] having given corners that nearly meet one number.

Chips of different tiers get a `Bar`, all others `Lead`. `level` counts the heart (tier 5) as 4, so there is no iron between the heart and its petals.

`order` keeps the sides in the order they were found. A `HashMap` gives another order in each run, and with it other matches, other chance and scripts that no longer fit.

## apply
at: 403-407
sym: /// Applies a rule. Says
kind: usage pitfall
concepts: winter:rule-parameters
hash: f6d747c44784
up: a25678f6

The one way the game changes the graph. `false` means that the rule found no match, which is often an answer: "these colours don't mix", "this shape wants another".

A wrong name or a wrong number of arguments is not `false` but a panic, as it can only be a mistake in the program ([[winter:crates/winter-graph/src/engine.rs#apply]]). So is an `int` where the rule counts with a `double`.

**Pitfall:** a node of the wrong class gives plain `false`. `Strike` with a `Dark` pane, or `Drop` with you in place of the pane, just finds no match (tried), so a mix-up of two nodes looks like a refusal.

## bring
at: 434-451
sym: /// Tries to give a shape
kind: usage
concepts: tiers
hash: 7a13bc79c63c
up: d1af8548

[[rules/leadlight.grg#bring]] decides. `is_beside` states the rule about petals a second time, in Rust, only so that the game can say *why* it was refused ([[src/game.rs#bring]]). If you change the one, change the other.

## tests
at: 462-545
sym: #[cfg(test)]
kind: invariant usage
concepts: window-graph
hash: e6790c50827e

`check` says what a sound window is, and is the best short description of the graph:
- every chip is in a pane;
- going round a chip, each of its spots ends exactly two of its sides, so it is closed;
- a `Weld` never has two different panes beside it;
- no pane is empty.

`cracks_run_on_and_undo_mixtures` runs it after every tick of a crack. Use it after any new rule that cuts or joins glass.
