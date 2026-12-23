Notes on the four pages as data: what is there, how it hangs together, and how each event is told.

## file
at: file
kind: overview
concepts: event-node
hash: 8c3b676e76cd

The script of the comic. No code to speak of, but it has to agree with three other files by name:

| Here | There |
|---|---|
| classes of things and ties, `"Sleeper"`, `"Heard"` | [[rules/because.gm]] |
| first half of a key, `"Fell"` | event classes in [[rules/because.gm]] |
| whole keys, `("Fell", "vase")`, and places | [[src/sets.rs]], which draws them |

Reading order: [[#line-struct]] and [[#case-struct]], then [[#page-one]] beside its rules, and [[#pages]] for how the last page depends on the others.

## line-struct
at: 5-18
sym: pub struct Line {
kind: purpose usage
concepts: silent-cause sheet
hash: 18a2f4591d5e
up: d6932e2b

How one event is told: a number hung in the room at `at`, a panel seen from `eye`, a caption, and a sound.

**`why` is for what no thread can show.** Three uses: an event with no cause on the page ("THIS THREAD RUNS OFF THE PAGE"), an event that needed something *not* to happen ("THE LAMP NEVER BLEW THE FUSE"), and the comment on an end. It's written by hand, and nothing compares it with the rules.

`at` is also what the panel looks at and what you aim at, so two events in the same place would be hard to tell apart. Events that can't be in one story together do share a place: all of Mr. Grey's falls end at the foot of the stairs.

Text may only have signs that [[src/letters.rs#pen]] can draw: capitals, digits and some punctuation. Any other shows as a gap.

## case-struct
at: 20-38
sym: pub struct Case {
kind: usage invariant
concepts: one-answer
hash: 44d52f15744b
up: feb3dcd3

- `answer` isn't what makes a pull right. The game looks at how the story ends ([[src/game.rs#pull]]). It is used to rerun a page for the last one ([[#pages]]), and by the test that compares it with the truth.
- **`lines` is in the order of the story**, and two things depend on it. Undoing goes through it backwards ([[src/game.rs#follow]]), and the first line must be what the stranger did ([[#pages]]).
- `card` on the last page is all zeros, since there is no card to leave there.

## line
at: 40-56
sym: const fn line(
kind: rationale
hash: 58214cbaf5c1

Only there to write a `Line` without its field names. It is `const` because `CASES` is a `static`. Mind the order of the two places: first where the event is, then where it's seen from. Swapped, they compile, and the panel looks out from inside the event ([[#line-struct]]).

## pages
at: 58-82
sym: pub fn pages(
kind: runtime invariant
concepts: pulled-thread
ask: activity:investigate-last-page
hash: 72e9383699bb

How the last page reaches into the other three. For each it asks what of it was taken back, and **tells that page again**:
- your part is there unless `("Saved", name)` or `("Asked", "you")` is pulled. Then the page's own answer is not barred;
- the stranger's part is there unless `("Meddled", name)` is pulled. Then the page's *first line* is barred.

So with `Meddled` pulled there are two barred events. For Mr. Grey: no phone call and no falling vase, and he burns in his chair. The stranger's call was what woke him.

**All the pages count as solved here**, which they must be to get this far. If you start with `--page 4` they count as solved too.

"The first line of each is what the stranger did" is a rule for whoever writes a page, kept only by the comment above `CASES`.

## page-one
at: 86-237
sym: name: "PAGE ONE: THE WRONG NUMBER",
kind: usage
concepts: host-graph edge-class
hash: 0d8d18b55c73

The best page to read against the rules. `things` are the nodes, `ties` the edges, and together they are the whole of what the rules see. Positions mean nothing to them: the vase falls because it is `On` what the cat `Covets`, not because the cat is near it.

One thing in two parts: the vase is `On` the shelf and `Over` the wire. The first tie makes it fall and the second makes it matter.

`("lamp", "Lights", "grey")` is what lets a lamp's going out hurt him. Take that tie away and he'd walk past in the dark unharmed.

Fourteen lines for eight events in the first story: the other six are what can come instead.

## page-two
at: 238-435
sym: name: "PAGE TWO: IT NEVER RAINS",
kind: usage
concepts: backup-cause
hash: 604cf06f5fc3
up: cd4d0613

The longest chain, with the most that stands ready to take over. Note that two heavy things are `Over` Miss Vance, the piano and the sign, and that they are `Beside` each other. That is all it takes for [[rules/because.grg#drop-swing-knock]].

`("hydrant", "Over", "rope")` is why the *hydrant's* water wets a rope: to the rules, spray is water from above.

## page-three
at: 436-576
sym: name: "PAGE THREE: GOING DOWN",
kind: usage
concepts: backup-cause
hash: ed2b6c5d1c7e

The page in which one kindness is the fault. The man with the knife is only a `Killer` who `Covets` the Countess, by the same tie that joins a cat to a bookcase.

He is never seen in the first story except for running away, on his number's line "A MAN WITH A KNIFE HEARD THE SHOT, AND RAN". It is the clue that the noise is needed.

## last-page
at: 577-745
sym: name: "THE LAST PAGE: YOU",
kind: usage
concepts: thread
hash: 0889fd263568

The other pages are its things, and it has no ties at all: its rules match things side by side.

Three `Meddled` lines, three `Saved` and three `Left` hang on the office wall, one of each to a picture. The words of `Saved` name the answers of the three pages again ("YOU PULLED THE VASE"), so a page with a new answer needs new words here too.
