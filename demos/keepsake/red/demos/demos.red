Demos: three scenes from Keepsake, played by the real game from a script, with pictures. Each can be edited and run again.

## a-rock-out-of-the-globe
kind: demo
concepts: self-held-world drawn-again power-of-nine
about: [[rules/keepsake.grg#take-out]]
up: 8e3d802d

**One rock, seen in several places.** You walk to the table, put an arm into the globe, and take the rock out of it. The pictures show, in order:
1. the start. The rock stands in the gap of the hedge, in front of you and, tiny, in the globe. Behind the canal, pale and huge, is the world around yours;
2. your arm in the globe, over the rock, with a ring of dots round it. Look at the small you beside the small globe: its arm is in, too;
3. a moment after you grasped. The camera looks up, and the rock from the hedge is in the air. (The colours are out of line because the "press" has been jolted);
4. a giant hand in the sky has it. It's yours. Compare the arm in the globe;
5. the gap in the hedge is free. The last line of output says `holding Some((Rock, -1))`: it's a pebble in your hand.

**Try:** change `tap reach` at 483 to `tap act`, so that you let go instead of taking your arm out. The last picture then has the rock in mid-air under the hand, coming back down, though the output already says `holding None`: the graph is ahead of the picture ([[concept:shown-and-true]]). The line of output is explained in [[src/game.rs#describe]].

### config
```json
{
  "runner": "script",
  "ticksPerSecond": 120,
  "command": ["cargo", "run", "--release", "--quiet", "-p", "keepsake", "--", "run", "{script}", "{out}"],
  "cwd": "../.."
}
```

### script
```
10   shot 1-two-worlds.png
11   axis move -0.928 0.371    # to the table
58   axis move 0 0
69   tap reach                 # an arm into the globe
130  axis move 0.662 0.749     # the same stick now moves the hand
207  axis move 0 0
216  shot 2-a-hand-over-the-rock.png
218  tap act                   # grasp
235  shot 3-look-up.png
310  shot 4-the-hand-in-the-sky.png
483  tap reach                 # arm out
560  shot 5-a-pebble.png
561  end
```

## the-press
kind: demo
concepts: print-parts-ways glass-number four-inks
about: [[rules/keepsake.grg#print]]
up: 7da54985

**A copy of the world, and the original inside it.** It starts at chapter 3, with the canal bridged. You carry the globe to the press, pull the lever, and go into the print. The pictures:
1. the globe on the blue bed, and an empty yellow tray;
2. the press comes down, and all four inks are out of line ([[src/riso.wgsl#shifted]]);
3. two globes. The new one, in the tray, has orange trees and a pink canal: the same world with the drums swapped ([[src/shapes.rs#printed]]). It has a globe on *its* bed as well, with green trees;
4. half-way in. You keep your colours. The press has become a giant;
5. in the print. The one in teal with a pink hat is your twin, just where you stood when the lever fell. The globe behind it shows the world you came from.

**Try:** go in once more. Replace `561  end` with these five lines, and first guess what colour the trees will be where you come out:

```text
570  axis move 0.6 0.8
590  axis move 0 0
592  tap enter
780  shot 6-home.png
781  end
```

(Green. You're home, and the output says `in print 0`.)

### config
```json
{
  "runner": "script",
  "ticksPerSecond": 120,
  "command": ["cargo", "run", "--release", "--quiet", "-p", "keepsake", "--", "run", "{script}", "{out}", "--chapter", "3"],
  "cwd": "../.."
}
```

### script
```
5    tap act                   # lift the globe
10   axis move -0.8 0.6
86   axis move 0 0
90   tap act                   # put it on the blue bed
120  axis move -1 0
157  axis move 0 0
160  shot 1-before.png
161  tap act                   # pull the lever
166  shot 2-the-press-comes-down.png
260  shot 3-two-globes.png
261  axis move -0.97 -0.23
289  axis move 0 0
292  tap enter                 # into the print, in the yellow tray
400  shot 4-falling-in.png
560  shot 5-in-the-print.png
561  end
```

## lift-yourself
kind: demo
concepts: self-held-world drawn-again
about: [[rules/keepsake.grg#lift-yourself]]
up: db2d3423

**The ending.** It gives the game away, so play it first if you mean to. It starts at chapter 5, with both gates open. You step onto the exit beside your globe and reach in. The pictures:
1. you, small, on the steps of the exit in the globe, and your hand above you. The large figure in teal is your giant twin, on the big plate;
2. a mitten has you by the hat. The arm you hold down into the globe is the same arm;
3. to 5. outwards: who's holding you is you, in other inks, held by another, four times over;
6. the last one stands on a sheet of paper with the game's name on it.

The picture between 3 and 5 repeats itself at nine times the size ([[src/game.rs#outwards]]).

**Try:** stop short of the steps, with `40` instead of `64` in the second line. You feel a hand on your hat, but the rule finds no match: you're too far from the exit.

### config
```json
{
  "runner": "script",
  "ticksPerSecond": 120,
  "command": ["cargo", "run", "--release", "--quiet", "-p", "keepsake", "--", "run", "{script}", "{out}", "--chapter", "5"],
  "cwd": "../.."
}
```

### script
```
5    axis move 0.371 0.928     # onto the steps
64   axis move 0 0
70   tap reach                 # into the globe beside you
140  shot 1-there-you-are.png
145  tap act                   # pick yourself up
330  shot 2-a-hand-has-you.png
800  shot 3-so-that-was-you.png
1450 shot 4-and-who-holds-you.png
2000 shot 5-all-the-way-out.png
3300 shot 6-the-sheet.png
3301 end
```
