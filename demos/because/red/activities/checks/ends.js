// Checks how a page goes: its last event at first, and its end without single events.
// node red/activities/checks/ends.js PAGE first=EVENT.THING EVENT.THING=EVENT.THING ...
// Passes if each is so, and every page still has exactly one thread that ends it well.
'use strict';
const scenes = require('./scenes');

const [number, ...wanted] = process.argv.slice(2);
const { passed, why, pages } = scenes();
const page = pages[number - 1];
if (!page) {
  console.log(`page ${number} was never reached${why ? ': ' + why : ''}`);
  process.exit(1);
}
let wrong = 0;
for (const pair of wanted) {
  const [pulled, end] = pair.split('=');
  const got = pulled === 'first' ? page.first[page.first.length - 1] : page.without[pulled];
  const what = pulled === 'first' ? 'with nothing pulled, the last event is' : `without ${pulled}, it ends with`;
  if (got !== end) wrong += 1;
  console.log(`${got === end ? 'ok   ' : 'WRONG'} page ${number}, ${what} ${got || 'nothing'}${got === end ? '' : `, wanted ${end}`}`);
}
if (!passed) console.log(`WRONG the page's own test fails: ${why}`);
if (wrong || !passed) process.exit(1);
console.log('passed');
