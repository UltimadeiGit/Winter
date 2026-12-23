A path through crease, from playing it to making a page of your own.

## how-crease-works
kind: path
concepts: scraps-and-places fold-as-rewrite turned-over fold-in-time thinking-ahead

**How crease works, and how to change it.** Three to four hours over twelve steps, the last of them as long as you like. You'll learn:
- how folding paper can be a rewrite of a graph, in which no geometry is done;
- how laws follow from each other when conclusions are worked out anew after each change;
- how a thing that happens at once in the rules is shown over a second, bending and in the right light;
- how a game can look for its own solutions, by trying the real rules on copies.

You should know how to program. If GrGen's rules are new to you, begin with redraw's path or read [[winter:concept:rule]], [[winter:concept:pattern]] and [[winter:concept:sequence]] on the way.

**Have a sheet of paper beside you.** Fold it whenever a sentence about layers or sides doesn't make sense. It settles most questions faster than the code.

Keep one question in mind for the whole path: *the far bank becomes reachable when you fold, and yet no line of code says so. Where does the way across come from?*

## step-play
kind: step
visit: [[README.md]]
demo: [[demo:first-page]]

**1. Play it.** Play the first two pages with `cargo run --release -p crease`, or watch the demo. Then read the README's laws. Which of them decides that you can cross the river? Write down a guess.

## step-paper
kind: step
visit: [[rules/crease.gm#file]]
up: 3d363885

**2. Paper and desk.** Read the model with its notes, and [[concept:scraps-and-places]]. Look at [[rules/crease.gm#at-edge]] with special care: nearly everything happens to that one edge. Which of the nodes and edges are facts, and which are conclusions?

## step-build
kind: step
visit: [[src/world.rs#new]]
up: f368ea6a

**3. Laying out a page.** See how [[src/pages.rs#pages|a page written as text]] becomes a graph. Two parts matter most: [[src/world.rs#beside]], and [[src/world.rs#across]], where all the geometry of folding is done, once. Note that nothing here says where you can walk.

## step-fold
kind: step
visit: [[rules/crease.grg#fold]]
ask: activity:trace-levels
up: 7e57f875

**4. The fold.** Read `Fold`, `Measure`, `Swing` and `Stack`, and fold your paper along. Then trace a pile by hand. The formula for the level is the one clever line in the file.

## step-may
kind: step
visit: [[src/world.rs#outcome]]
ask: activity:predict-on-you
up: f2382a7a

**5. May it fold?** Predict which creases can be folded, before you look at the answer. Then see how a fold that would leave you in the water is refused without being foreseen: [[concept:try-and-keep]].

## step-settle
kind: step
visit: [[rules/crease.grg#settle]]
ask: activity:parsons-show
up: 77c2c79b

**6. What follows.** The heart of the game, and the answer to your question. Read `Settle` from top to bottom and follow the far bank: it `Shows`, so it can `Touch`, so there is a `Way`. Put `Show` together from its lines, then do [[activity:predict-meet]] on why one step has a star.

## step-back
kind: step
visit: [[rules/crease.grg#unfold]]
ask: activity:predict-ride
demo: [[demo:the-back]]
up: 7f4bdf19

**7. The back of the paper.** Do the prediction first, and only then watch the demo. Read [[concept:turned-over]] afterwards. This is the idea that most surprises people here: the picture and the graph tell the same event in opposite ways.

## step-wholes
kind: step
visit: [[rules/crease.grg#meet]]
ask: activity:predict-seal
up: 5fcf9c73

**8. Bridges, keys and moths.** [[concept:halves-and-wholes]], then the rules from `Meet` to `Sealed`. The prediction asks what really opens the lock, which isn't what you'd think.

## step-rule
kind: step
visit: [[rules/crease.grg#take]]
ask: activity:modify-moth
up: e24c7425

**9. Change a rule.** Your first change, in a sandbox: make moths wait for you. One rule is enough. Before you press Check, predict which of the game's own tests might mind.

## step-time
kind: step
visit: [[src/sheet.rs#swing]]
ask: activity:explain-lies
up: 81d1eb03

**10. A fold takes time.** [[concept:three-positions]] and [[concept:fold-in-time]] first. Then follow one fold through [[src/game.rs#fold]], [[src/sheet.rs#swing-place]] and [[src/game.rs#land]], and explain why folding and unfolding change the world at opposite ends. If you like graphics, go on to [[concept:moving-paper]] and [[src/surface.wgsl#surface]].

## step-hint
kind: step
visit: [[src/world.rs#solve]]
ask: activity:modify-hint
up: c57b3607

**11. Thinking ahead.** Read [[concept:thinking-ahead]], `moves` and `key`. Then mend a fault that's really there: a hint that comes too late. It's a kind of fault that every game has that thinks on another thread.

## step-make
kind: step
visit: [[src/pages.rs#pages]]
ask: activity:make-page
up: e8e6e123

**12. Make a page.** Everything comes together: the maps, the laws, and the solver as your judge. Start on squared paper.

When it passes, look at the end of the game as a reward, and at how a quite different way of folding works: [[demo:last-folds]], [[src/crane.rs#file]].

Then go back to the question from the start. Can you now say, in three sentences and without looking, where the way across comes from?
