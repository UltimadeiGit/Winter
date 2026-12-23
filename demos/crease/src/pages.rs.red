Notes on crease's pages: the four puzzles, as data.

## file
at: file
kind: overview
concepts: scraps-and-places
hash: 110339949939
up: 6de6e7a2

The puzzles, and nothing but data and one way to read it ([[#ground]]). [[src/world.rs#new]] turns a [[#page-struct]] into a graph, and [[src/sheet.rs#printed]] turns the same one into ink on paper.

**Where they came from** is in the comment at the top: many were made at random, the [[src/world.rs#solve|solver]] was run on each, and tidy ones of the right difficulty were kept. The program that did it isn't in the repository, but the solver is. It still guards the pages: a test says that they take 1, 3, 3 and 6 moves, and another that you can never get stuck ([[src/world.rs#tests]]).

Coordinates: `[x, y]` counts squares, x to the right and **y away from you**, both from 0 to 7.

## picture
at: 8-13
sym: pub enum Picture
kind: invariant
hash: 37b158e4722f
up: 58939b7f

Must have the same three as `enum Picture` in [[rules/crease.gm#half]]. They are matched by hand in [[src/world.rs#halves]], as `Bridge` to `"BRIDGE"` and so on. The compiler will tell you there if you add one here. A name missing in the model is only found when a page is made.

## half-struct
at: 15-23
sym: /// Half of a picture
kind: usage invariant
concepts: halves-and-wholes
hash: 07199ff33c5d
up: 09785204

`rim` is counted as everywhere in crease: **0 up, 1 right, 2 down, 3 left**, the same as the quarters of a square ([[src/world.rs#constants]]). So `rim` is also the number of the scrap it is on.

For halves on the back, the directions are still those of the page seen *through the front*. "Right" on the back is on your left once you look at it.

## page-struct
at: 25-34
sym: is land
kind: usage pitfall
concepts: scraps-and-places
hash: 54856a0604cc
up: 0ab22f82

How to write a page:
- `front` and `back`: eight strings of eight letters, the **furthest row first**, as it looks on the screen.
- `back` isn't mirrored: letter 3 of row 2 is the other side of letter 3 of row 2.
- `creases`: `[a, b, c]` for the line `a x + b y = c`. `[0, 1, 6]` is the line y = 6, and `[1, 1, 6]` the diagonal x + y = 6.
- `start`: a square, which must be land.

**Pitfalls, none of which is checked:**
- Creases must run along the grid or along diagonals of squares, or triangles would be cut in two ([[rules/crease.gm#place]]).
- A hole must be `o` on both sides. Most code asks only the front whether there is paper.
- A half picture can't be in a hole. That one does panic ([[src/world.rs#halves]]).

## ground
at: 36-41
sym: pub fn ground
kind: runtime pitfall
hash: 0aeea1fff016
up: d872211b

Turns the rows round: `y = 7` is the first string. In [[#pages]], page 1's `S` stands in the *seventh* string, so its crane is at y = 1, near you.

It answers for a side of the *paper*. Which side you see is another question ([[src/world.rs#sees]]).

## pages
at: 52-115
sym: pub static PAGES
kind: runtime
concepts: halves-and-wholes turned-over
ask: activity:make-page
hash: 06eba4e3ed30
up: 1e6078d0

What each page teaches, and its shortest solution (found by running [[src/world.rs#solve]]):

| Page | New idea | Moves |
|---|---|---|
| 1 | the back can be dry where the front is wet | fold |
| 2 | the crane is on the back: ride a flap | fold, unfold (riding), fold |
| 3 | half a bridge and half a bridge | fold, unfold (riding), fold |
| 4 | the crane is locked in: make a key first | fold three times, unfold three times |

Page 4 has 63 different situations to be in, where page 1 has 5.

The order of the pages is also where each lies in the big sheet at the end ([[src/game.rs#corners]]) and which pattern it is printed with ([[src/surface.wgsl#patterns]]). Swapping two pages here gives each the other's colours.

Texts in [[src/game.rs#open]] and [[src/game.rs#land]] go by page number too, and explain what is new on each.
