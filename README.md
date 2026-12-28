# Winter

[![CI](https://github.com/UltimadeiGit/Winter/actions/workflows/ci.yml/badge.svg)](https://github.com/UltimadeiGit/Winter/actions/workflows/ci.yml)
[![RED notes](https://github.com/UltimadeiGit/Winter/actions/workflows/red.yml/badge.svg)](https://github.com/UltimadeiGit/Winter/actions/workflows/red.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

**A game engine in Rust where the world is a graph, and its laws are rules that rewrite it.**

<table>
  <tr>
    <td width="50%"><img src="docs/pictures/seasons-world.jpg" alt="An island in summer, with a round portal"></td>
    <td width="50%"><img src="docs/pictures/seasons-graph.jpg" alt="The same place as nodes and edges"></td>
  </tr>
</table>

*One moment in the demo [Seasons](demos/seasons): as it is drawn, and as the graph it really is.*

In Winter, a game's state is a typed graph of nodes and edges. What can happen is written as
rules: find this pattern, and turn it into that one. The rules are in the language of
[GrGen.NET](https://grgen.de), run by an engine written from scratch for games.

## Features

- **Fast enough for every tick.** Matching and changing structure are level with GrGen or
  faster. [Measurements](docs/graph-engine.md#speed) include where it is slower.
- **Snapshots that cost next to nothing.** Try something out, compare two moments, or run time
  backwards.
- **Rewriting in the background.** Expensive rules work on a snapshot in another thread, and
  land in the live world in one step.
- **Remembered causes.** Ask which rule fired, what it matched and what it made.
- **Graphs inside graphs**, and meshes that are graphs too, so rules can reshape geometry.
- **A renderer for drawn looks**, built on [wgpu](https://wgpu.rs): flat tones and ink lines,
  mirrors, portals and lamps, and shaders of your own for the finish.
- **Headless first.** A script can play a game without a window and save pictures, so a test
  can play it to the end.
- **Editor support.** A [VS Code extension](editors/vscode) colours and checks rule files with
  Winter's own parser.

## Demos

Ten small games made with Winter. Each takes a few minutes.

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="demos/because"><img src="docs/pictures/because.jpg" alt="Because"></a><br>
      <b><a href="demos/because">Because</a></b><br>
      A detective comic about causes. Pull one thread, and see what no longer happens.
    </td>
    <td width="50%" valign="top">
      <a href="demos/bylaw"><img src="docs/pictures/bylaw.jpg" alt="Bylaw"></a><br>
      <b><a href="demos/bylaw">Bylaw</a></b><br>
      A woodcut held together by five laws, which you can pick up and change.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="demos/crease"><img src="docs/pictures/crease.jpg" alt="Crease"></a><br>
      <b><a href="demos/crease">Crease</a></b><br>
      The world is a sheet of paper. Fold it so that places far apart touch.
    </td>
    <td width="50%" valign="top">
      <a href="demos/downstroke"><img src="docs/pictures/downstroke.jpg" alt="Downstroke"></a><br>
      <b><a href="demos/downstroke">Downstroke</a></b><br>
      A handscroll you paint by walking along it. Each stroke grows by itself.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="demos/horizon"><img src="docs/pictures/horizon.jpg" alt="Horizon"></a><br>
      <b><a href="demos/horizon">Horizon</a></b><br>
      Wake a black hole, and the land bends until it closes overhead.
    </td>
    <td width="50%" valign="top">
      <a href="demos/keepsake"><img src="docs/pictures/keepsake.jpg" alt="Keepsake"></a><br>
      <b><a href="demos/keepsake">Keepsake</a></b><br>
      You live in a snow globe, and that globe stands on your own table.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="demos/leadlight"><img src="docs/pictures/leadlight.jpg" alt="Leadlight"></a><br>
      <b><a href="demos/leadlight">Leadlight</a></b><br>
      A bird of glass brings the light back to a church window.
    </td>
    <td width="50%" valign="top">
      <a href="demos/redraw"><img src="docs/pictures/redraw.jpg" alt="Redraw"></a><br>
      <b><a href="demos/redraw">Redraw</a></b><br>
      One world in ASCII, pixels and pencil at once, each with its own laws.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="demos/seasons"><img src="docs/pictures/seasons.jpg" alt="Seasons"></a><br>
      <b><a href="demos/seasons">Seasons</a></b><br>
      An island whose year is simulated by graph rewriting.
    </td>
    <td width="50%" valign="top">
      <a href="demos/selvedge"><img src="docs/pictures/selvedge.jpg" alt="Selvedge"></a><br>
      <b><a href="demos/selvedge">Selvedge</a></b><br>
      A shorn sheep in a knitted land. Unravel it, and knit it in again.
    </td>
  </tr>
</table>

## Getting started

You need a recent stable [Rust](https://rustup.rs) and a graphics card that supports Vulkan,
Direct3D 12 or Metal.

On Linux you also need a C compiler, `pkg-config`, the headers of libudev and ALSA, and a Vulkan driver.
On Debian and Ubuntu:

```sh
sudo apt install build-essential pkg-config libudev-dev libasound2-dev mesa-vulkan-drivers
```

```sh
git clone https://github.com/UltimadeiGit/Winter.git
cd Winter
cargo run --release -p seasons
```

Any demo runs by its name. All of them take keyboard and mouse or a gamepad, and their READMEs
list the controls.

> [!NOTE]
> Winter is developed on Windows 11. On Linux it has been tested with Ubuntu under WSL, on
> Wayland and X11, but not yet with a real graphics card or gamepad. macOS is untested.

## A first rule

A model says what the world is made of, here in `rules/wood.gm`:

```c
node class Plot;
node class Tree;
edge class beside;
edge class on;
```

And rules say what happens in it, in `rules/wood.grg`:

```c
#using "wood.gm"

rule Begin {
    modify {
        a:Plot -:beside-> b:Plot -:beside-> c:Plot -:beside-> d:Plot;
        :Tree -:on-> a;
    }
}

// A tree seeds any plot beside its own that is still bare.
rule Spread {
    :Tree -:on-> :Plot <-:beside-> bare:Plot;
    negative { :Tree -:on-> bare; }
    modify { :Tree -:on-> bare; }
}
```

From Rust, apply them for as long as they find something to do:

```rust
use std::sync::Arc;
use winter::graph::{Engine, Program, syntax};

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let program = Arc::new(Program::new(&syntax::load("rules/wood.grg")?)?);
    let mut wood = program.new_graph();
    let mut engine = Engine::new(program);

    engine.apply(&mut wood, "Begin", &[])?;
    // A snapshot shares its memory with the graph until one of them changes.
    let before = wood.snapshot();

    while engine.apply_all(&mut wood, "Spread", &[])? > 0 {}

    let grown = wood.changes_since(&before).nodes.len();
    println!("{grown} trees have grown");
    Ok(())
}
```

```text
3 trees have grown
```

To use Winter in a project of your own, add it to `Cargo.toml`:

```toml
[dependencies]
winter = { git = "https://github.com/UltimadeiGit/Winter" }
```

[Making a game with Winter](docs/making-a-game.md) goes on from here, to pictures, input and
physics.

## What is where

| Folder | |
|---|---|
| [`crates/winter`](crates/winter) | The crate that games depend on. It gathers the ones below. |
| [`crates/winter-graph`](crates/winter-graph) | Graphs, and the language and engine of the rules |
| [`crates/winter-mesh`](crates/winter-mesh) | Meshes made of points and faces in a graph |
| [`crates/winter-render`](crates/winter-render) | The renderer |
| [`crates/winter-physics`](crates/winter-physics) | Shapes to walk on and slide along |
| [`crates/winter-audio`](crates/winter-audio) | Playback and graph-grammar dynamic music & mixing |
| [`crates/winter-app`](crates/winter-app) | Windows, input, and playing from scripts |
| [`crates/winter-lint`](crates/winter-lint) | Checks rule files |
| [`crates/winter-cli`](crates/winter-cli) | The `winter` command, to try rules and a test room |
| [`demos`](demos) | The games above |

## Documentation

- [Making a game with Winter](docs/making-a-game.md)
- [How the graph engine works](docs/graph-engine.md)
- [How much of GrGen's language it covers](docs/graph-language-coverage.md)
- [Meshes](docs/meshes.md)
- [Audio](docs/audio.md)

The code itself is explained in [RED](https://github.com/UltimadeiGit/RED) notes: `x.rs.red`
beside `x.rs` says why it is the way it is.

## Status

Winter is young, at version 0.1. Its API will change without notice and it is not on
crates.io.

## Working on Winter

[AGENTS.md](AGENTS.md) has the conventions, for people and coding agents alike. Before
proposing a change, run:

```sh
cargo fmt --all
cargo clippy --release --workspace --all-targets
cargo test --release --workspace
node tools/red.mjs
```

GitHub runs these too, on Linux and Windows, and draws a picture of every demo.

## License

Winter and its demos are under the [MIT license](LICENSE).
