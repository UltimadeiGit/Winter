// Checks [[activity:modify-moth]]: on page 1, fold so that the moth's wings meet.
// Staying where you are must not free it; walking to it must.
// Run from the root of a sandbox copy of crease: node red/activities/checks/moth.js
'use strict';
const { execFileSync } = require('child_process');
const fs = require('fs');
const os = require('os');
const path = require('path');

require('../../fresh')();
const out = fs.mkdtempSync(path.join(os.tmpdir(), 'crease-moth-'));

function moths(script) {
  const file = path.join(out, 'play.script');
  fs.writeFileSync(file, script);
  const said = execFileSync('cargo', ['run', '--release', '--quiet', '--', 'run', file, out, '--page', '1'],
    { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] });
  const found = /(\d+) folds, (\d+) moths/.exec(said);
  if (!found) throw new Error('the game said something unexpected: ' + said);
  if (found[1] !== '1') throw new Error('the page was not folded: ' + said);
  return Number(found[2]);
}

let code = 0;
try {
  const far = moths('140 tap fold\n330 end\n');
  const near = moths('140 tap fold\n330 axis move 0 1\n430 axis move 0 0\n440 end\n');
  console.log('after folding from afar: ' + far + ' moth(s); after walking to it as well: ' + near);
  if (far !== 0) { console.log('a moth should wait until you come'); code = 1; }
  if (near !== 1) { console.log('walking to it should free it'); code = 1; }
  if (!code) console.log('passed');
} catch (e) {
  console.error(e.message);
  code = 2;
}
fs.rmSync(out, { recursive: true, force: true });
process.exit(code);
