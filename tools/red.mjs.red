Notes on the program that keeps all other notes true.

## file
at: file
kind: overview
hash: 51e32a8f91d4

Runs RED over the engine and every demo, eleven projects as one. People, agents and CI all use it, so that they can't disagree about what is missing:
- `AGENTS.md` tells agents to write notes along with the code, and to run this;
- `.claude/settings.json` runs [[#hook]] when Claude Code is about to end its turn;
- `.github/workflows/red.yml` runs [[#problems]] on every push.

A place to see what good notes look like is [[crates/winter-graph/src/engine.rs#file]], and for a game [[seasons:src/world.rs#file]].

## which-repository
at: 25-26
sym: // A game in a repository of its own
kind: usage
hash: ad875c1cb7e1

A game that has moved out of `demos/` still wants the same checks, but not a copy of this program that grows apart from it. It sets `RED_PROJECT` to its own folder and imports this file from wherever it keeps Winter. It then has one project, as it has no `demos/`, and what `red.toml` says there under `[depends]` leads back here ([[#file]]).

## pinned
at: 20-23
sym: const RED = {
kind: rationale pitfall
hash: bcd57b03f58f

RED is taken at one commit, not at its newest. A change to its rules could otherwise fail CI here with nothing changed in Winter, or let through on one computer what another refuses.

**To take a newer RED**, put its commit here. It must have been pushed: CI fetches it from GitHub. Until then, `RED_DIR` runs a checkout of your own ([[#fetch]]).

The VS Code extension is a separate copy. This number doesn't change it.

## which-files
at: 29-32
sym: // What is written by hand
kind: rationale pitfall
hash: 2d26151d0f4d

`red check` only looks at the notes there are. A new file without any passes it, and that is the most likely thing to be forgotten. So files are held against these two lists as well ([[#without-notes]]).

A new kind of source file has to be added to `SOURCE`, or nobody will miss its notes.

## fetch
at: 36-53
sym: function redDir()
kind: runtime
hash: 73bc24562d17

Gets RED once, into `target/`, which git ignores and `cargo clean` empties. It is fetched into a folder with this process's number and renamed when whole, so two agents that start at once can't see half of it.

Nothing is installed: neither `red check` nor `red review` with the `claude` program needs any of RED's packages.

## without-notes
at: 67-80
sym: function filesWithoutNotes
kind: purpose
hash: faecb86bb0f6

What RED can't notice by itself: source files with no `.red` beside them, and demos with no `red.toml`, whose notes would silently count as the engine's. Files that git doesn't know yet are included, since new ones are what this is for. The files alone also go to an agent that is asked to write their first notes ([[#review]]).

## review
at: 162-165
sym: function review(args)
kind: usage rationale
hash: c2bf37e5a4b7

`red review` for all projects at once, because a note in a demo may have to follow one of the engine's. It also passes on the files that have no notes at all ([[#without-notes]]), which RED can't know about.

It is for changes by people who don't write notes. Whoever still knows why they changed the code should write the notes themselves, since the agent can only infer it. So Winter's own CI only checks; a game in its own repository ([[#which-repository]]) may want more, and RED's `docs/CI.md` has the workflow.

It ends with 1 if something is left that the agent couldn't settle.

## problems
at: 94-99
sym: // Warnings count too
kind: rationale runtime
hash: 8306cf9df214

RED treats "this file changed outside its notes" as a warning. Here it counts as a problem, because it is the only sign that a *new function* in an old file may need a note. Reading the overview and `ack`ing it is the answer if it doesn't.

All projects are checked at once, each in a process of its own.

## hook
at: 123-140
sym: // For Claude Code, when
kind: rationale runtime pitfall
hash: 67574df4a4f8

Instructions can be forgotten in long work. This can't: if notes are behind when Claude Code wants to stop, exit code 2 sends it back with the list.

**Each state is reported only once** ([[#state]]). If nothing was changed since the last report, the turn may end. So it can't go round in circles, it costs next to nothing after a turn that only answered a question, and unfinished work of the user's doesn't bring it up again and again. CI has the last word.

Any other failure, such as having no network for [[#fetch]], ends with code 1, which doesn't hold anyone up.

## state
at: 113-121
sym: // What the notes and the code are now
kind: runtime
hash: 60f2115ef9ac

The commit, and the name and time of change of everything that differs from it. The commit is in it because an agent may commit before it stops, and then nothing differs any more.
