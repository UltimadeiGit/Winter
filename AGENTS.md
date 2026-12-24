# Working on Winter

Winter is a game engine built around graph rewriting (`crates/`), with games made with it in `demos/`. Start with [docs/making-a-game.md](docs/making-a-game.md); how the graph engine works is in [docs/graph-engine.md](docs/graph-engine.md).

Before you finish: `cargo fmt --all`, `cargo clippy --release --workspace --all-targets`, `cargo test --release --workspace`, and `node tools/red.mjs`.

## Notes: always, without being asked

The code is explained in RED (Richly Embedded Documentation): `x.rs.red` beside `x.rs` holds the notes on it. **Writing them is part of writing the code.** Whoever changes code writes the first notes on it (RED calls them *seeds*) in the same piece of work. Don't ask whether to, and don't leave them for later: you know now why you did it this way and what you tried first, and nobody can recover that from the code.

- **A new file** gets a `.red` file with an overview (`at: file`) and a note on each part that matters.
- **New code in an old file** gets notes of its own, wherever a reader would ask *why*, *when does this run*, *what must stay true* or *what will I get wrong here*.
- **Changed code**: read the notes on it, and correct what is no longer true. Notes elsewhere may say it too, so search for the names. Check the activities and demos that rest on it.
- **Removed code** takes its notes along, and the links to them.
- **An idea that comes up in several files** becomes a concept in `red/concepts.red` of the project it belongs to, and is linked from each.
- **A new demo** needs a `red.toml` (copy another demo's) and a line under `[examples]` in the root's.

Say what the code can't: reasons, order, numbers, pitfalls. Don't retell it. Mark what you infer as inferred, and check claims by running things. Link every note to at least one other. Keep long explanations out of code comments. The whole guide is `node tools/red.mjs guide author-seed`: read it before your first notes. The format is `guide FORMAT`, and what to do after a change is `guide review-change`.

Activities, demos and paths are only made when asked for. Those that exist must stay true.

```sh
node tools/red.mjs           # what is missing or out of date; CI runs this
node tools/red.mjs fix       # follow moved code, stamp new notes (never write hash: or up: by hand)
node tools/red.mjs ack KEY   # you have read this note against the new code, and it is true
```

Never `ack` a note that you haven't read.
