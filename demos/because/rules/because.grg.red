Notes on the rules: everything that can happen, on all four pages.

## file
at: file
kind: overview subgoals
concepts: rule condition negative event-node
hash: 2716a3f01573
up: 369b28fd

Each rule is **one way for one event to happen**. It matches what it needs, and adds one event node. None deletes or changes anything, and none says what causes what: that is read off afterwards ([[concept:thread]]).

In reading order:
1. **One beat of time** ([[#beat]]), which tries every rule there is.
2. **Page one, a room** ([[#ring]] to [[#answer]]). Read [[#ring]] slowly: nearly every rule has its shape.
3. **Page two, a street** ([[#blow-open]] to [[#walk-deaths]]).
4. **Page three, a hotel** ([[#serve-hold-pop]] to [[#ride-plunge-arrive]]).
5. **The last page** ([[#meddle-ask-print]] to [[#remain]]).

All rules are tried on all pages. There is no rule for "which page": a page without a `Phone` can't have a phone ring.

A rule isn't the same as an event. Most events have one rule, but `Dropped` has three, and `Crushed` and `Shot` have two each. They end up as the same [[src/story.rs#key|key]] and are drawn the same way.

## beat
at: 3-25
sym: // One beat of time.
kind: runtime invariant pitfall
concepts: beat exec sequence computation
ask: activity:predict-forgotten-negative
hash: c4f78759c556
up: e07ae190

`Beat` has an empty pattern, so it always applies. It moves `::now` on by one and then tries every rule, each as often as it will go: `Ring*` means "until it fails", and `;>` means "then, whatever came of it". [[src/story.rs#run]] applies `Beat` 16 times.

`::now` is kept in the graph, not in the engine ([[winter:concept:computation]]). A new graph starts at 0, so the first beat is 1.

**A rule that isn't in this list never runs.** The compiler doesn't mind a rule that nobody calls, so when a new event refuses to happen, look here first.

**Every rule must make itself impossible.** `*` has no limit. What ends it is the `negative` for the rule's own event ("it hasn't rung already"). Leave that out and the program hangs at the first match.

**The order counts only within one beat**, and then only between rules that rule each other out, because a `negative` sees what this beat has already made ([[concept:beat]]). The order of the list is also the order in which events of the same beat are numbered in the game.

## ring
at: 29-34
sym: rule Ring {
kind: usage subgoals
concepts: pattern condition negative eval pulled-thread
hash: 8d20f98a31e3
up: c8365dab

The shape of nearly every rule here:
1. **The thing** it happens to: `p:Phone`. Most rules match a cause and the ties to it as well.
2. **When, and whether it may**: `::now == 1`, and `p.never != "Rang"`.
3. **Not twice**: `negative { :Rang -:Of-> p; }`.
4. **Make the event** and note the beat.

`Ring` has no event in its pattern, so on the page nothing leads to it. The game gives such events a reason in words instead ([[src/cases.rs#line-struct]]).

The class is written twice, once as a name (`e:Rang`) and once as text (`"Rang"`), and they have to be the same.

## wake
at: 35-41
sym: rule Wake {
kind: runtime
concepts: condition inheritance
hash: 22a21a85857c

A noise wakes whoever hears it, if they are of a kind that was asleep. `typeof(l) <= Sleeper` is true if `l`'s class is `Sleeper` or one below it. The test is needed because others hear noises too: on page two `Stop` and `Startle` answer the same kind of cause for a `Walker` and a `Mover` ([[#stop-startle]]).

`Wake*` fires twice on beat 2 of page one, for Mr. Grey and for the cat. Whoever has come to harm doesn't wake.

## leap
at: 42-47
sym: rule Leap {
kind: purpose
hash: 4f585492b5e1

The cat makes for what it covets, the top of the bookcase. What matters later is that it is *gone from the top step*: [[#falls]] asks that it has not leapt.

## topple
at: 48-54
sym: // There is only room for one up there.
kind: runtime
concepts: pattern beat
ask: activity:parsons-topple
hash: 2809a1c97cf9
up: 682b9612

As long a pattern as any on this page, and a good one to read aloud: *a leap of a cat that covets something on which a vase stands*. The cat and the vase aren't joined to each other. They are joined to the same shelf, and that is what "only room for one" means here.

Only `l:Leapt` is an event, so there is one thread into "the vase fell". The cat, the shelf and the vase are matched too, but things are no causes ([[src/story.rs#history]]).

## soak-short
at: 55-66
sym: rule Soak {
kind: purpose
concepts: inheritance
ask: activity:predict-lamp
hash: 92f5d9a1fb4f

Water runs down: any `Spill` soaks whatever is `Over`-joined below it. One rule serves both the vase over the wire (page one) and the hydrant over the rope (page two).

`Short` then puts the lamp out, but only for a `Wire`. A wet `Rope` goes to [[#slip]].

## ember
at: 67-80
sym: // Someone asleep does not mind
kind: rationale invariant
concepts: silent-cause pulled-thread
hash: 9c989b69b821

What happens if nobody wakes Mr. Grey: ash in the chair on beat 5, and he burns on beat 6. In the first story he woke on beat 2, so `negative { :Woke -:Of-> p; }` keeps these two rules silent. They are the reason why pulling the very first thread, the phone, doesn't save him, and why the stranger's call was not only wicked ([[activity:investigate-last-page]]).

`::now >= 5` is a wait, not a cause. On the page the ash therefore comes from nowhere, and its reason is written by hand.

## falls
at: 81-111
sym: // Whoever is up walks to the phone
kind: runtime invariant
concepts: backup-cause silent-cause beat
ask: activity:trace-wire
hash: 58156f9846e6

Four ways to die between the chair and the phone, as a ladder. Each waits longer after he woke than the one before, and each has `negative { :Harm -:Of-> p; }`, so the first that can happen is the only one:

| Rule | Beats after waking | Needs | And needs that there is no |
|---|---|---|---|
| `Stumble` | 5 | lamp out | |
| `Trip` | 5 | | leap of the cat |
| `Shock` | 6 | wire soaked | lamp out (a fuse blew) |
| `Tread` | 7 | vase fallen | |
| [[#answer]] | 8 | | |

He wakes on beat 2, so they come on beats 7, 7, 8, 9 and 10. Remove one danger and he walks a step further, into the next. The vase is behind three of the four, which is why it is the answer.

`Shock`'s second `negative` is two edges long: *there is no lamp, fed by this wire, that has gone out*.

## answer
at: 112-118
sym: rule Answer {
kind: purpose
concepts: one-answer
hash: a38576970671
up: d714dd27

The good end: 8 beats after waking, with no harm done, he reaches the phone. It makes a `Fine` event. Every page has such a rule, always the last to come, because a story with neither `Harm` nor `Fine` would have no last picture to show ([[src/game.rs#pull]]).

## blow-open
at: 122-133
sym: rule Blow {
kind: purpose
hash: b27a550144ea

The two things page two starts from: the hat and the umbrella. Nothing joins them. The hat's thread leads through nearly the whole page and looks like the one to pull. The umbrella has a single thread, straight to the end, and is the answer.

## chase-strike
at: 134-158
sym: rule Chase {
kind: runtime
concepts: backup-cause
hash: 05f2aaafcb5a
up: d9fe6aa8

Hat, dog, taxi, hydrant: a plain chain on beats 2, 3 and 4. In the middle stands `HitDog`, for a taxi that doesn't swerve. It waits 2 beats after the dog ran, which is one more than `Swerve` needs, so it acts only when the swerve was pulled.

`Hit` is a `Harm`, although of a dog. Then the story isn't over: Miss Vance walks on and is run down as well. That is a story with **two** harms, and [[src/story.rs#story-struct]] calls the first one the end.

## stop-startle
at: 159-172
sym: rule Stop {
kind: runtime
concepts: beat
hash: daa704012f3e

The bang at the hydrant does two things on beat 5: Miss Vance stops, right under the piano, and the mover lets go of the rope. (The water, on the same beat, is [[#soak-short]].)

`Stop` also asks that she hasn't `Walked`. She walks on beat 6, one beat after she would have stopped. So a noise that came later than beat 5 would find her gone.

`Startle` happens to the *rope*, not to the man: `LetGo -:Of-> r`. That is why the rope is what gets `never` when this thread is pulled.

## slip
at: 173-179
sym: rule Slip {
kind: rationale
concepts: backup-cause
ask: activity:predict-rope
hash: 226ea0043a32

The rope runs through his hands 2 beats after it got wet, if he hasn't let go by then. In the first story he did, on the beat on which it was soaked.

The two events are both `Loose`, so [[#drop-swing-knock]] doesn't care which it was. The piano comes down two beats later, and she is still standing there.

## drop-swing-knock
at: 180-199
sym: rule Drop {
kind: runtime rationale
concepts: backup-cause
hash: c1f89928697e

- `Drop`: what hangs from a loose rope falls, on the next beat.
- `Swing`: *loose, and yet it does not fall*. If the piano is not allowed to drop (its thread was pulled), it swings, a beat later than it would have fallen.
- `Knock`: what swings knocks down the heavy thing `Beside` it, the sign.

`Knock` makes the same event as `Drop`, `Dropped`, but doesn't ask about `never`. It is made for the sign, which can only fall when the piano can't, so nobody can ever point at that fall in a first story.

## crush-dodge
at: 200-215
sym: // An umbrella keeps off the rain
kind: runtime purpose
concepts: silent-cause one-answer
hash: 79985f2b37c2
up: 37832810

The same moment with and without the umbrella: something heavy has dropped, and she stands under it. If the umbrella is open she doesn't look up and it lands on her. If it isn't, she steps aside.

`Crush` *matches* `o:Opened`, so there is a thread from the umbrella to her death. `Dodge` has a `negative` for it, so her good end shows no sign of why it went well.

All four ways for her to die have the umbrella in their pattern ([[#walk-deaths]]). That is the page's answer, and what its hint says: whatever kills her, she is holding the same thing.

`h:Heavy` is the piano or the sign: both are `Over` her ([[src/cases.rs#page-two]]).

## walk-deaths
at: 216-246
sym: rule WalkOn {
kind: runtime
concepts: beat backup-cause
hash: ef1bbeeae1ea
up: ee1dfa11

If nothing stopped her by beat 6, she walks on, and then:
- `RunOver`: the taxi, if it didn't swerve;
- `Mount`: a taxi that swerved but struck no hydrant comes up the kerb at her, whether she walked or not;
- `FallIn`: the open manhole, a beat later than the taxi would have hit her.

`WalkOn` says `::now == 6`, not `>=`. It has one chance. It comes after `Stop` in the list, and a beat later in any case.

If she has no open umbrella and nothing stops her, she walks on and nothing at all happens. That can't come of a single pull, but it does when two are pulled at once: on the last page, without the stranger's hat, her page ends with neither `Harm` nor `Fine` ([[src/cases.rs#pages]]).

## serve-hold-pop
at: 250-267
sym: rule Serve {
kind: runtime
hash: 281dfd3534cb

Page three has two beginnings as well: a bottle nobody ordered (beat 1) and a boy who holds the lift (beat 2). The cork waits two beats, so it pops on beat 3.

`Hold` and [[#ride-plunge-arrive|`Ride`]] share out the lift: held on beat 2, or else gone on beat 3.

## draw-fire-flee
at: 268-285
sym: rule Draw {
kind: runtime
hash: 37c0a028331e

The guard takes the cork for a shot, draws, and fires. The man with the knife hears *that* and runs. `Draw` answers to any `Noise` the guard hears, but `Flee` to `Fired` alone.

This is the page where a noise saves somebody: pull anything before the shot and the knife is still behind the curtain ([[#stab]]).

## shot-goes-somewhere
at: 286-305
sym: rule Part {
kind: rationale
concepts: backup-cause
hash: c479e63d1893

The bullet cuts the lift's cable, or, if that is not allowed, brings down the chandelier a beat later, on the pianist. "A bullet has to go somewhere": without `Ricochet`, pulling the cable would end well, and the page would have two answers.

`Ricochet` finds the chandelier *through* the cable: `Guard -:Beside-> Rope -:Beside-> Heavy`. `Flatten` asks for a `Player` and not a `Walker`: he never looks up, so he needs no umbrella to die.

## ride-plunge-arrive
at: 306-335
sym: rule Ride {
kind: runtime
concepts: one-answer
hash: 98f25a6eb926

- `Ride`: a lift that wasn't held goes down on beat 3.
- `Plunge`: the cable has parted, the lift was held, and she is in it. The threads come from the cable *and* the boy.
- `Arrive`: on beat 9, if it went down and nobody was harmed.

So the cable breaks on beat 6 in the good story too. She is simply out of the way by then, as her line says: "before it fell". (She is told as stepping out on beat 9, but the lift has been down since beat 3.)

## stab
at: 320-328
sym: // He waits for a quiet moment.
kind: runtime invariant
concepts: beat silent-cause
ask: activity:modify-patience
hash: 0bd3f750e5c6

The knife, on beat 8 or later, unless he has fled or she is already dead. He has fled by beat 6 in the first story, and the lift falls on beat 7.

How early could he strike without changing how the page first goes? On **beat 6**, and only because of the order of [[#beat|the list]]: `Flee*` comes before `Stab*`, so within that beat he runs before he can strike. On beat 5 he would get her. (Tried: with `>= 5` the page's test fails.)

## meddle-ask-print
at: 337-356
sym: // ---- The last page: yours
kind: purpose
hash: 909e2eba0df8
up: ee1dfa11

What the last page starts from, all on beat 1: a stranger who meddled with each page, and you, who asked why and had cards printed. `Meddle*` fires three times, once for each `Page`.

Nothing here leads *from* `Meddled` to anything: no rule matches one. Pulling it does its work in Rust, by running that page again without the stranger's part ([[src/cases.rs#pages]]).

## save-leave
at: 357-368
sym: rule Save {
kind: runtime
concepts: thread
hash: 103eb9c60a4e
up: f2aac86b

You saved somebody because you asked, and left a card because you saved them *and* had cards. Both are matched, so each `Left` has two threads.

`Asked -:Of-> :Detective; p:Page` are two separate patterns side by side. Nothing joins you to the page, so `Save*` goes through all three.

The other conditions are facts from the pages, not events: `p.pulled`, `p.card`, `!p.dead` ([[rules/because.gm#page]]). Those leave no threads.

## die
at: 369-374
sym: rule Die {
kind: runtime
hash: 506b0c87fa95
up: d9fe6aa8

If somebody's page now ends badly, they are dead again, on beat 4. This is a `Harm` of a *page*, before the shot on beat 5. The story's end is its first harm ([[src/story.rs#story-struct]]), so if you take back a rescue the game shows you that death, and not your own.

## come-wait
at: 375-390
sym: // Any one card is enough for him
kind: runtime
concepts: iterated backup-cause
hash: ecfc0dfe7e15

`multiple { l:Left -:Of-> :Page; }` matches **all** the cards there are, and needs at least one ([[winter:concept:iterated]]). So one card is enough to bring him, but every card is a cause and has its thread.

That is what makes a card a poor thread to pull while there are others: he still comes, by those that are left.

`Wait` is for when his coming is pulled: he sits across the street from beat 6 and shoots through the window.

## shoot
at: 391-404
sym: rule Shoot {
kind: rationale
hash: 0d2d795dc4f4
up: 882c8ec3

Two rules, one event. `Shoot` and `ShootUp` differ only in the cause, `Came` or `Waited`. A common parent class for the two events (as `Loose` is for the two ropes) would have made one rule of them ([[rules/because.gm#kinds]]).

Both ask that `d` has come to no harm. A page that died doesn't count as that, so he can still shoot you in a story that has already ended with somebody else's death.

## remain
at: 405-411
sym: rule Remain {
kind: runtime
concepts: one-answer
hash: a54deaadf679

The last good end: on beat 10, if there is no harm **anywhere**. The other rules say `:Harm -:Of-> p`, about one person. This `negative { :Harm; }` has no `Of`, so any harm to anyone will do.
