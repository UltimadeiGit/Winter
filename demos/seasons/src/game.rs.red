Notes on game.rs: your body among the seasons, and putting the picture together.

## file
at: file
kind: overview subgoals
concepts: game-loop two-clocks look-not-graph
hash: 2c308a2aa2c4
up: 1eba8984

`Seasons` is the game as Winter sees it: it implements [[winter:crates/winter-app/src/run.rs#game-trait|Game]]. It owns your body, the camera and the latest [[src/look.rs#look-struct|Look]], and no graph. What it wants done to the world, it sends to [[src/flow.rs#file]].

What happens in a tick, 120 times a second ([[#tick]]):
1. turn the view;
2. [[#flow]]: time goes on for the world, and what floats or rises carries you along ([[#carried]]);
3. take in a new forecast if there is one;
4. [[#walk]]: gravity, jumping, sliding along the ground;
5. [[#travel]]: through folds, and out of the sky;
6. [[#act]]: buttons become rules.

Then [[#view]] makes a picture: the camera, what there is ([[#furnish]]), and the windows ([[#fold-windows]], [[#mirror-window]]).

Laws of the *world* are in [[rules/seasons.grg]]. Laws of *your body* are here: that gravity differs by season, that a fold is a way through, that the mirror bears you while you move.

## constants
at: 25-35
sym: const BODY: Capsule
kind: purpose invariant
hash: 8751e4cd6475
up: 50691be0

- `ABYSS` -22 and `SKY` 34: fall below the one and you come out at the other. `ABYSS` also stands for "no mirror", so a scripted run reports `mirror at -22.00` in summer.
- `SOLID` 9: only the ground within 9 metres of you is solid ([[#make-solid]]).
- `DEEP` 1.6: how far you sink before the mirror gives way ([[#sinking]]). At `sinking = 0.45` metres a second that's 3.6 seconds of standing still.

The body's size is written a second time, in [[src/look.rs#shapes-new]], where its mesh is made.

## tuning
at: 37-49
sym: #[derive(Deserialize)]
kind: usage
hash: f613ae18a363

Read from [[tuning.toml]] and read again when that is saved ([[winter:crates/winter-app/src/live.rs#file]]). `deny_unknown_fields` turns a misspelt name into an error. Every field here must be in the file, too.

A script's result depends on this file like on any other input.

## footing
at: 51-67
sym: /// What the player stands on.
kind: purpose
concepts: player-as-a-node
hash: d2183f876d34

What is under your feet, as found by the last `slide`. Only `Ground` is told to the world. On a clod, the mirror or in the air you're on no plot, so you strain nothing and can put nothing down ([[#near-and-spot]]).

`Clod` keeps the plant's node and not a place in a list, because the list is made anew ten times a second.

## seasons-struct
at: 69-102
sym: pub struct Seasons {
kind: purpose pitfall
concepts: two-clocks scripted-play
hash: bab03d6ab159

Three kinds of thing, in this order: the link to the world (`flow`, `look`, `progress`), the solid surroundings, and your body with the view.

- `feet` and `sea` hold two values, before and now, to blend between ([[winter:concept:blend]]). They change at different rates: `feet` 120 times a second, `sea` ten.
- `waiting` is true from asking for a tick until its `Look` has been taken in.

**`patient` promises more than it keeps.** "So that scripts always play out the same" holds for the present, which is always waited for. Of the forecasts only the *first* is ([[#tick]]). Later ones show up whenever their thread is done. The same script played twice gave the same positions and the same world, but two of its five pictures, with the mirror in them, weren't the same files. Don't compare pictures of the mirror byte for byte.

## new
at: 104-146
sym: impl Seasons {
kind: runtime
hash: 3c2cd84ee56b
up: 89eee029

`Shapes::new` is called for both scenes, in the same way, so that mesh numbers mean the same in each ([[src/look.rs#shapes]]).

It works out one look itself, to have something to show, and asks for the first tick at once. The mesh of the ground is *taken* from the look (`std::mem::take`) and given to the scene, which saves copying it. `look.ground` is empty from then on.

`outgoing(walker).next()` takes the first edge for the `Stands` edge. That's right only because you carry nothing at the start.

## catch-up
at: 169-189
sym: /// Takes in the world as it is
kind: runtime
concepts: two-clocks
hash: 1bc3a06e172e

Swaps the old look for the new one, after taking from the two together what only both can tell: how far each plant rose, what is new in the graph view, and where the mirror was and is.

Then it lifts you if the ground has come up around your feet, by up to 0.7. Without that you would be inside the ground, and the next slide would push you out in any direction.

## make-solid
at: 191-231
sym: /// Makes what is around the player
kind: runtime rationale
concepts: walker
hash: 968b51ba31fa

Throws the solid world away and builds a new one from what is within 9 metres. That happens after each tick of the world, as the ground may have changed, and after each jump to elsewhere, as there would be nothing under you. Nine metres is far more than anyone walks in a tenth of a second.

The mirror is a flat box that is always right below you ([[#carried]]). It starts far down, and is moved into place before it's needed. It's 60 metres wide, but as it follows you, that never shows.

**After changing `feet` by hand, call this.** `place` and `travel` do. The tests that set `game.feet` do too.

## flow
at: 237-260
sym: /// Lets time pass for the world
kind: runtime subgoals
concepts: two-clocks
hash: bea0c394f4a9

`progress` is the time since the last tick of the world, measured in such ticks. At 1:
1. **Take in** the look that was asked for, if it's there.
2. **Ask** for the next, saying which plot you stand on.

If the look isn't ready, `progress` goes on past 1, and everything that uses it stops at 1: the world seems to hold still for a moment, but you can go on walking. In a script it's waited for.

So what you see is always one tick old, and the next one is worked out while this one is shown.

Hurrying makes `progress` go 8 times as fast. It's the same ticks, sooner, and gives the same year ([[concept:rates-per-tick]]). At 8 ms a tick, 80 ticks a second keep one thread busy for two thirds of the time, and a second one as well.

## carried
at: 262-288
sym: let feet = self.feet();
kind: runtime
concepts: mirror
hash: 3682909f5763

Between two ticks of the world, clods rise and the mirror moves. Whatever you stand on takes you along: you're moved by just as much as it is, before you walk.

The mirror also picks you up when it rises around you, if your feet are less than 1.2 below it.

- `top - 0.5`: the box is 1 thick, so this puts its upper side at `top`.
- Once you have sunk past `DEEP`, the box goes to -44, below the abyss. That is how the mirror "lets go".
- `clamp(-0.5, 0.5)` stops a sudden change from throwing you.

## walk
at: 290-342
sym: fn walk(&mut self, tick: &Tick)
kind: runtime subgoals
concepts: walker season-by-place
hash: 6409e21d6289
up: 8afc3956

1. **Wish**: the stick, turned the way you look.
2. **Ease** the speed towards it, quickly on the ground and slowly in the air. `1 - exp(-grip × dt)` gives the same curve at any tick rate.
3. **Fall**, by a gravity mixed from the four seasons here. In spring you jump about 3.8 metres high, in autumn 1.1 (from v² / 2g with the numbers in [[tuning.toml]]).
4. **Sink**, if you stand still on the mirror ([[#sinking]]).
5. **Slide** along whatever is in the way ([[winter:crates/winter-physics/src/slide.rs#slide]]).
6. **Take out** of the speed what went into a surface, and see what you stand on: anything whose normal points up by more than 0.6.

If you touch two such things, the last one counts.

The mixture divides by the total, since the four amounts don't add up to 1 ([[rules/seasons.grg#season-fn]]).

## sinking
at: 317-324
sym: // The mirror bears whoever
kind: runtime pitfall
concepts: mirror
ask: activity:predict-still
hash: d34666bf04c5

On the mirror, below 1 metre a second you sink, and above it you come back up quickly. Elsewhere the depth wears off, *unless* it's more than `DEEP`. Then it must stay, or the mirror would catch you again on your way down.

**It stays too long.** Only falling through the abyss sets it back to 0 ([[#travel]]). If there's land under the mirror where you sink, you come to stand on that, with `sunk` still at 1.6. From then on no mirror bears you or lifts you, this winter or the next, until you happen to fall out of the world. Checked: after sinking at (16, 8.7) in winter, a player put on the open sea and kept moving fell straight through. The depth needed is over 1.6, and at year 0.97 36 plots lie that deep.

## travel
at: 344-379
sym: /// Goes through folds
kind: runtime invariant
concepts: fold
hash: ed9cc1cc249a
up: 3b78db79

**Folds**: if the middle of your body crossed an end that is at least 0.55 open, add the shift to *both* of `feet`. If only the new one moved, the picture would show you flying across the island for a frame. Speed and view stay as they are, since both ends face the same way ([[src/look.rs#fold]]).

**Out of the sky**: below the abyss you're put at 34 metres, above the same place or above the nearest land. Speed is limited to 14 so that you don't arrive like a stone, and `sunk` is cleared.

0.55 is written three times in this file, here, in [[#furnish]] and in [[#view]], and has no name. If they differed you would see yourself through a fold you can't enter.

## near-and-spot
at: 381-399
sym: /// The nearest of some things
kind: usage
hash: 4cd9a7c8ef1e

`near` finds what you'd pick up, and `spot` where you'd put something: the plot 0.9 metres in front of you, only if you stand on ground. [[#marks]] asks the same two, so a ring always shows what a button will *try*. The rule may still refuse: a plot that has a lamp already gets its ring all the same.

## act
at: 401-431
sym: fn act(&mut self, tick: &Tick)
kind: runtime usage
concepts: player-as-a-node rule-parameters
hash: f7ceeabda461
up: 511583e1

Rust chooses *what*, by distance, and the rule decides *whether* ([[rules/seasons.grg#take-and-put]]).

The answer comes later. `change` only sends an order. What you carry changes with a later look, one or two tenths of a second on. Press twice within that time and the same rule is asked for twice. For most rules the second finds no match, and nothing goes wrong. (Pick is the exception: it takes a second bulb, if that one is ripe too.) That's worth keeping when you add a rule: make it fail harmlessly.

`stir = 1` makes the mirror ripple even when the rule turns out not to match, as the game can't know yet.

For an action of your own, see [[activity:make-stitch]].

## describe
at: 433-451
sym: /// One line about how things are
kind: usage
concepts: scripted-play
hash: 98f59c318421

What a script prints at its end, and what failing tests show. The quickest way to check where a script left you. The positions of the folds are the places to aim `--at` at.

## furnish
at: 453-572
sym: /// Everything there is to see
kind: runtime subgoals
concepts: two-clocks
hash: 15eb2156d7be

Fills the scene for one picture:
1. The world: instances from the look, or dots and lines in the graph view. Floating plants are then moved down by what they haven't yet risen since the last tick.
2. You, and what you carry. Within 2 metres of an open fold you're drawn **twice**, once at each end. Otherwise half of you would vanish as you step through.
3. Lamps, nearest first, because the renderer uses at most eight.
4. Marks, motes and windows.

## marks
at: 574-609
sym: /// Rings around whatever
kind: usage
hash: 11c07f64a214

The only instruction the game gives while you play: a ring around what a button would take, or where it would try to put something. The pink ring marks a plant whose bulb you can pick, from a metre further away than other things.

## motes
at: 611-668
sym: /// Whatever is in the air
kind: runtime
concepts: season-by-place
hash: 1ff7378f8902

150 specks with nothing stored about them. Where each one is follows from its number and the time, so no list needs updating. `rem_euclid` wraps them into a box around you, so they're always where you are.

Each has a fixed random number that picks its season from the mixture here. As autumn grows, one speck after another turns from spark to leaf.

## fold-windows
at: 670-716
sym: fn windows(&mut self
kind: runtime usage
concepts: window fold
hash: acad8bd2e919
up: f689f103

Each end of a fold is a disc, showing what is at the other end. `through` moves the far place to here, by a plain shift. `clip` cuts away what is on this side of the far end, or its lamp and plants would block the view.

A scene has at most three windows ([[winter:crates/winter-render/src/scene.rs#window]]), and one is for the mirror. So only the two nearest ends can be seen through. Others are pale discs. You can still walk into them.

## mirror-window
at: 717-744
sym: // It would hide the part
kind: runtime
concepts: window mirror repeatable-future
hash: db5bac4bb29b

The mirror is one more window: `beyond: true` makes it look into the *other* scene, which the forecast fills. `through` turns that upside down about the height of the water: scale y by -1, then move up by twice the level. So you see a reflection in which the island is half a year older.

`stir` makes ripples, from 1 when you change something down to 0. A new forecast calms it to 0.4 at once, then it fades.

Until the first forecast is there, it's a plain surface.

## clod-shape
at: 758-771
sym: fn clod_shape() -> Shape {
kind: invariant
hash: 4c217e814494
up: 50691be0

The solid clod: an even eight-sided top with a point 1.3 below. The one you see is uneven by a tenth ([[src/look.rs#shapes-new]]), so here and there you stand on a little air, or not quite at the edge. Change the size in both places.

## tick
at: 778-806
sym: fn tick(&mut self, tick: &Tick)
kind: runtime
concepts: two-clocks game-loop scripted-play
hash: 699241696052

The order matters: first the world and what carries you, then your own step, then folds, and last the buttons, so they go by where you *are* now.

A new forecast is moved into the scene beyond: sky, light, lamps, instances, ground.

`self.patient && !self.future`: a script waits for the first forecast and never again. That first wait is where a script sits for some seconds at its start. What it means for pictures is under [[#seasons-struct]].

## view
at: 808-851
sym: fn view(&mut self, blend: f32)
kind: runtime subgoals
concepts: fold game-loop
hash: 81455a1b462e

1. Behind you by `camera_distance`, looking at a point above your middle.
2. Closer, if the ground is in between. Plants and clods don't count.
3. **Through a fold**, if one lies between you and the camera. You have gone through and the camera hasn't yet. It's moved to the side you came from, and sees you through the window, until it has passed as well.
4. Above the ground and above the mirror, if you are.
5. Sky, light and everything else ([[#furnish]]).

The result depends on `self` alone, and nothing here changes the game. A script calls it only when a picture is wanted.

## title
at: 853-873
sym: fn title(&self)
kind: usage
hash: 003816b5467b

The window's title is the only place where the game says which season it is: one name, or two if the second is above 0.35. In the graph view it counts nodes and edges too.

## bindings
at: 876-916
sym: pub fn bindings() -> Bindings {
kind: usage
concepts: scripted-play
hash: 6cc95ccd39af
up: 5e50625a

Names for everything you can do, each with its keys and pad buttons ([[winter:crates/winter-app/src/input.rs#bindings]]). Scripts use the names: `tap lamp`, `press hurry`, `axis move 0 1`. The text of `seasons help` lists the keys once more ([[src/main.rs#help]]).

A test fails if something can only be done with a keyboard.

## tests
at: 918-1062
sym: #[cfg(test)]
kind: usage
concepts: scripted-play rates-per-tick
hash: 8c30f3258d3c
up: d4671c32

Whole-game tests: begin somewhere in the year, put the player down, play a few lines of script, look where they are.

Most use a year of 60 seconds to save time. `floating_ground_carries_the_player` can't, and says why: in a short year, no plant grows large enough to float. That's [[concept:rates-per-tick]].

These worlds have had `leave` called, so there is no walker's edge at the start. That is why the fault in [[src/flow.rs#live]] doesn't show in them.
