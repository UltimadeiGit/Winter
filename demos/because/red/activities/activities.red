Activities for Because, roughly in the order of [[path:how-because-works]]: predict, then run, then look into it, then change it, then make something. They give away how the pages are solved.

## predict-lamp
kind: activity predict
about: [[rules/because.grg#falls]]
demo: [[demo:cut-the-lamp]]
up: 53865926

Page one. Mr. Grey fell down the stairs *in the dark*, because the lamp went out. The lamp went out because water reached its wire.

You take away "the lamp went out". Does he live? Decide before you read the rules or open the demo, and say why.

### answer
No. He steps in the water, and the wire is live: "MR. GREY STEPPED IN THE WATER. THE WIRE WAS LIVE".

The lamp's going out did two things. It made the stairs dark, and it blew the fuse. The rule `Shock` needs a wet wire and a lamp that has *not* gone out, so by keeping the lamp on you made it possible. It comes on beat 8, one later than the fall on the stairs would have.

If you said "yes", you undid what the lamp caused. The game doesn't undo anything. It runs everything again ([[concept:pulled-thread]]).

## trace-wire
kind: activity trace
about: [[rules/because.grg#falls]]
up: 53865926

Page one again, but now the wire never gets wet: `("Soaked", "wire")` is taken away. With only the rules in front of you, write down every event of this story and the beat it happens on.

Start with beat 1, "the phone rang". Go beat by beat, and ask of each rule: is what it needs there, and was it there *before* this beat?

### hints
- Two different living things hear the phone.
- For the second half you need only one number: the beat on which Mr. Grey woke. `Stumble`, `Trip`, `Shock`, `Tread` and `Answer` all count from there.

### answer
| Beat | Event |
|---|---|
| 1 | the phone rings |
| 2 | Mr. Grey wakes; the cat wakes |
| 3 | the cat leaps |
| 4 | the vase falls |
| 9 | Mr. Grey treads on the glass and falls |

On beats 5 to 8 nothing happens. He woke on beat 2, so `Stumble` and `Trip` could come on 7, but the lamp is lit and the cat has gone. `Shock` could come on 8, but the wire is dry. `Tread` comes on 2 + 7 = 9, and `Answer` would have been on 10.

## explain-absence
kind: activity explain
about: [[src/story.rs#history]]
up: 7039ef84

After you take away "Mr. Grey woke", he burns in his chair. Aim at the end and you find one cause: "THE CIGARETTE FELL IN THE CHAIR". And the cigarette has no cause at all, only the words "MR. GREY WAS STILL ASLEEP, AND STILL SMOKING".

But surely the real cause is that *nobody woke him*. Explain in two or three sentences why the game has no thread for that, and where the words come from. Then ask the tutor to check it.

### answer
A thread is made from what a rule **matched**. `Ember` asks for "no `Woke` of this person" in a `negative`, and when a `negative` succeeds it has found nothing. So there is no node to put in the engine's record, and nothing for [[src/story.rs#history]] to join a thread to.

The words are in `Line::why` in [[src/cases.rs#line-struct]], written by hand for just this case. Nothing makes sure that they are true.

A good explanation has both halves: that a thread needs something to start from, and that the sentence isn't worked out by the program. See [[concept:silent-cause]].

## parsons-topple
kind: activity parsons
about: [[rules/because.grg#topple]]
up: 5675da4f

Put these lines in order to make the rule by which the vase falls: *a cat has leapt to the thing it covets, and on that thing stands a vase*. One line doesn't belong.

### lines
```
rule Topple {
    l:Leapt -:Of-> c:Cat -:Covets-> s:Thing <-:On- v:Vase;
    if { l.at < ::now && v.never != "Fell"; }
    negative { :Fell -:Of-> v; }
    modify { e:Fell -:Of-> v; --- eval { e.at = ::now; } }
}
    if { l.at < ::now && c.never != "Fell"; }  //! distractor
```

### answer
The distractor asks the **cat** if it may not fall. It is the vase that falls, so the vase is what is told not to ([[rules/because.gm#thing]]). With the wrong line the first story is just the same, but the vase can't be stopped: pull its thread, and it falls all the same.

The `negative` may also stand before the `if`. Both only say when a match counts.

## predict-forgotten-negative
kind: activity predict
about: [[rules/because.grg#ring]]
up: e7d7546f

Suppose somebody writes `Ring` without this line:

```
negative { :Rang -:Of-> p; }
```

The line `if { ::now == 1 && … }` is still there. What happens on page one? Choose one:
1. nothing changes, since the phone only rings on beat 1 anyway;
2. the phone rings twice, and the story has two events with the same name;
3. the game never gets past the first beat;
4. the rules can't be loaded.

### hints
Look at how `Ring` is called in [[rules/because.grg#beat]].

### answer
**3.** `Beat` calls it as `Ring*`: again and again until it fails. During beat 1 `::now` stays 1, and the phone is still there, so it never fails. Each round adds another `Rang` node, so memory fills up as well.

The `negative` isn't there for tidiness. It is what ends the loop, in every rule of this file.

If you want to see it, do so in a sandbox (that of [[activity:modify-patience]] will do) and be ready to stop it: `cargo test every_scene` prints "running 1 test", and then nothing more.

## predict-rope
kind: activity predict
about: [[rules/because.grg#slip]]
up: fa40a26a

Page two. The mover jumped at the bang and let go of the rope, the piano fell, and Miss Vance was under it. You take away "he let go of the rope". Predict:
1. Does the piano still fall? Because of what?
2. If it does, is it earlier, later or at the same time?
3. When the game shows you what has changed, which events will you see undone?

Then play it: `cargo run --release -p because -- --page 2`.

### hints
For the third question: how does [[src/game.rs#pull]] decide that something is gone?

### answer
1. Yes. The water from the hydrant has soaked the rope, and it slips through his hands.
2. Later by two beats: it slips on beat 7, the piano falls on 8, and she is crushed on 9. In the first story it was 5, 6 and 7.
3. Only the one you pulled. "The piano fell" and "it landed on her" are in both stories, with the same names, so the game sees nothing to undo, even though they now happen later and for another reason. What it shows is the cut, the rope let go undone, the rope slipping, and the end: NO DIFFERENCE.

## trace-shots
kind: activity trace
about: [[src/game.rs#pull]]
demo: [[demo:cut-the-lamp]]
up: d714dd27

You take away `("Out", "lamp")` on page one. These are the two stories:

| First | Without the lamp going out |
|---|---|
| Rang, Woke, Woke, Leapt, Fell, Soaked, **Out**, Stumbled | Rang, Woke, Woke, Leapt, Fell, Soaked, Shocked |

Using [[src/game.rs#pull]], write down the list of shots: for each, the event, whether it happens or is undone, and how long it lasts. How long does it take to tell altogether?

### answer
| Shot | Event | | Seconds |
|---|---|---|---|
| 1 | Out | the cut | 1.2 |
| 2 | Stumbled | undone | 0.5 |
| 3 | Out | undone | 1.0 |
| 4 | Shocked | happens, and is the end | 3.6 |

6.3 seconds. `Shocked` is new, so it is first put on the list with 1.6 s. Then it is found to be the end, taken off again (`retain`) and put last with 3.6 s.

The pulled event is undone *after* what came of it. The picture goes back in time, so the latest must go first.

## investigate-last-page
kind: activity investigate
about: [[src/cases.rs#pages]]
demo: [[demo:the-last-page]]
up: c459ad73

On the last page a stranger is to blame for all three accidents. So take away what he did to Mr. Grey: "A STRANGER RANG MR. GREY. ON PURPOSE".

1. Play it (`--page 4`) or open the demo. What becomes of Mr. Grey?
2. Which two events of page one are barred now? Find where that is decided.
3. Which rule kills him? Why had it no chance in the first story of page one?
4. Take away the stranger's part in Miss Vance's page instead. She isn't dead. But look in the rules for what *does* happen to her on that page.

### hints
For 2: read [[src/cases.rs#pages]] with `name` = "grey". For 4: her umbrella isn't opened, and the dog has no hat to run after.

### answer
1. "MR. GREY IS DEAD AGAIN". In the left picture on the wall his chair is on fire.
2. `("Fell", "vase")`, because you saved him on page one, and `("Rang", "phone")`, the first line of his page. Both are put into `never` in [[src/cases.rs#pages]].
3. `Ember` drops the ash on beat 5 and `Burn` follows on beat 6 ([[rules/because.grg#ember]]). They need somebody who hasn't woken. In the first story the phone rang and he was up by beat 2. (On page one you can let it happen too, by pulling "the phone rang" or "Mr. Grey woke".) The stranger's call was meant to kill him, and it kept him alive.
4. She walks on, on beat 6, and that is all. The taxi doesn't swerve but can't hit her, and she doesn't fall down the manhole, since all of those rules ask for an open umbrella. The story has neither harm nor a good end. That counts as "not dead" ([[src/story.rs#story-struct]]).

## modify-patience
kind: activity modify
about: [[rules/because.grg#stab]]
demo: [[demo:the-knife]]
sandbox: yes
up: 20d41ce6

**Page three: give the man with the knife less patience.**

As it is, taking away "a man with a knife heard the shot, and ran" makes no difference. He stays behind his curtain, but the lift falls before he moves. Change the rules so that **he gets her before the lift does**, in that story only. The page must first go exactly as before, and the boy's kindness must stay its one answer.

You work in a sandbox, a copy of the game made for this activity. Predict first: how many beats can you take off, before he strikes even in the first story?

Then press **Check**, and open the demo from the sandbox to see it.

### hints
- On which beat does the lift fall? On which beat does he run?
- Two rules may both be ready on one beat, and each rules the other out. Which one gets its way? See [[concept:beat]].

### check
```
node red/activities/checks/ends.js 3 first=Plunged.countess Fled.killer=Stabbed.countess Held.lift=Arrived.countess
```

### answer
In `Stab`, `::now >= 8` becomes `::now >= 6`.

- **7 isn't enough**, though it looks as if it should be. The lift falls on beat 7, and `Plunge*` comes before `Stab*` in [[rules/because.grg#beat]]. By the time he may strike, she has already come to harm. (With 7 *and* `Stab*` moved before `Plunge*` it works too.)
- **6 works** because of the same list. He runs on beat 6 in the first story, and `Flee*` comes before `Stab*`, so `negative { :Fled … }` stops him in time.
- **5 is too early**. He strikes before the shot has scared him, and the page has another accident altogether.

Where an event's time is a number in a rule, the order of the list decides ties. That's easy to forget, and here it decides who kills her.

## make-small-thing
kind: activity make
about: [[rules/because.gm#events]]
sandbox: yes
up: 99f93a73

**Add one more small thing to a page**: an event of your own that has a cause in the first story. It mustn't change how the page ends, and the page must keep its one answer.

Ideas for page one: a book falls when the cat lands. Mr. Grey's hat rolls down after him. For page two: somebody shuts a window at the bang.

Write down before you begin which files you will touch, and in what order. Then work in the sandbox. Every step but the last can be tested without looking at a picture:
1. a class for the event, and for the thing if it's a new one ([[rules/because.gm]]);
2. a rule, **and its name in `Beat`'s list** ([[rules/because.grg#beat]]);
3. the thing, its ties, and a line with words ([[src/cases.rs#page-one]]);
4. a drawing that asks for your event ([[src/sets.rs#shown]]).

The check makes sure that some page has an event more, and that all tests pass. It can't see whether you have drawn it: for that, play the page with `node red/demos/here.js run SCRIPT FOLDER`.

### check
```
node red/activities/checks/more.js
```

### hints
- Nothing happens? Is the rule in `Beat`'s list? Are the ties the right way round ([[rules/because.gm#ties]])?
- "nothing says what … is": the event happens, and has no `Line`.
- It hangs: the rule has no `negative` for its own event.
- The test "has one small thing" fails for your page: your event can be pulled, so it needs `never`, and pulling it must not save anybody.

### answer
One that works, a book that goes when the cat lands. In because.gm:

```
node class Book extends Thing;
node class Tipped extends Event;
```

In because.grg, with `;> Tip*` after `;> Topple*` in `Beat`:

```
rule Tip {
    l:Leapt -:Of-> c:Cat -:Covets-> s:Thing <-:On- b:Book;
    if { l.at < ::now && b.never != "Tipped"; }
    negative { :Tipped -:Of-> b; }
    modify { e:Tipped -:Of-> b; --- eval { e.at = ::now; } }
}
```

In page one of cases.rs: `("book", "Book")` among the things, `("book", "On", "shelf")` among the ties, and before the line for `Soaked`:

```
line(
    ("Tipped", "book"),
    [-1.6, 1.9, -0.45],
    [1.2, 2.9, -1.4],
    "A BOOK WENT TOO",
    "",
    "FLUMP!",
),
```

In `house` in sets.rs:

```
let tipped = a("Tipped", "book");
let at = vec3(-2.12, 3.52, -0.4).lerp(vec3(-1.6, 1.56, -0.45), tipped);
let at = at.with_y(3.52 - 1.96 * tipped * tipped);
let book = Mat4::from_translation(at) * Mat4::from_rotation_z(tipped * 7.8);
d.next().cube(book, Vec3::ZERO, vec3(0.3, 0.08, 0.22), 1.0);
```

It is number 6 on the page, with a thread from the cat. Look at what you did *not* have to write: the thread, the number, the two panels, the undoing, and what happens if somebody pulls it. All of that follows from the rule and the one number that the drawing asks for.
