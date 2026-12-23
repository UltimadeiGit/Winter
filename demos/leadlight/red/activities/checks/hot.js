// Checks [[activity:modify-hot]]: cracks a green pane, waits, then steps to the
// left. You are yellow only if the lead was still hot.
// Run from the root of a sandbox copy of leadlight: node red/activities/checks/hot.js
'use strict';
const { colourAfter } = require('./play');

const CRACK = 240;
let bad = 0;
for (const [seconds, wanted, why] of [
  [0.5, 'YELLOW', 'the lead is hot, so you can cross'],
  [2.5, 'YELLOW', 'the lead should still be hot'],
  [3.5, 'BLUE', 'the lead should be cold by now'],
]) {
  const go = CRACK + Math.round(seconds * 120);
  const colour = colourAfter([`${CRACK} tap crack`, `${go} axis move -0.99 -0.14`, `${go + 20} end`]);
  const ok = colour === wanted;
  bad += ok ? 0 : 1;
  console.log(`${ok ? 'ok ' : 'NO '} stepping left after ${seconds} s: you are ${colour}, wanted ${wanted} (${why})`);
}
console.log(bad ? 'not yet' : 'passed');
process.exit(bad ? 1 : 0);
