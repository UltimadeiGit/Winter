Notes on values that follow a file while the game runs.

## file
at: file
kind: overview usage
concepts: game-loop
hash: f23697a9dc25
up: ce7ccdd3

Tuning a jump by restarting the game for each try is slow. `Live<T>` holds values read from a TOML file, and reads them again whenever the file is saved. `T` is any struct that derives `Deserialize`; `Live` derefs to it, so `self.tuning.jump_speed` just works.

Two users: the CLI's character ([[crates/winter-cli/src/sandbox.rs#tuning]], with `sandbox/tuning.toml`) and [[seasons:src/game.rs]]. Call [[#refresh]] once a tick.

It's for *people* tuning. A tuning file is input like any other, so a script gives the same result only with the same file.

## refresh
at: 37-57
sym: /// Picks up any change to the file.
kind: runtime rationale
hash: 3b2ca65081e8

Cheap enough to call every tick: it does nothing unless 250 ms have passed, and then only looks at the file's time of change. It reads the file only if that differs.

What can go wrong while someone is saving is expected and survived:
- the file is missing for a moment, as some editors delete and rewrite: ignored;
- it's half written, or has a mistake: the error is printed and the last good values stay. The new time is remembered first, so a bad file is reported once and not four times a second.

Loading at the start is stricter, and fails ([[#read-file]]). There's no last good value to fall back on.

## read-file
at: 68-72
sym: fn read<T: DeserializeOwned>
kind: usage pitfall
hash: 7087f583eda1
up: ce7ccdd3

A path is taken as it stands, relative to where the program was *started*, not to the crate. `cargo run` from the repository's root finds `sandbox/tuning.toml`, and from elsewhere it doesn't.

Put `#[serde(deny_unknown_fields)]` on your struct. Without it, a misspelt `sped = 3.0` for an optional field would be passed over in silence. The test relies on it, and so does the CLI's `Tuning` ([[crates/winter-cli/src/sandbox.rs#tuning]]).
