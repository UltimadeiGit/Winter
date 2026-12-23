Notes on the README, and the way into this game's notes.

## file
at: file
kind: overview
hash: 481e3a3e3e2b
up: d0678898

A comic for one player, about five minutes long. To play is to ask "what if this one thing hadn't happened?", and the game answers by running its rules again without it.

**Want to know how it works?** Take the path [[path:how-because-works]]. It starts with playing and ends with you changing a page. In a hurry, read these three:
1. [[rules/because.grg#ring]]: what a rule looks like here;
2. [[src/story.rs#history]]: where the red threads come from;
3. [[src/game.rs#pull]]: what happens when you pull one.

The ideas have names, used all over these notes: [[concept:event-node]], [[concept:thread]], [[concept:beat]], [[concept:pulled-thread]], [[concept:how-far]].

You can also just look: [[demo:cut-the-lamp]], [[demo:the-piano]] and [[demo:the-last-page]] play the game by script. They give away answers.

## engine
at: 22-40
sym: ## What the engine does
kind: rationale
concepts: thread pulled-thread how-far
hash: abb90fcdbe26
up: e933fb4b

What this demo is for: showing that an engine which *records what its rules did* can explain itself ([[winter:concept:recorded-causes]]). The four points each have a note:
- the rules run again: [[src/story.rs#tell]];
- the threads: [[src/story.rs#history]];
- the pictures on the wall: [[src/game.rs#pictures]];
- everything can run backwards: [[src/sets.rs#file]].

One thing it leaves out: the threads show only what was *there*. That something didn't happen can be a cause too, and has no thread ([[concept:silent-cause]]).

## scripts
at: 42-43
sym: `because run SCRIPT FOLDER`
kind: usage
concepts: scripted-play
hash: bdbe0921f51f

The way to see a change without playing. A script is a list of ticks, 120 to a second, with what is pressed ([[winter:crates/winter-app/src/script.rs#file]]):

```
410 tap pull
420 motion look 0.20416 -0.26578
430 shot 2-aim-piano.png
```

`motion look` turns by that many radians from where you look now. A tap in an opening only skips it.
