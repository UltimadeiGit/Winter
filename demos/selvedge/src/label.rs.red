Notes on label.rs: words, knitted in.

## file
at: file
kind: overview
concepts: stitch-everything
hash: 6adbfe833022
up: 0bc45581

The game's messages are knitted too: every pixel of a letter is a stitch, and a label is a small cloth of them held up in front of the camera. The engine can write text on the picture itself, and this game doesn't use that, so that words are made of what the world is made of.

[[#letters]] is the font, [[#draw]] lays the stitches out. Who says what is decided in [[src/game.rs#hint]].

These stitches are only drawn. They aren't in the graph, so they are not counted among the 33,798.

## letters
at: 11-62
sym: /// Five stitches wide
kind: usage pitfall
hash: b53233e5e2fd

Each letter is seven rows from the top, five bits each, the highest bit on the left. `0x0e` is `01110`, the top of an A.

Capitals, digits and eight other signs, 44 in all, and nothing else. A character that isn't there becomes a gap, without an error ([[#tests]] looks for that). To add one, add a line and raise the `44`.

## draw
at: 71-136
sym: /// Stitches across the whole width
kind: runtime subgoals pitfall
hash: d95110524975
up: 2b3ce855

1. Work out the size in stitches: 6 for each letter with its space and 7 for the margins, 10 for each line and 5.
2. Find a spot half a metre in front of the camera, "so that nothing can come before it", and how large a stitch is there if 300 fill the width.
3. For each stitch, ask whether it is rim (red), letter (cream) or ground (navy).
4. Stop at row `made`: labels are knitted from the bottom up, 70 rows a second, and within a row from left to right ([[src/game.rs#view]]). The counter in the corner is passed 99 and so is there at once.

The camera moves, so all this is worked out afresh every frame. A long message of two lines is some 6,000 stitches.

**Pitfall:** the picture is taken to be 16 by 9. In a window of another shape the corner label is too far in, or partly outside, and lines can be cut off (worked out from the code; I have not tried it).

They are drawn with `surface = LABEL`, which exempts them from the light, the blur and the darker corners of the picture ([[src/wool.wgsl#wool]], [[src/wool.wgsl#finish]]).

## tests
at: 138-155
sym: #[cfg(test)]
kind: usage pitfall
hash: b5329aab3b34
up: fde0aeed

Reads the *source* of game.rs, takes every second piece between quotation marks as a string, and checks the letters of those that are messages: longer than 12 characters and all capitals.

**Pitfall:** what it skips. "BUTTON {found} OF 3" has small letters in its braces and so doesn't count as a message. Strings of 12 characters or fewer are passed over. The names of the patterns are in another file ([[src/world.rs#pattern]]). A sign that is only used in one of those could be missing from the font, and you'd see a gap. And the splitting goes wrong for the rest of the file if someone writes an escaped quotation mark.
