Demos: the real game, played by script and without a window. They give away answers, so play first.

## cut-the-lamp
kind: demo
concepts: pulled-thread thread how-far
about: [[src/game.rs#pull]]
up: d714dd27

**Page one: a wrong thread, and then the right one.** Mr. Grey fell down the stairs in the dark, so you take away "the lamp went out". Now the wire is live, and he steps in the water. You put it back and take away the vase.

What to look for:
1. the page as it opens, *after* the accident;
2. the lamp's number aimed at. Thick threads run back to the phone;
3. the cut, before anything has changed;
4. what comes instead, with a cause that has no thread: "THE LAMP NEVER BLEW THE FUSE" ([[concept:silent-cause]]);
5. "PUT IT BACK": the story is still the other one;
6. all as it was, and the lamp's number is black, for "tried";
7. without the vase: "ALL IS WELL";
8. card or no card.

Change `600 tap pull` in the script to a later tick, and nothing else happens differently: the page stands still until you pull.

### config
```json
{
  "runner": "script",
  "ticksPerSecond": 120,
  "command": ["cargo", "run", "--release", "--quiet", "-p", "because", "--", "run", "{script}", "{out}", "--page", "1"],
  "cwd": "../..",
  "sandboxCommand": ["node", "red/demos/here.js", "run", "{script}", "{out}", "--page", "1"]
}
```

### script
```
560 shot 1-opening.png
570 tap pull
580 motion look 0.32829 -0.27504
590 shot 2-aim-lamp.png
600 tap pull
680 shot 3-snip.png
1200 shot 4-shocked.png
1400 shot 5-after.png
1401 tap pull
1561 motion look -0.33112 0.16482
1571 shot 6-aim-vase.png
1572 tap pull
2272 shot 7-well.png
2572 shot 8-choice.png
2573 end
```

## the-piano
kind: demo
concepts: backup-cause how-far
about: [[rules/because.grg#drop-swing-knock]]
up: 9a124997

**Page two: if the piano may not fall.** It swings instead, into the hotel's sign, and the sign falls. "NO DIFFERENCE".

Look at the fourth picture: the sign is only on its way down, but the X, "it landed on Miss Vance", is already there with its threads. She herself is hardly in the picture; the fifth shows her. Being crushed is in both stories, so it was never undone ([[src/game.rs#pull]]). The last picture holds Q, to see the whole street with its threads as they are now.

### config
```json
{
  "runner": "script",
  "ticksPerSecond": 120,
  "command": ["cargo", "run", "--release", "--quiet", "-p", "because", "--", "run", "{script}", "{out}", "--page", "2"],
  "cwd": "../..",
  "sandboxCommand": ["node", "red/demos/here.js", "run", "{script}", "{out}", "--page", "2"]
}
```

### script
```
400 shot 1-opening.png
410 tap pull
420 motion look 0.20416 -0.26578
430 shot 2-aim-piano.png
435 tap pull
809 shot 3-swings.png
1001 shot 4-sign.png
1333 shot 5-no-difference.png
1558 press back
1638 shot 6-whole-page.png
1639 release back
1699 end
```

## the-knife
kind: demo
concepts: backup-cause beat
about: [[rules/because.grg#stab]]
up: d2bb661a

**Page three: if the man with the knife never runs away.** You take away event 6, "a man with a knife heard the shot, and ran". You might expect him to use the knife. The lift is quicker.

It shows how things are before [[activity:modify-patience]]. Run it from that activity's sandbox to see your own version.

### config
```json
{
  "runner": "script",
  "ticksPerSecond": 120,
  "command": ["cargo", "run", "--release", "--quiet", "-p", "because", "--", "run", "{script}", "{out}", "--page", "3"],
  "cwd": "../..",
  "sandboxCommand": ["node", "red/demos/here.js", "run", "{script}", "{out}", "--page", "3"]
}
```

### script
```
400 shot 1-opening.png
410 tap pull
420 motion look -0.43669 -0.23808
430 shot 2-aim.png
435 tap pull
1035 shot 3-what-came-of-it.png
1040 end
```

## the-last-page
kind: demo
concepts: pulled-thread how-far
about: [[src/cases.rs#pages]]
up: ee1dfa11

**The last page: what the stranger did, taken away.** The three pictures on the wall are the other pages, run again and drawn live.

First the script takes away the stranger's call to Mr. Grey, and he is dead again: look at the left picture, where the chair burns. Why he does is [[activity:investigate-last-page]]. Then it puts that back and takes away the cards.

### config
```json
{
  "runner": "script",
  "ticksPerSecond": 120,
  "command": ["cargo", "run", "--release", "--quiet", "-p", "because", "--", "run", "{script}", "{out}", "--page", "4"],
  "cwd": "../..",
  "sandboxCommand": ["node", "red/demos/here.js", "run", "{script}", "{out}", "--page", "4"]
}
```

### script
```
500 shot 1-opening.png
510 tap pull
520 motion look 0.50398 -0.09131
540 shot 2-wall.png
550 motion look -0.31487 -0.13394
560 shot 3-aim.png
565 tap pull
1209 shot 4-dead-again.png
2065 shot 5-walk.png
2066 tap pull
2476 motion look -0.00893 0.24640
2486 shot 6-aim-cards.png
2491 tap pull
3491 shot 7-no-cards.png
4291 shot 8-end.png
4292 end
```
