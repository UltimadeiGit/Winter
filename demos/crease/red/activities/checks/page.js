// Checks [[activity:make-page]]: the game's own tests must expect two moves on the first
// page, and pass, which has the solver try every fold.
// Run from the root of a sandbox copy of crease: node red/activities/checks/page.js
'use strict';
const { spawnSync } = require('child_process');
const fs = require('fs');

const source = fs.readFileSync('src/world.rs', 'utf8');
const wanted = /PAGES\.iter\(\)\.zip\(\[\s*(\d+)\s*,/.exec(source);
if (!wanted) {
  console.error('cannot find the list of moves in the tests of src/world.rs');
  process.exit(2);
}
if (wanted[1] !== '2') {
  console.log('the test in src/world.rs still expects ' + wanted[1] + ' move(s) on the first page; make it 2');
  process.exit(1);
}
require('../../fresh')();
const run = spawnSync('cargo', ['test', '--release', '--quiet'], { encoding: 'utf8' });
const said = (run.stdout || '') + (run.stderr || '');
console.log(said.split('\n').filter((l) => /^error|panicked|left:|right:|stuck|moth|FAILED|passed/.test(l)).join('\n'));
if (run.status !== 0 || !/ passed/.test(said)) process.exit(1);
console.log('the first page takes two moves, nobody can get stuck, and the moth can be freed');
console.log('passed');
