Notes on the script that starts the checks.

## file
at: file
kind: overview pitfall
hash: 398ebaff1c38

Puts [[red/activities/checks/rules.rs#file]] into `examples/` of the sandbox, runs it and takes it out again. The crate has only a `main.rs` and no library, so an example that includes `world.rs` is the simplest way to the world from outside.

**It writes the file anew, with the folder and the time in it.** All sandboxes share a target folder, and Cargo goes by a file's date. When this was tried with `cargo test` in a second sandbox, Cargo ran the program built for the *first*, which reads the first one's rules.

For the same reason it gives the files in `src/` a new date. If you run or test the game itself in the sandbox after a check, you then get this copy and not another one's.
