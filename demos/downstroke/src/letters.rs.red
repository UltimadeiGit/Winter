Notes on letters.rs: writing with the brush.

## file
at: file
kind: overview
hash: ba15228a3d9d
up: f525c587

The game's own handwriting. The engine has letters too, but only for its own lines of text at the bottom; here every word is ink on the paper, drawn with the same brush as all else ([[src/brush.rs#lines]]).

A letter is a list of strokes and a stroke a list of points: [[#letter]]. [[#write]] puts them in a row. [[src/game.rs#set]] keeps each finished line of text as a mesh, so a sentence is only written once.

## letter
at: 10-226
sym: const BOWL
kind: usage pitfall
hash: 90392f2db3c8
up: 262cfaeb

The alphabet as data. Small letters are 5 high, tall ones 9, and tails go down to about -3. The first number is the letter's width. `BOWL` is the round part that a, d and q share.

**Pitfall:** there are only small letters, the digit 2, and `, . ' /`. Anything else is left blank, with no warning. The 2 is there for "press r2" (inferred), and it's why numbers are written as words by `number` in [[src/game.rs#placed]].

## write
at: 228-252
sym: pub fn width
kind: runtime
hash: 481ac98ac79f
up: 1442504c

Letters stand 1.9 apart, sit slightly higher or lower by chance, slant to the right (`b * 0.13`), and get thinner and paler along each stroke, like a brush that runs dry.

`width` is in the letter's own units. Whoever needs it on the paper multiplies by the size: [[src/game.rs#write]] does so with the same `0.066` that the text was written with. If you change one, change the other.
