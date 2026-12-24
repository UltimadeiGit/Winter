Notes on opening the GPU, and where a frame goes.

## file
at: file
kind: overview
hash: c77d31923639

The only file that knows whether there's a window. A `Gpu` is opened with one ([[#with-window]]) or without ([[#headless]]), and the renderer draws to a texture either way ([[crates/winter-render/src/renderer.rs]]). That's what "headless-first" in the engine's description means: pictures in tests come from the same code as those on the screen.

## headless
at: 30-34
sym: impl Gpu {
kind: usage
hash: 0d64eb977b30
up: 05f8c9fc

Needs a GPU, or a software driver that passes for one, but no screen. Opening it takes a noticeable moment, so scripts do it only when the first picture is asked for ([[crates/winter-app/src/run.rs#run-script]]).

**Pitfall:** Windows' software driver (WARP, Direct3D 12) sometimes crashes with an access violation when several are open in one process and draw at once: 7 of 40 runs of [[crates/winter-render/tests/pictures.rs]] did, and none of 40 one test at a time. A real GPU had no trouble in 40, nor has Mesa's software driver had any so far. So `.github/workflows/ci.yml` runs the tests one at a time on Windows.

wgpu picks the graphics API; on Windows it was Vulkan here. `describe` says which, and `winter shot` prints it.

## with-window
at: 36-58
sym: /// Opens the GPU along with a window
kind: rationale
hash: 21ac03cfad9f
up: 0c7f246e

- **An sRGB format** is chosen if there is one. The shaders put out linear light and leave the conversion to the format. On a screen without one, pictures would come out too dark.
- **`AutoVsync`** waits for the screen, so frames come evenly.
- **At most one frame waits** (`desired_maximum_frame_latency = 1`). More would smooth over slow frames, but each would show what you pressed one frame later.

The clock's side of an even picture is [[crates/winter-app/src/time.rs#pacer]].

## next-frame
at: 123-139
sym: /// Waits until the screen can take another frame.
kind: runtime
hash: 0bad54dc4df7
up: 5ee8f121

Getting a frame *is* the wait for the screen. [[crates/winter-app/src/run.rs#frame]] calls it first and reads gamepads afterwards, so what they did meanwhile is in the picture. Keys and the mouse gain nothing from it, as that note explains.

`None` is no error: hidden, being resized, or out of date, in which case it is set up again and the next try works. A *lost* surface is an error and ends the game.

## save-png
at: 154-175
sym: /// An 8-bit sRGB image with alpha.
kind: usage
hash: 83542dd1b473

`pixels` holds four bytes each, from the top left, with no gaps between rows. A test can look at any pixel with `pixels[(y * width + x) * 4..]`, which is how the renderer's own tests see ([[crates/winter-render/tests/pictures.rs]]).

## read-texture
at: 177-218
sym: pub(crate) fn read_texture
kind: runtime
hash: 880e4c96c096

Brings a picture back from the GPU. The one oddity: rows have to be a multiple of 256 bytes long in the copy, so each is padded on the way out and the padding is dropped here. Forget that in code of your own and every width that isn't a multiple of 64 gives a slanted picture.

[[#save-png]] writes what comes out.
