Notes on the model: things, how they stand to each other, and what can happen to them.

## file
at: file
kind: overview
concepts: graph-model event-node
hash: 4c1b745146fa
up: 369b28fd

The words that all four pages are told in. Nothing happens here: what happens is in [[rules/because.grg]], and who is on which page is in [[src/cases.rs]].

Three parts, in reading order:
1. **Things** ([[#thing]], [[#living]], [[#objects]], [[#page]]): people, animals and objects.
2. **How they stand to each other** ([[#ties]]): who hears what, what hangs over whom.
3. **What can happen** ([[#event]], [[#kinds]], [[#events]]): events, which are nodes too.

**The class names are used as text in Rust.** `cases.rs` asks for `"Sleeper"` or `"Heard"` by name, and an event's class name becomes the first half of its [[src/story.rs#key|key]], by which it is drawn and given words. The Rust compiler can't see a misspelt or renamed one. Some of them panic as soon as a page is told. A wrong key in [[src/sets.rs]] does worse: it is quietly 0 for ever, so the thing just never moves.

## thing
at: 3-5
sym: // What a thing's
kind: purpose invariant pitfall
concepts: attribute pulled-thread inheritance
hash: 1bda59627341
up: ad2a5f7f

`never` is the whole of "pulling a thread". It holds the class name of *one* event that doesn't happen to this thing, or `""`. [[src/story.rs#tell]] sets it before the first beat, and each rule that can be stopped tests it: `p.never != "Rang"`.

**It is text, compared with text.** The grammar can't check it: with `"Rung"` in a rule, that thread could never be stopped. The test in [[src/story.rs#tests]] would catch it, since it makes sure that a pulled event is gone.

**A thing can be kept from one event, not two.** If two events of the same thing are barred, only the first is used ([[src/story.rs#never]]). It doesn't come up today. On the last page two are barred at once on another page, but they are of different things.

## living
at: 7-17
sym: abstract node class Living
kind: purpose
concepts: inheritance
hash: d8854e743e76
up: 492ac51e

People and animals, one class for each **part to play**, not for each person. Rules name the part: `w:Walker` is whoever crosses a street under an umbrella. So page two's Miss Vance is a `Walker` and Mr. Grey a `Sleeper`, and their names are only in [[src/cases.rs#page-one]].

`Person` is used by no rule; it only groups. `Living` is used by one, [[rules/because.grg#wake]], which then has to say *which* living things it means.

## objects
at: 19-32
sym: node class Phone extends Thing;
kind: purpose
hash: 7f22f2b9b1ed
up: 764156d4

What stands about. `Heavy` and `Rope` are the most reused: a `Heavy` is the piano, the hotel's sign and the chandelier, and a `Rope` is the mover's rope and the lift's cable. That's why one event, `Dropped`, has several rules that make it ([[rules/because.grg#drop-swing-knock]], [[rules/because.grg#shot-goes-somewhere]]).

A `Chair` is also what the bookcase of page one is: `("shelf", "Chair")` in [[src/cases.rs#page-one]]. No rule minds, because the rules that burn a chair look for one with a sleeper `In` it.

## page
at: 34-37
sym: // For the last page. A page is
kind: purpose runtime
concepts: attribute
hash: bc50ec0d0809
up: b7d6e301

On the last page the "things" are the three pages before it. What the player did there comes in as three booleans on each, set by Rust from a [[src/story.rs#page|Page]] of the same three names:
- `pulled`: the thread that saves this one was pulled;
- `card`: a card was left;
- `dead`: how the page ends *now*, found by running it again ([[src/cases.rs#pages]]).

This is the only information that passes from page to page. The rules that read it are [[rules/because.grg#save-leave]] and [[rules/because.grg#die]].

## ties
at: 39-49
sym: edge class Heard;
kind: usage invariant
concepts: edge-class
hash: c01591f6c091
up: d2bb661a

How things stand to each other. These edges are there from the start and never change: only events are added. **They all have a direction, and it matters**, since the rules match them one way only:

| Edge | From | To |
|---|---|---|
| `Heard` | where the noise is | whoever hears it |
| `On` | what stands | what it stands on |
| `Over` | what falls or spills | what is below |
| `Covets` | who wants | what is wanted |
| `Crosses` | who comes along | what is in the way |
| `Feeds`, `Lights` | wire, lamp | lamp, who sees by it |
| `Bears` | the rope | what hangs from it |

`Heard` is the one people get backwards: it reads "the phone is heard by Mr. Grey". Turn an edge round and nothing complains. The rule simply never matches.

The comment on `Covets` says "what an animal goes for", but on page three it also joins the man with the knife to the Countess ([[rules/because.grg#stab]]).

## event
at: 51-53
sym: // What happens is a node too
kind: purpose rationale
concepts: event-node beat edge-class
hash: c139fbcfc955
up: 682b9612

An event is a node with one attribute, `at`: the [[concept:beat]] it happened on. An `Of` edge leads from it to the thing it happened to.

Every rule makes exactly one event with exactly one `Of` edge, and [[src/story.rs#history]] relies on both: it takes the first new event in what a rule made, and the first edge out of it. An event of two things, or a rule that makes two events, would lose one of them without a word.

## kinds
at: 55-59
sym: abstract node class Noise
kind: rationale usage
concepts: inheritance
hash: b8a21a650610
up: d9fe6aa8

What an event is *good for*. Rules match these rather than single events where the cause can be of any sort:
- `Noise` (`Rang`, `Struck`, `Popped`, `Fired`): wakes, stops, startles, makes a guard draw;
- `Spill` (`Fell`, `Struck`): soaks what is under it;
- `Loose` (`LetGo`, `Slipped`): drops what hangs from the rope;
- `Harm`: the end of somebody. It can't be pulled, and nothing more happens to them;
- `Fine`: the story's end if there was no harm.

`Harm` and `Fine` are also read by Rust, by name, to find how a story ends ([[src/story.rs#story-struct]]).

`Struck` is both a `Noise` and a `Spill` (GrGen allows several parents: [[winter:concept:inheritance]]). One event, the taxi hitting the hydrant, therefore leads to three others on the same beat: she stops, the mover jumps, the rope gets wet.

## events
at: 61-114
sym: node class Rang extends Noise;
kind: usage
concepts: event-node
ask: activity:make-small-thing
hash: fce4317e9c79
up: 88ed6263

All events, in the order of the pages. An event isn't tied to one page: `Soaked` happens to a wire on page one and to a rope on page two, and `Crushed` to Miss Vance and to the pianist.

To add one, five places must agree: a class here, a rule and its name in [[rules/because.grg#beat|Beat]]'s list, a [[src/cases.rs#line-struct|Line]] with its words, and something in [[src/sets.rs]] that draws it. [[activity:make-small-thing]] takes you through them.
