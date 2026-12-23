// Checks [[activity:modify-geese]], [[activity:modify-tufts]] and [[activity:make-heron]]:
//   node red/activities/checks/check.js geese|tufts|heron
// and shows what happens, for the activities that ask for a prediction:
//   node red/activities/checks/check.js culms|river|birds
// Run it from the root of a sandbox copy of downstroke, never in the project itself.
// It builds measure.rs as an example of the copy, so the copy's own rules and code are measured.
'use strict';
const fs = require('fs');
const path = require('path');
const { spawnSync } = require('child_process');

const what = process.argv[2];
const judges = {
  geese(rows) {
    console.log(`geese with the moon after a minute, on three scrolls: ${rows.map((r) => r[0]).join(', ')}`);
    return rows.every(([n]) => n === 3) || 'wanted 3 on each';
  },
  tufts(rows) {
    console.log(`tufts, of ${rows[0][1]} pieces of ground, on six scrolls: ${rows.map((r) => r[0]).join(', ')}`);
    return rows.every(([n, all]) => n > all * 0.2 && n < all * 0.8) || 'wanted about half on each, never all or none';
  },
  heron(rows) {
    console.log(`birds of kind 5 at a pool: ${rows.map((r) => r[0]).join(', ')}`);
    console.log(`with bamboo by the river: ${rows.map((r) => `${r[1]} cranes and ${r[2]} of kind 5`).join('; ')}`);
    if (!rows.every(([pool]) => pool === 1)) return 'wanted exactly one at the pool';
    if (!rows.every(([, cranes]) => cranes === 2)) return 'the bamboo should still get two cranes';
    return rows.every(([, , herons]) => herons === 1) || 'wanted exactly one beside the cranes too';
  },
};
const looks = ['culms', 'river', 'birds'];
if (!judges[what] && !looks.includes(what)) {
  console.error('say which: culms, river, birds, geese, tufts or heron');
  process.exit(2);
}
if (!fs.existsSync('.red-sandbox.json')) {
  console.error('this is not a sandbox: open the activity\'s sandbox and run it there');
  process.exit(2);
}

const example = path.join('examples', 'red_measure.rs');
const had = fs.existsSync('examples');
fs.mkdirSync('examples', { recursive: true });
fs.copyFileSync(path.join(__dirname, 'measure.rs'), example);
// Sandboxes share one folder of builds, and Cargo can take a program that was built from
// another one, with that one's rules. A new date on the sources makes it build this copy.
for (const f of [example, 'src/main.rs']) fs.utimesSync(f, new Date(), new Date());
const run = spawnSync('cargo', ['run', '--release', '--quiet', '--example', 'red_measure', '--', what], { encoding: 'utf8' });
fs.rmSync(example);
if (!had) fs.rmdirSync('examples');
if (run.status !== 0) {
  console.error(run.stderr || String(run.error));
  process.exit(2);
}
if (looks.includes(what)) {
  console.log(run.stdout.trimEnd());
  process.exit(0);
}
const verdict = judges[what](run.stdout.trim().split('\n').map((l) => l.trim().split(' ').map(Number)));
if (verdict !== true) {
  console.log(verdict);
  process.exit(1);
}
console.log('passed');
