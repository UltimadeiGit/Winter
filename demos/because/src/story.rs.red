Notes on telling a story: running the rules on a new graph, and reading back what led to what.

## file
at: file
kind: overview
concepts: thread pulled-thread snapshot
hash: 8bd73381bad1

From a page of [[src/cases.rs]] to a `Story`: a list of events, each with the numbers of its causes. The rest of the game only ever sees `Story`. It never touches a graph.

1. **What comes out**: [[#key]], [[#event-struct]], [[#story-struct]].
2. **What goes in from other pages**: [[#page]].
3. **Telling** ([[#tell]]): build the graph ([[#never]]), run the rules ([[#run]]), read the record ([[#history]]).
4. **The tests** ([[#tests]]), which hold the game's design in place.

It's about the plainest use of the engine there is: one graph, one rule, 16 times, and no pictures.

## rules-path
at: 9
sym: const RULES: &str
kind: runtime pitfall
hash: 952a1dcdb77e
up: 8d1b0650

The rules are read **when the game starts**, from the folder the program was built in. So a change to a .gm or .grg file needs no rebuild, only a restart. And a copy of the .exe on another computer finds no rules.

**In a sandbox** this can fool you. All sandboxes share one build folder, and cargo may think that a new copy has been built already. The program then reads the rules of *another* copy, and your change does nothing. `node red/demos/here.js` runs the game from the folder you are in, and the checks take the same care.

`look.wgsl`, on the other hand, is built in ([[src/main.rs#config]]) and does need a rebuild.

## beats
at: 10-11
sym: const BEATS: usize = 16;
kind: invariant
hash: fba5e7a42ad2

The loop doesn't stop when nothing more happens. It always runs 16 beats. The latest event in any story of the game is on beat 10, so there is room, but nothing checks it: a rule that waits until beat 17 simply never fires. The doc comment is a promise that you have to keep ([[concept:beat]]).

## key
at: 15-16
sym: pub type Key
kind: purpose invariant pitfall
concepts: event-node
hash: 4e3b516a02d3
up: 6bb0cb6d

An event's name everywhere in Rust: its class in the rules, and the name of its thing in [[src/cases.rs#page-one]]. `("Fell", "vase")`.

- **A key can happen only once in a story**, because each rule's own `negative` forbids a second. [[src/game.rs#follow]] and `Story::find` count on that.
- **A key is the same in every story of a page**, which is how two stories are compared.
- **It's just two strings.** Misspell one in [[src/sets.rs]] and you get no error, only an amount that stays 0.

## event-struct
at: 18-23
sym: pub struct Event {
kind: invariant
concepts: thread
hash: a957ed0b7506

`causes` are places in the story's own list, not keys and not nodes. They are only good together with the story they came from: event 4 of one story isn't event 4 of the next.

"All are earlier" isn't checked. It's true because a rule can only match what is already there.

## story-struct
at: 25-48
sym: pub struct Story {
kind: runtime invariant
concepts: one-answer
hash: 5ea47c749fdb
up: d714dd27

- `harm` is the **first** harm. A story can have more: in page two with a taxi that doesn't swerve, the dog is hit and then Miss Vance is run down. The end shown is the dog.
- `fine` is the good end. The rules for it ask that there is no harm, but not that no harm comes later.
- `ends_well` asks only about harm. A story in which nothing at all happens ends well.
- `end` is therefore `None` if there is neither. [[src/game.rs#pull]] needs an end to show, and the test makes sure that every single pull has one.

## page
at: 50-56
sym: pub struct Page {
kind: purpose
hash: fe340fff3825
up: f2aac86b

What the last page has to know about another one. The three names are also attributes in [[rules/because.gm#page]], and `tell` joins them by text.

## teller
at: 58-66
sym: pub struct Teller {
kind: purpose
concepts: host-graph
hash: a1478ef9ceee
up: 496300da

The parsed and checked rules, shared by all the stories. Reading them takes about 2.5 ms, which is more than telling pages one to three (1.4 ms), so it's done once. A mistake in the rules comes out here, as an error and before any window opens.

`Arc` because each `tell` makes an `Engine` of its own ([[winter:crates/winter-graph/src/engine.rs#engine-struct]]).

## tell
at: 68-151
sym: pub fn tell(
kind: runtime subgoals
concepts: pulled-thread thread
hash: c57f96b07146

1. **Build** the page's graph from two lists, and write in what may not happen ([[#never]]).
2. **Run** 16 beats ([[#run]]).
3. **Read** the engine's record ([[#history]]).

Everything is made new each time and thrown away at the end, so nothing of one story can leak into the next. The same page with the same `never` always gives the same story, in the same order: no rule here uses chance.

It panics (`expect`) where a name in `cases.rs` isn't in the rules. That is a mistake of whoever wrote the page, not of the player.

## never
at: 75-95
sym: for &(name, class) in case.things {
kind: runtime pitfall
concepts: pulled-thread attribute
hash: ed808478b5f4
up: b36c0478

Each thing becomes a node, and its `never` is the class name of the event that is barred for *this* thing, or `""`.

`find` stops at the first hit. **Two barred events of the same thing: the second is ignored without a word.** No page does that today.

`slot` turns an attribute's name into its place in the node, which is how Rust gets at attributes ([[winter:crates/winter-graph/src/model.rs#slot]]). `pages` is empty except on the last page.

## run
at: 101-106
sym: engine.record(true);
kind: usage
concepts: recorded-causes beat
hash: 61877b32ead9
up: 229a121c

`record(true)` must come before the first beat. Without it the history is empty and the story has no events, with no error.

All 16 beats run at once. What you then see over several seconds in the game is a list being read out slowly ([[src/game.rs#tell-on]]).

## history
at: 108-150
sym: for firing in engine.take_history()
kind: runtime invariant subgoals
concepts: thread recorded-causes silent-cause
ask: activity:explain-absence
hash: 1479e31bed06
up: 4c34f1fd

Where threads come from. For each rule that was applied:

1. **What did it make?** The first new node that is an event. `Beat` is in the record too, makes none, and is skipped.
2. **What did it happen to?** The other end of the event's first edge.
3. **How is it told?** Its [[src/cases.rs#line-struct|Line]]. If there is none, it panics: "nothing says what Tipped of book is". That is the message you get after adding a rule and forgetting the words.
4. **Because of what?** Everything the rule matched that is an event already in the story. `places` holds only events, so the cat, the shelf and the vase fall out by themselves.

`places.insert` comes last, so that an event is never its own cause.

What a `negative` looked for is not in `matched`, and cannot be: it wasn't there. What a `multiple` found is, once for each ([[rules/because.grg#come-wait]]).

## tests
at: 154-216
sym: mod tests {
kind: usage invariant
concepts: one-answer
hash: 5b4e3865e54a

The most useful thing here for anyone who changes a rule. For every page it tells the first story, then pulls each event but the last in turn, and makes sure that
- the first story ends badly;
- a pulled event is really gone;
- every story has an end;
- **exactly one** pull ends well, and it's the one in `Case::answer`.

It prints every story as well. Run it with

```
cargo test -p because every_scene -- --nocapture
```

and you see the whole game as text. On the last page it assumes that all three cards were left. The second test covers the other cases: with no card at all nobody comes, and with one card, that card is an answer too.
