// Checks changes to the rules of seasons, by playing its real world with them.
// Run from the root of a sandbox copy: node red/activities/checks/rules.js fork|seed|stitch
// The program itself is rules.rs. It is put in examples/ for as long as it runs,
// since a crate with only a main.rs has no library that a test could use.
'use strict';
const fs = require('fs');
const path = require('path');
const { spawnSync } = require('child_process');

const example = path.join('examples', 'red_rules.rs');
const made = !fs.existsSync('examples');
fs.mkdirSync('examples', { recursive: true });
// Written anew, not copied: sandboxes share a target folder, and Cargo would take
// a file with an old date for one that another sandbox has already built.
fs.writeFileSync(example, `// ${process.cwd()} ${Date.now()}\n` + fs.readFileSync(path.join(__dirname, 'rules.rs'), 'utf8').replace(/^\/\/!/gm, '//'));
// The same goes for the game itself, should you run or test it in this copy next.
const now = new Date();
for (const file of fs.readdirSync('src')) fs.utimesSync(path.join('src', file), now, now);
const run = spawnSync('cargo', ['run', '--quiet', '--release', '--example', 'red_rules', '--', process.argv[2] || ''], { stdio: 'inherit' });
fs.rmSync(example, { force: true });
if (made) fs.rmSync('examples', { recursive: true, force: true });
if (run.error) console.error(run.error.message);
process.exit(run.status === null ? 2 : run.status);
