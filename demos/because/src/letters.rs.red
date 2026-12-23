Notes on the lettering: capitals drawn with a pen, as flat meshes.

## file
at: file
kind: overview
hash: ed4c1f114de7
up: 2bf27abf

No font file and no texture. Each letter is a few strokes on a grid of 4 by 6, made into a flat mesh once. After that a letter is an instance like anything else, in the scene ([[src/draw.rs#sign]]) or on the page ([[src/sheet.rs#at]]).

## pen
at: 6-58
sym: const PEN: [(char, &str); 50] = [
kind: usage pitfall
hash: 4a0874acfc2b

`"00 26 40|12 32"` is an A: from (0,0) up to (2,6), down to (4,0). Then the pen is lifted (`|`), and goes from (1,2) to (3,2). Two digits are one point, x and then y, with y going up.

- **A sign that isn't here becomes a gap**, and no error. On the page, "1 + 1 & 2" has a hole in it.
- The comma goes below the line: its `0/` is y = -1, because `/` comes just before `0` in ASCII.
- To add one, raise the 50 as well. It must be an ASCII character from space to `_`.

## letters-struct
at: 64-69
sym: pub struct Letters {
kind: invariant
hash: 3e294b98b758

A table by character code, from 32. Two meshes for each: the letter, and a fatter one to go behind it as an edge. The comment says "from space to Z", but there is room for 64, which goes on to `_`. The shapes come from [[#pen]].

## draw
at: 79-114
sym: fn draw(strokes: &str, width: f32)
kind: runtime
hash: 56e494d23ac9

Each stroke becomes a bar, and each point a slightly slanted square, which fills the corners and gives the ends their blunt look. Strokes going down are a little thicker than those going across.

The pieces overlap in one plane. That is no trouble, since they all have the same colour.

A letter's width is its rightmost point, so an I is narrow and an M wide. [[#width]] adds the gap.

## width
at: 128-137
sym: fn shape(&self, c: char)
kind: usage
hash: b66b68af9c6d
up: 027fa923

Small letters are read as capitals. Widths are in sixths of a capital's height, so `width * high / 6` is in pixels ([[src/sheet.rs#caption]]).

## wrap
at: 154-167
sym: pub fn wrap(&self, text: &str
kind: usage
hash: 7440466c4809
up: 027fa923

Fills lines word by word. A single word that is too long gets a line of its own and sticks out of its box ([[src/sheet.rs#caption]]).

## tests
at: 170-187
sym: mod tests {
kind: pitfall
hash: a949dd9b3462
up: 3e7324db

Goes through all names, intros, captions, reasons and sounds of [[src/cases.rs]]. **It doesn't look at `hint`**, nor at the words that are written straight into [[src/game.rs#walk-sheet]]. A missing sign in one of those would pass, and leave a gap on the page.
