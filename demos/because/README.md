# Because

A detective comic about causes. `cargo run --release -p because` plays it, in five
minutes or so, and prints the controls.

Each page is one accident, which has just happened and stands still. Walk around in it.
Every event has its number, and red threads lead from what caused it to what came of
it. Aim at a number to see both, and pull one thread: that event never happens. What
only it led to comes undone, last first, and then the page goes on without it, which is
often no better. One small thing on each page ends it well.

|  | Keyboard and mouse | Gamepad (PlayStation / Xbox) |
|---|---|---|
| Walk, look | WASD, mouse | sticks |
| Pull, put back, skip | E or left click | square / X, cross / A, or right trigger |
| See the whole page | hold Q or right click | hold a left shoulder button |
| Begin the page again | R | options / menu |

On the last page the accident is yours, and what led to it is what you did on the
others. It can also end before it starts.

## What the engine does

- `rules/because.gm` and `rules/because.grg` are what can happen. Each rule is one kind
  of event. It matches the events it needs and adds one more, so nobody has written down
  what comes of taking something away: the rules run again on a graph where one thing
  may never do one thing.
- The threads are not drawn by hand either. The engine records what every rule matched
  and made (`engine.record`, `engine.take_history`), and `src/story.rs` reads from that
  which event came of which.
- On the last page, all four pages are run again after every pull, with the cards that
  were left. The pictures on the wall are the other three pages as they then end. They
  and the small panels are windows into a second scene.
- The ink is this game's own finish, `src/look.wgsl`. Everything on a page is drawn from
  how far each event has happened, from 0 to 1, which is why any of them can run
  backwards.

`src/cases.rs` has all pages: who is there, what is said, and where to look from. A test
in `src/story.rs` pulls every thread of every page, and checks that each story ends and
that only one thread ends it well. The tests in `src/game.rs` play the whole game.

`because run SCRIPT FOLDER` plays a script and saves its pictures; `--page 3` begins at
the third page.
