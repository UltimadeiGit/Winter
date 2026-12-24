## file
at: file
kind: overview
concepts: lint
hash: 9eab4d61f56e

Builds `winter-lint` in release mode, copies it into `bin` and packs both into a `.vsix`. With `--install`, VS Code gets it as well. Run `npm install` once first.

**Run it again whenever the language changes**, as [[editors/vscode/extension.js#file]] explains.

The package is for one platform only (`--target`, such as `win32-x64`), because of the program inside. CI builds and packs it on Linux with each push to `main`, to see that it still can, and keeps nothing. `--install` I have only read, as it would change the VS Code on this machine.

## find-program
at: 12-18
sym: --message-format
kind: rationale
hash: 89f95039f91f

Cargo is asked for JSON so that it says where it put the program. A fixed `target/release` would be wrong for anyone who sets `CARGO_TARGET_DIR`. Only the lines that name an executable count, and the only one is the linter's. The copy goes to `bin`, where `linter()` in [[editors/vscode/extension.js#file]] looks for it.
