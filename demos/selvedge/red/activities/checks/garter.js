// Checks [[activity:make-garter]]: walk over the last island to learn the new pattern,
// then knit it out over the widest gap. It has to be garter, and go 20 rows. One picture
// is taken on the way, since the game's own tests never draw. Then those tests are run.
// Run from the root of a sandbox copy of selvedge: node red/activities/checks/garter.js
'use strict';
const { spawnSync } = require('child_process');
const play = require('./play');

const { works } = play(83.5, [
  '0 axis move 1 0', '5 shot swatch.png', '230 axis move -1 0',
  '530 axis move -0.3 0', '530 press knit', '1100 end',
]);
const made = works[0];
console.log(made ? `knitted ${made.rows} rows of ${made.pattern}` : 'nothing was knitted');
if (!made || !/garter/i.test(made.pattern)) {
  console.log('wanted garter: it should be learnt by walking along the last island');
  process.exit(1);
}
if (made.rows !== 20) {
  console.log('wanted 20 rows');
  process.exit(1);
}
const run = spawnSync('cargo', ['test', '--release', '--quiet'], { stdio: 'inherit' });
if (run.status !== 0) process.exit(1);
console.log('passed');
