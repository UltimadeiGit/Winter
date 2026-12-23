Notes on game.rs: walking about, editing laws, proofs and undoing.

## file
at: file
kind: overview subgoals
concepts: game-loop fixed-step proof
hash: 39aa815f2974
up: 633a5fb6

`Bylaw` is the game as Winter sees it ([[winter:crates/winter-app/src/run.rs#game-trait]]). A tick is spent in one of two ways ([[#tick]]):
- **walking**: move ([[#walk]]), press buttons ([[#act]]), and now and then let the world take a step ([[#step]]);
- **reading a law**: change a draft and watch its proof ([[#edit]]). The real world stands still meanwhile.

The second half of the file says things ([[#story]], [[#text]]), points the camera ([[#camera]]) and hands a frame to [[src/draw.rs]] ([[#view]]). The tests at the end include a program that plays the game ([[#player]]).

If you have little time, read [[#panel]] and [[#proof-loop]].

## constants
at: 19-26
sym: const SPEED
kind: usage pitfall
concepts: reach fixed-step
hash: d217d673056d

`STEP` is 0.17 s, but steps only happen on ticks. 0.17 × 120 is 20.4, so a step comes every **21 ticks, 0.175 s** (counted). A proof runs at `PROOF_STEP`, 0.10 s, so it's a good deal faster than the world.

`REACH` (3) is how near you must be to read a block, and has nothing to do with a law's reach in the graph. `TRADE` (6.5) is how near two blocks must stand to trade pictures. Neighbouring plots are 2 apart.

[[whole.script]] was written with these values. Changing `SPEED` or `STEP` will most likely break it.

## moment
at: 28-33
sym: /// What undoing goes back to
kind: purpose
hash: 4342829d8b54
up: 3f603ffb

One entry of `history`: the world with its laws, where you stood, and how often the law had been changed. It's cheap because the graph is a snapshot ([[src/world.rs#split]]), which is how "undo, as often as you like" can have no limit.

## panel
at: 35-50
sym: /// A law being changed
kind: purpose invariant
concepts: proof laws-in-the-graph
hash: 7ce88df09e00

There are three worlds while a law is open:
- the **real** one, `Bylaw::world`, stopped;
- the **draft**: a copy in which only the laws have been changed. No step is ever taken in it;
- the **proof**: a copy of the draft that runs.

Keep the draft still. It is what becomes the world when you cut, so it must be the present with other laws, and not a piece of the future.

`at` and `held` count pictures through all the open blocks: 0 to 3 on the first, 4 to 7 on the second. `past` holds earlier drafts, for undoing inside the panel.

## bylaw-struct
at: 52-76
sym: pub struct Bylaw {
kind: purpose
concepts: blend
hash: b59369698560

What isn't in the graph: your exact position (`feet`, last tick's and this one's), the camera, and everything that is only for show.

The times (`obeyed`, `turned`, `freed`, `next`) are moments on the game's own clock, `seconds`, which adds up ticks. The two arrays start at −9, "long ago", so that nothing jumps when the game begins.

## new
at: 78-105
sym: pub fn new() -> Result
kind: runtime
hash: e6000bbf59ae
up: 91b73605

`World::new` has already let the laws act for 80 steps ([[src/world.rs#new]]), so `Shown::new` records a settled world and the first picture has nothing springing up in it.

## undo
at: 111-132
sym: fn remember(&mut self)
kind: runtime pitfall
hash: 298d9d0cc1a3

`remember` must be called *before* a change. If the change then fails, the caller has to take the moment off again, as [[#act]] does when a block can't be set down. Walking isn't remembered; you go back to where you stood when you last changed something.

**Pitfall (a fault, tried out):** `undo` always sets `freed` to `None`. If you leave the picture, start again (R) and then undo, the world that comes back is one in which you are already out: `world.is_free()` is true but `freed` is `None`. You're outside with no ending on the screen and the wrong captions. As [[#walk]] stops early for someone who is free, the ending can't come again. A second undo gets you out of it, back to before the law that freed you (tried). Keeping `freed` in [[#moment]] would cure it.

## blocks-near
at: 134-158
sym: fn blocks_near
kind: runtime subgoals
concepts: pictures-kept
hash: aba6102d9a73

Which laws you'd open, at most two, the first being the one that the buttons act on:
1. the nearest standing block within 3 of your feet;
2. then the one in your hands;
3. then any block within 6.5 of the first.

So a carried law comes before a neighbouring one, and with a law in your hands you can trade with any block you walk up to. Two laws that stand far apart can never trade unless you carry one of them. That is the reason for carrying.

The result is empty once you are free.

## may-stand
at: 160-168
sym: fn may_stand
kind: runtime invariant
concepts: protected-ground
hash: 82951bcea276

You may be on empty ground without a block, on the plot you are already on, or on no plot at all, which is how you leave.

"The plot you are already on" is a safety net that shouldn't be needed. The laws can't change that plot, so nothing can grow over you ([[concept:protected-ground]]).

## walk
at: 170-210
sym: fn walk(&mut self
kind: runtime subgoals
hash: 08fad5578eda
up: ce0102c4

1. Turn the stick by the camera's yaw. y is turned round, as north is −z in the world.
2. Try straight ahead, then further and further to either side (0.5, 1.0, 1.35 radians), slower the more it turns (`cos`). The first way in which three points, 0.42 ahead of you and to both sides, are free is taken. This is what lets you slip between trees without steering.
3. Turn the body towards the way it goes, by the shorter way round.
4. If your feet are over another plot now, tell the graph ([[rules/bylaw.grg#walk]]). If they are over none, that is the end of the game ([[rules/bylaw.grg#leave]]).

The rules never move you. They are told.

## act
at: 212-251
sym: fn act(&mut self
kind: runtime
hash: 0a28253ee8c0

The buttons while walking. `carry` sets down or lifts. `pick` and `turn` both open the panel, and `turn` has turned the law already when it opens. That first turn isn't in `past`, so undoing it closes the panel.

The panel's proof starts half a second later, to let you see the present first. `ready = false` makes a stick that is still tilted from walking wait until it's let go ([[#edit]]).

Lifting and setting down change the world at once, with no proof, and are remembered for undoing. They don't count as changes of the law.

## put
at: 253-267
sym: /// In front of you if there is room
kind: runtime
hash: d66724b97b16
up: 0ae7c191

All empty plots within 3 are tried, the one nearest to a point 2 in front of you first. `any` stops at the first that the rule accepts ([[rules/bylaw.grg#put]]). Your own plot is in the list and is refused by the rule.

## edit
at: 269-335
sym: /// Changes the draft
kind: runtime subgoals
concepts: proof pictures-kept
hash: 18fe732644d8
up: 73cca5e5

1. **Choose** a picture. A stick moves the choice once each time it's tilted past 0.6, and again only after it's been below 0.35. Up and down move by two, which goes between before and after.
2. **Pick**: the first press takes a picture, the second trades it with the one now chosen ([[src/world.rs#turn-swap]]). The same place twice puts it back.
3. **Turn** the law that the choice is on.
4. **Undo** one change of the draft, or close the panel if there are none left.
5. **Leave**: the draft is dropped.
6. **Cut**: if any law is different now, remember the present and make the draft the world. The next step waits a quarter of a second, long enough to see the print come down (`press`).

Each change compiles all the laws again, inside the tick. That is about a millisecond of the 8.3 between ticks.

A trade of two equal pictures leaves the laws the same, so cutting it does nothing and doesn't count.

## proof-loop
at: 336-355
sym: if changed || self.seconds >= panel.next
kind: runtime pitfall
concepts: proof reach
ask: activity:predict-proof
hash: 1eaf9414dc45

Runs the proof, one step each tenth of a second, over and over: it begins again after 15 steps in which nothing changed, or after 71 in all. Every change to the draft starts it afresh.

**Pitfall (a fault, tried out):** a changed law starts with a reach of 0 and grows by 2.6 a step, so in 15 steps it gets 39 away. If the first thing it could change is further off, the proof gives up before it gets there, and shows for ever that nothing happens. With the wall's law standing in row 37 and turned round (stone, nothing → you, you), the proof never got past step 15, while in the world the wall gives way at step 18. In ordinary play you're rarely so far from what a law is about.

## step
at: 359-384
sym: fn step(&mut self) {
kind: runtime
concepts: recorded-causes
hash: 11b38d0cd4d8
up: d4bf74d0

One step of the real world, and what is seen of it: blocks whose law was obeyed jump ([[src/draw.rs#blocks]]), and each plot that changed throws up three chips of wood ([[src/draw.rs#chips]]). There are never more than 700. The oldest go first.

`shown.update` finds the changes by comparing. The rules send no message, so it works for any law.

## story
at: 386-417
sym: /// What there is to say
kind: runtime pitfall
concepts: kept-twice
hash: e677adf80a98
up: 802f9665

The hint at the bottom, chosen by how far north you are and whether that row's obstacle is still there. "Still there" is a count: more than 25 plots of water in rows 26 to 30, more than 20 of fire in rows 17 to 21, more than 34 of stone or likenesses in rows 8 to 10. The numbers of the rows come from [[src/world.rs#map]] and must follow it.

The first case doesn't look at the wood but only at its law. After a fire that burned everything it still says that the wood has grown over everything but you, as the last picture of [[demo:wrong-order]] shows.

## text
at: 419-458
sym: fn text(&self)
kind: runtime
hash: 3405efedea28
up: 863a0d00

Two lines: what's going on, and what the buttons do. News from [[#act]] or [[#edit]] pushes the story aside for 4.5 seconds. With a panel open, the first line is the draft's law in words ([[src/law.rs#plain]]).

Only characters that [[src/shapes.rs#letters]] has can be shown, and all of them are capitals.

## describe
at: 460-471
sym: pub fn describe
kind: usage
hash: 10ad4d640016

What `bylaw run` prints at the end, and what failing tests show. `free` here is `freed`, not the graph's own answer. The two differ only after the fault described in [[#undo]].

## camera
at: 473-497
sym: fn camera(&self
kind: runtime
hash: 6f0de4eeef35

Follows from 13 behind you, and glides to 26 and a steeper angle when a law is open, so that more of the proof can be seen. `proof` eases between them in about a third of a second.

At the end it rises 47 above the picture and turns `up` to −X, so the long print lies on its side with north to the right. That starts 1.6 s after you leave. The clearing of the ground outside is timed separately in [[#view]].

## tick
at: 505-541
sym: fn tick(&mut self
kind: runtime subgoals
concepts: fixed-step game-loop
hash: bc6af8e3878e

First of all, looking round, which always works. Then exactly one of these:
1. **again**: remember the present, then build a new world. It can be undone, with the trouble described in [[#undo]];
2. **undo**, if no law is open;
3. **edit**, if one is. Neither you nor the world moves;
4. **walk, act, and perhaps step**.

At the end `press` fades, and `proof` moves towards its goal.

The order of 2 and 3 is what gives undo two meanings: with a panel open it's passed on to [[#edit]].

## view
at: 543-591
sym: fn view(&mut self
kind: runtime
concepts: proof blend
hash: a902bf553208
up: 228b6a23

Fills in a [[src/draw.rs#look]] for the frame. With a law open the *proof* is drawn in place of the world, by the same code. It's a `World` like any other.

There are two values called `proof`: the field, which eases, for the camera, and the one in `Look`, which is 0 or 1, for the colour of the ink. So the picture turns blue at once while the camera is still on its way.

Everything here is worked out from the state and nothing changes it, as should be: a script calls `view` only for its pictures ([[winter:concept:scripted-play]]).

## settings
at: 594-600
sym: /// Printed, rather than drawn
kind: usage
concepts: finish-shader
hash: 07c2b3ed5cdb

This is all it takes to swap the engine's ink for a woodcut: the text of [[src/print.wgsl]] as the `finish`.

## bindings
at: 602-648
sym: pub fn bindings() -> Bindings
kind: usage
hash: cd5e9a5154a6
up: a4b1f73e

Names for inputs ([[winter:crates/winter-app/src/input.rs#bindings]]). It is a plain function as well as a method of the game, so that [[src/main.rs#modes]] can check a script before there is a game. A test asserts that everything can be done with a gamepad.

`left` and `right` exist mainly for scripts and for people without a stick to hand: `tap right` moves the choice by exactly one.

## player
at: 665-745
sym: /// Plays by the real controls
kind: purpose runtime
concepts: scripted-play
hash: a96f42c61ce7

A small robot. It presses a button by playing a script of one line, and writes the line down with the tick it happened on. `go` searches breadth-first over plots for the nearest one that will do, then steers from plot to plot in stretches of at most 30 ticks.

As it goes through the real bindings and the real `tick`, what it writes down can be played back by anyone, and that is [[whole.script]].

## tests
at: 795-903
sym: #[test]
kind: usage
hash: 5201f9a58f64
up: 31b88dba

`cargo test --release -p bylaw` runs nine and leaves out two:
- `write_it_down` writes [[whole.script]] again, by [[#player]];
- `how_long_a_frame_takes` needs the GPU to itself.

The most telling are `pressing_anything_at_all_does_no_harm` (1,500 random presses, then undo until nothing is left) and `a_law_that_is_not_cut_changes_nothing`, which holds the proof to its word. What the laws themselves can do is tested in [[src/world.rs#flood-test]].
