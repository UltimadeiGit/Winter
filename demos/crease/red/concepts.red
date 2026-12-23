Ideas particular to crease. General ideas about Winter and GrGen are in the engine's concepts: [[winter:red/concepts.red#host-graph]].

## scraps-and-places
kind: concept
needs: winter:concept:graph-model
up: d3d37766

**The paper is one set of nodes, the desk is another, and an edge says which piece of paper lies where.** A page of 8 × 8 squares is cut into 256 triangles, *scraps* ([[rules/crease.gm#scrap]]). The desk is cut in the same way into 2,304 *places* ([[rules/crease.gm#place]]). Each scrap is `At` one place, in some layer.

Places never move, and know their neighbours. Scraps move, and don't know theirs. So "what is next to me?" is answered by asking the *place*, and changes by itself when the paper is folded.

Example: on page 1 the scrap at square (1, 7) starts at place (1, 7). After the fold along y = 6 it lies at (1, 4), face down, with the paper of (1, 4) under it. Its neighbours are now whatever shows around (1, 4).

Compare a board game: the squares are printed on the board, and the pieces stand on them.

## fold-as-rewrite
kind: concept
needs: concept:scraps-and-places winter:concept:rule winter:concept:all-bracket
up: b72a0457

**Folding moves edges, and nothing else.** For each scrap on one side of the crease, its `At` edge is taken from its place to the place's mirror image, its side is flipped and its layer reversed ([[rules/crease.grg#swing]]). No geometry is done then. Where each place's mirror image is was worked out once, as `Across` edges, when the page was made ([[src/world.rs#across]]).

All that you'd call the game follows from it. No code says "fold along the river to cross it". The rules only say what shows, what touches and where one can walk ([[concept:settled-anew]]), and a way across is there or isn't.

What folds: the side of the crease that you are **not** on, if there is paper there and none of it would land on you ([[src/world.rs#outcome]]).

## layers
kind: concept
needs: concept:fold-as-rewrite
up: 6c1a5239

**Each scrap has a level. After a fold the pile that moved is on top, in reverse.** With the highest level so far `top`, level `l` becomes `2 top + 1 - l`. For a pile of two (0 and 1), that makes 3 and 2: what was on top is now the lowest of those that moved. Take two sheets of paper, fold them over together, and look.

Only the order counts. Levels can have gaps, and for a page seen from behind new ones go *down*, below 0. So never compare levels without `::way` ([[rules/crease.grg#globals]]), and never take level 0 for "on the desk".

The picture has its own version: each level is 0.04 of a square high, and the hinge is half a level above the top ([[src/game.rs#flap]]). Try one by hand: [[activity:trace-levels]].

## settled-anew
kind: concept
needs: concept:scraps-and-places winter:concept:sequence
up: 77c2c79b

**What can be concluded is thrown away and worked out again after every fold.** Which scraps show, which touch, which pictures are whole, where one can walk: these are edges and nodes too, but only the rules in [[rules/crease.grg#settle]] make them, in a fixed order, from where the scraps lie.

That splits the graph in two. *Facts*: `At`, `up`, `turned`, the folds. *Conclusions*: `Shows`, `Touch`, `Way`, `Whole`, `bridged`. A new law usually means one more conclusion, in the right place in the order.

It's like a spreadsheet, where you type in some cells and the rest are formulas. The price is doing it all again when little has changed, and the gain is that nothing can be out of date.

## turned-over
kind: concept
needs: concept:layers
up: 7f924b6f

**To get to the back of the paper, stand on a flap and unfold it. The world turns over, and you don't.** In the graph this is one bit, `Page.turned` ([[rules/crease.gm#page]]). The flap's scraps go back as in any unfolding, and then all is *seen* from the other side.

So four things have to be read the other way round when it is set:
- which side of a scrap is seen: `up != turned` ([[rules/crease.grg#seen]]);
- which layer is the top: the lowest number ([[rules/crease.grg#show]]);
- which way flaps swing ([[src/sheet.rs#swing]]);
- how the page is held on the desk: a matrix, outside the graph ([[src/game.rs#frame-turn]]).

Forget one in a new rule, and it works on the first page and fails on the second. Predict what moves: [[activity:predict-ride]]. See it: [[demo:the-back]].

## undo-by-record
kind: concept
needs: concept:fold-as-rewrite
up: ffa56274

**Each fold writes down what it moved, and is undone by the same laws.** A `Fold` node remembers its crease, the scraps it moved and their old levels ([[rules/crease.gm#folds]]). Unfolding sends them back across and restores the level ([[rules/crease.grg#return]]).

Keeping a snapshot from before each fold would be simpler ([[winter:concept:snapshot]]), but would bring back too much: a key you took since, and the place where you stood. Unfolding undoes the *fold*, and what you did after it stays done. Snapshots are used where all of it should go back: [[concept:try-and-keep]].

## halves-and-wholes
kind: concept
needs: concept:settled-anew
up: f5fb4923

**Two printed halves of a picture whose rims touch become the real thing.** A `Half` is part of the paper. A `Whole` is a conclusion and lasts as long as they touch ([[rules/crease.grg#meet]]).

- A **bridge** makes its eight scraps dry ([[rules/crease.grg#span]]).
- A **key** has to be fetched on foot, and opens the seal ([[rules/crease.grg#take]]).
- A **moth** flies off by itself.

A key and a moth use up their halves. A bridge doesn't, and falls apart when you unfold. If you're on it, you aren't allowed to ([[src/world.rs#keep-dry]]).

## try-and-keep
kind: concept
needs: winter:concept:snapshot
up: 9d16ea10

**To find out if something is allowed, do it on a copy and look.** Making a copy of the world took 2 to 50 microseconds in tests, against 1 to 1.5 milliseconds for a fold, so there's no need for clever rules that foresee the outcome. There are three uses, from small to large:
- a fold that would drop you in the water is made, looked at, and taken back ([[src/world.rs#keep-dry]]);
- the button first folds a copy, to know whether to start the paper moving at all ([[src/game.rs#fold]]);
- the hint makes up to 47 folds and unfolds that nobody sees, if asked at the start of page 4 ([[concept:thinking-ahead]]).

The gain is that a check can't disagree with the law, because it *is* the law.

## thinking-ahead
kind: concept
needs: concept:try-and-keep winter:concept:background-job
up: 4fccfcbd

**The hint is a search through folds that nobody has made.** Start from a copy of the world as it is. Make every possible move on copies, then every move from those, and so on, until a seal can be reached ([[src/world.rs#solve]]). Going breadth first, the first way found is a shortest one.

It stays small because most situations are the same in all that matters: same folds, same side, same piece of land ([[src/world.rs#key]]). Page 1 has 5 different ones, page 4 has 63.

One search has four uses: the hint while playing ([[src/game.rs#hint]]), making the pages in the first place, the tests that say no page can trap you ([[src/world.rs#tests]]), and the automatic player ([[src/play.rs]]).

## three-positions
kind: concept
needs: concept:scraps-and-places
up: 97e99f0e

**"Where is it?" has three answers in crease, and code is always about one of them.**

| | Moves when | Used for |
|---|---|---|
| **on the paper** (`at`, a scrap's number) | you walk | footprints, prints, where you are |
| **on the desk** (`place`, after `Lies::to`) | the paper is folded | what touches what, creases, which way to walk |
| **in the picture** (after `frame`, `shift`) | the whole page is turned or slid | drawing, the camera, the stick |

From the first to the second: the scrap's matrix `to` ([[src/world.rs#lies]]). From the second to the third: [[src/game.rs#to-desk]]. [[src/game.rs#walk]] goes through all three and back in one step.

Example: you stand on the flap of page 1 at (1.5, 4.5) on the desk. On the paper you are at (1.5, 7.5), on the back.

In the picture, y on the desk becomes -z, and height is y.

## fold-in-time
kind: concept
needs: concept:fold-as-rewrite concept:three-positions
up: c2fef999

**In the graph a fold happens at once. In the picture it takes 1.15 seconds.** Something must bridge the two, and it is a [[src/sheet.rs#swing|Swing]]: a crease, which scraps are on the flap, and an angle that changes with time.

The rule that makes it work: **while paper swings, the world is the unfolded one, and the swing adds the angle.** So a fold changes the world when it *ends*, and an unfold changes it when it *begins* ([[activity:explain-lies]]). At those moments, the picture before and after is the same, and you see no jump.

While it swings you can't walk ([[src/game.rs#doing]]).

## moving-paper
kind: concept
needs: concept:fold-in-time winter:concept:path-in-time
up: 78cbebcc

**The CPU says where each point will be in 0.12 seconds, and the GPU does the rest.** A page has about 14,000 points, too many to send again for every frame. So each gets a path: where from, where to, and its speed at both ends. The GPU works out the points in between, until the next paths come ([[src/game.rs#bake]], [[src/sheet.rs#mesh]]).

The big crane at the end is dearer still. Its next paths are worked out on another thread while the present ones are being shown ([[src/game.rs#ahead]]).

It rests on one thing: the movement is a *function of time*, which can be asked about the future ([[src/sheet.rs#swing-angle]], [[src/game.rs#stage]]). Movement that depends on what you press next couldn't be sent ahead.

## surface-numbers
kind: concept
needs: winter:concept:finish-shader
up: 9e2d19e2

**What a surface is made of travels from Rust to the shaders as a number, and nothing checks that both mean the same.** 1 front, 2 back, 3 desk, 4 plain, 5 sign, 6 label. They are written in [[src/game.rs#surface-numbers]], in [[src/surface.wgsl#kinds]], and two of them once more in [[src/finish.wgsl#finish]].

The colour of a vertex is the same kind of agreement. For 1 and 2 it isn't a colour but says how wet and how worn the paper is ([[src/sheet.rs#paper]]). To add a kind, choose a number, and then look at all three files.

## crane-from-a-square
kind: concept
needs: concept:three-positions
up: a9148bfa

**The four pages are the four quarters of one sheet, and it folds into a crane.** The creases of an origami crane divide each quarter of a square into the same five triangles. If you know where their six corners are, you know where every point of the paper is, as each lies in one triangle and moves with it ([[src/crane.rs#paper-points]]).

So folding is: move six points, in a way that keeps the triangles' sides as long as they are ([[src/crane.rs#pose-new]]).

It's a different way to fold than the rest of the game's. There the creases are few, you choose among them, and rules decide what touches. Here everything is fixed, and only the picture counts. See [[demo:last-folds]].
