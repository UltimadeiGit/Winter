// Checks [[activity:modify-rejoin]]: knit a bridge over the first gap, pull some of
// it back in, and knit it out again. It has to reach the other side again.
// Run from the root of a sandbox copy of selvedge: node red/activities/checks/rejoin.js
'use strict';
const play = require('./play');

const YARN = 167; // from the one tree west of here
const EACH = 7;   // stitches in a row of plain
const bridge = ['0 axis move 1 0', '120 axis move 0 0', '125 press knit', '360 release knit'];
const again = (ticks) => ['365 press pull', `${365 + ticks} release pull`, `${370 + ticks} press knit`, '800 end'];

const whole = (YARN - play(12, [...bridge, '361 end']).yarn) / EACH;
let failed = false;
for (const ticks of [15, 30, 50, 59]) {
  const { yarn, works } = play(12, [...bridge, ...again(ticks)]);
  const rows = (YARN - yarn) / EACH;
  const joined = works.length === 1 && works[0].bound;
  console.log(`pulled for ${ticks} ticks, then knitted again: ${rows} of ${whole} rows, ${joined ? 'joined' : 'not joined'}`);
  if (rows !== whole || !joined) failed = true;
}
console.log(failed ? 'a bridge counts as joined before it reaches land' : 'passed');
process.exit(failed ? 1 : 0);
