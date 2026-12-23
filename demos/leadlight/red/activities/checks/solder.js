// Checks [[activity:make-solder]]: soldering a hot crack gives the mixture back,
// and soldering a cold one does nothing.
// Run from the root of a sandbox copy of leadlight: node red/activities/checks/solder.js
'use strict';
const { colourAfter } = require('./play');

let bad = 0;
for (const [solder, wanted, why] of [
  [270, 'GREEN', 'a quarter of a second after the crack, it is mended'],
  [440, 'BLUE', 'after 1.7 seconds the lead is cold, and the halves stay apart'],
]) {
  const colour = colourAfter(['240 tap crack', `${solder} tap solder`, `${solder + 20} end`]);
  const ok = colour === wanted;
  bad += ok ? 0 : 1;
  console.log(`${ok ? 'ok ' : 'NO '} you are ${colour}, wanted ${wanted} (${why})`);
}
console.log(bad ? 'not yet' : 'passed');
process.exit(bad ? 1 : 0);
