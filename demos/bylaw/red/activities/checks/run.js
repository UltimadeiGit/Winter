// Runs one of the checks beside this file: node red/activities/checks/run.js NAME
// Run it from the root of a sandbox copy of bylaw. bylaw is only a program, so a test cannot
// link to it. NAME.rs is therefore put in tests/ for a moment, where it takes in the copy's own
// law.rs and world.rs by path.
'use strict';
const fs = require('fs');
const path = require('path');
const { spawnSync } = require('child_process');

const name = process.argv[2];
const from = path.join(__dirname, `${name}.rs`);
if (!name || !fs.existsSync(from)) {
  console.error('which check? local or thing');
  process.exit(2);
}
if (!fs.existsSync('.red-sandbox.json')) {
  console.error('run this from the root of a sandbox copy, not in the real game');
  process.exit(2);
}
const test = `red_${name}`;
const to = path.join('tests', `${test}.rs`);
fs.mkdirSync('tests', { recursive: true });
fs.copyFileSync(from, to);
// A copy made afresh has its files' old dates, and Cargo would take what it built from an
// earlier copy in the same place for up to date. So they are all given today's.
const now = new Date();
for (const dir of ['tests', 'src', 'rules']) {
  for (const file of fs.readdirSync(dir)) fs.utimesSync(path.join(dir, file), now, now);
}
const run = spawnSync('cargo', ['test', '--quiet', '--release', '--test', test, '--', '--nocapture', `check_${name}`], { stdio: 'inherit' });
fs.rmSync(to);
process.exit(run.status === null ? 2 : run.status);
