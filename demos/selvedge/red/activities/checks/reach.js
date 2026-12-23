// Checks [[activity:modify-reach]]: knit out over the widest gap in plain until it
// will go no further, and count the rows. Then see that cable still crosses it.
// Run from the root of a sandbox copy of selvedge: node red/activities/checks/reach.js [WANTED]
'use strict';
const play = require('./play');

const wanted = Number(process.argv[2] || 16);
const across = ['3 axis move 1 0', '60 axis move 0.6 0', '60 press knit', '900 end'];

// Everything is known at 69, and cable is chosen. Three steps back is plain.
const plain = play(69, ['0 tap back', '1 tap back', '2 tap back', ...across]).works[0];
const cable = play(69, across).works[0];
console.log(`plain went ${plain ? plain.rows : 0} rows, and cable ${cable && cable.bound ? 'reached' : 'did not reach'} the other side`);
if (!plain || plain.pattern !== 'Plain' || plain.rows !== wanted) {
  console.log(`wanted ${wanted} rows of plain`);
  process.exit(1);
}
if (!cable || cable.pattern !== 'Cable' || !cable.bound) {
  console.log('cable should be as it was');
  process.exit(1);
}
console.log('passed');
