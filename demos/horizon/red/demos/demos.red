Demos: horizon played by scripts, with no window. Each runs the real game and shows the pictures it takes.

## the-whole-story
kind: demo
concepts: scripted-play bend-map coming-apart undo-patches
about: [[src/game.rs#tick]]
up: 52dd0303

**From a quiet land to the end of the world and back.** You stand still and look up at the hole. It takes about 40 s of game time.

1. **Before**: hilltops along the bottom, and a black dot in a pale sky.
2. **4 s after waking**: the dot has become a disc with a bright ring. The far land has begun to lift, and trees lean inwards.
3. **6 s**: mountains stand up on both sides. The lamp in the hole lights the ground from above, in cream.
4. **13 s**: the bend is complete. You look *across* the ball at houses and the tops of trees hanging opposite. Up is now towards the hole, so the same tilt of your head shows other things.
5. **Straight up**: the hole, and round it an opening with sky and stars. The land doesn't close ([[README.md#closes-overhead]]).
6. **22 s**: the edge of the opening has let go. Land and trees stream towards the hole and glow.
7. **28 s**: the break is coming your way. Faces are torn from their neighbours.
8. **34 s**: you've been torn loose with your ground and are flying, some 12 m from the hole. Below is the last whole patch of land, with a house and rocks on it. A moment later you're in the hole.
9. **36 s**: TIME RUNS BACKWARDS, and fast: two seconds on, the story is already back at about 24 s. The land is putting itself together.
10. **After**: the first picture again. The two files are the same, byte for byte.

Things to try: turn your back on it with `0 motion look 3.14 0`, or stop it early with `3000 tap again`.

### config
```json
{
  "runner": "script",
  "ticksPerSecond": 120,
  "command": ["cargo", "run", "--release", "--quiet", "-p", "horizon", "--", "run", "{script}", "{out}"],
  "cwd": "../..",
  "sandboxCommand": ["node", "red/activities/checks/sandbox.js", "cargo", "run", "--release", "--quiet", "--", "run", "{script}", "{out}"]
}
```

### script
```
0    motion look 0 -0.5
2    shot 1-before.png
10   tap wake
490  shot 2-four-seconds.png
730  shot 3-six-seconds.png
1570 shot 4-bent.png
1580 motion look 0 -0.45
1600 shot 5-straight-up.png
1610 motion look 0 0.45
2650 shot 6-coming-apart.png
3370 shot 7-falling.png
4090 shot 8-the-last-of-it.png
4330 shot 9-backwards.png
4900 shot 10-as-before.png
4901 end
```

## raising-ground
kind: demo
concepts: scripted-play rest-and-now
about: [[rules/horizon.grg#heave]]
up: a1f5650a

**What one click changes.** You look slightly down at a grey slope and raise the ground three times.

1. **Before.**
2. **Raised once**: a low swelling in front of you. A house beyond it is partly hidden.
3. **Raised three times**: a ridge, with a sharp crest where the middle point went up by 3 × 1.3 m. Your own eyes are higher too, as you stand on its foot.

The line printed at the end says what the last change cost: 19 of 6,874 points and 37 normals. That is one point, its neighbours and theirs ([[activity:predict-heave]]).

Things to try: `tap dig` in place of `tap raise`, or wake the hole first ([[activity:investigate-dig]]).

### config
```json
{
  "runner": "script",
  "ticksPerSecond": 120,
  "command": ["cargo", "run", "--release", "--quiet", "-p", "horizon", "--", "run", "{script}", "{out}"],
  "cwd": "../..",
  "sandboxCommand": ["node", "red/activities/checks/sandbox.js", "cargo", "run", "--release", "--quiet", "--", "run", "{script}", "{out}"]
}
```

### script
```
0    motion look 0 0.45
30   shot 1-before.png
31   tap raise
120  shot 2-raised-once.png
121  tap raise
200  tap raise
300  shot 3-raised-three-times.png
301  end
```
