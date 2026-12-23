// Checks that a page has a new event, and that all of because's tests still pass.
// Run from the root of a sandbox copy: node red/activities/checks/more.js
'use strict';
const { spawnSync } = require('child_process');
const scenes = require('./scenes');

const BEFORE = [8, 10, 8, 13];

const { passed, why, pages } = scenes();
const more = pages.filter((p, i) => p.first.length > BEFORE[i]);
pages.forEach((p, i) => console.log(`page ${i + 1}: ${p.first.length} events at first (there were ${BEFORE[i]})`));
if (!passed) {
  console.log(`the pages' own test fails: ${why}`);
  process.exit(1);
}
if (!more.length) {
  console.log('no page has a new event yet');
  process.exit(1);
}
const all = spawnSync('cargo', ['test', '--quiet'], { encoding: 'utf8' });
if (all.status !== 0) {
  console.log((all.stdout + all.stderr).trim());
  process.exit(1);
}
console.log('every story still ends, one thread on each page ends it well, and all tests pass');
