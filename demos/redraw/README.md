# Redraw

One world drawn in ASCII, pixels and pencil at once. `cargo run --release -p redraw`
plays it, and `redraw help` lists the controls.

Each medium has its own laws, and each can only be redrawn as the one that beats it:

| Medium | Law | Is redrawn as |
|---|---|---|
| Pencil | Water is only drawn, so you can walk on it | Pixels |
| Pixels | You can jump as high as a house | ASCII |
| ASCII | A wall is only a word: walk through it, or carry it off | Pencil |

Three stars each lie behind something their own medium will not let you past. Each
gives its medium its colours back. Finding all three sets the media loose, and they
chase each other around the world for good.

- `rules/redraw.gm` and `rules/redraw.grg` are the whole of the world's behaviour.
  A thing's class is the word it is written with in ASCII, so what you read there
  is the graph itself.
- The lens copies the graph, redraws the copy by the same rules, and shows it: what
  it shows is what would happen.
- The media are part of the renderer: see `Media` and `Medium` in `winter-render`.
  Every surface names its own, so any number can share a picture.
