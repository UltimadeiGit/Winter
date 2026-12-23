// Makes a small game to change, in a new folder outside this repository:
//   node red/activities/checks/start-game.js FOLDER
// It depends on the engine in this checkout and shares its target folder, so that
// building it doesn't build everything again.
'use strict';
const crypto = require('crypto');
const fs = require('fs');
const path = require('path');

const repo = path.resolve(__dirname, '../../..');
const slashes = (p) => p.split(path.sep).join('/');
if (!process.argv[2]) {
  console.error('say where: node start-game.js FOLDER');
  process.exit(2);
}
const to = path.resolve(process.argv[2]);
const from = path.join(repo, 'red/activities/starter');
const within = path.relative(repo, to);
if (!within || (!within.startsWith('..') && !path.isAbsolute(within))) {
  console.error(`${to} is inside the repository. Choose a folder outside it.`);
  process.exit(2);
}
if (fs.existsSync(to) && fs.readdirSync(to).length > 0) {
  console.error(`${to} isn't empty. Choose a new folder.`);
  process.exit(2);
}

const glam = /^glam = "([^"]+)"/m.exec(fs.readFileSync(path.join(repo, 'Cargo.toml'), 'utf8'))[1];
for (const folder of ['src', 'rules', '.cargo']) fs.mkdirSync(path.join(to, folder), { recursive: true });
for (const [name, where] of [
  ['main.rs', 'src'], ['look.wgsl', 'src'], ['board.gm', 'rules'], ['board.grg', 'rules'], ['play.script', '.'],
]) {
  const copy = path.join(to, where, name);
  fs.copyFileSync(path.join(from, name), copy);
  // A copy keeps its file's old date, and Cargo would take what it built from an earlier
  // game in this same folder for up to date. So each is given today's.
  const now = new Date();
  fs.utimesSync(copy, now, now);
}
fs.copyFileSync(path.join(repo, 'Cargo.lock'), path.join(to, 'Cargo.lock'));
const mark = crypto.createHash('sha256').update(to).digest('hex').slice(0, 8);
fs.writeFileSync(path.join(to, 'Cargo.toml'), `[package]
name = "board"
# The end keeps cargo from taking another game made like this for the same one, as
# they share a target folder.
version = "0.1.0+${mark}"
edition = "2024"

# On its own, whatever folder it is in.
[workspace]

[dependencies]
glam = "${glam}"
winter = { path = "${slashes(path.join(repo, 'crates/winter'))}" }
`);
fs.writeFileSync(path.join(to, '.cargo/config.toml'), `[build]
target-dir = "${slashes(path.join(repo, 'target'))}"
`);
console.log(`made ${to}
now, in that folder:
  cargo run -- run play.script out`);
