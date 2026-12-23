// Checks [[activity:modify-gates-shut]]: a gate shuts when a plate of its own is let
// go of, and still opens, and stays open, while all of them are down.
// Run from the root of a sandbox copy of keepsake: node red/activities/checks/gates-shut.js
'use strict';
const { spawnSync } = require('child_process');
const fs = require('fs');
const os = require('os');
const path = require('path');

require('./sandbox.js').fresh();
const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'keepsake-'));
const script = path.join(folder, 'wait.script');
fs.writeFileSync(script, '60 end\n'); // Half a second: five turns of the worlds.

// Begins at a chapter, waits, and reads the line that the game ends with.
function after(chapter) {
  const args = ['run', '--quiet', '--', '--chapter', String(chapter), 'run', script, folder];
  const ran = spawnSync('cargo', args, { encoding: 'utf8' });
  const found = /gates \[(\w+), (\w+)\], plates \[(\w+), (\w+), (\w+)\]/.exec(ran.stdout || '');
  if (!found) {
    console.error(ran.stderr || ran.stdout || String(ran.error));
    fs.rmSync(folder, { recursive: true, force: true });
    process.exit(2);
  }
  const all = found.slice(1).map((word) => word === 'true');
  return { gates: all.slice(0, 2), plates: all.slice(2) };
}

let failed = false;
function expect(what, got, wanted) {
  const good = JSON.stringify(got) === JSON.stringify(wanted);
  console.log(`${good ? 'ok  ' : 'BAD '} ${what}: ${JSON.stringify(got)}${good ? '' : `, wanted ${JSON.stringify(wanted)}`}`);
  failed ||= !good;
}

const four = after(4);
expect('chapter 4, plates (only your twin stands on one)', four.plates, [true, false, false]);
expect('chapter 4, gates (the first has a plate that is up)', four.gates, [false, false]);
const five = after(5);
expect('chapter 5, plates (a giant stands on the last)', five.plates, [false, false, true]);
expect('chapter 5, gates (the second has all its plates down)', five.gates, [false, true]);
fs.rmSync(folder, { recursive: true, force: true });

const test = spawnSync('cargo', ['test', '--quiet', 'gates_wait_for_the_right_feet'], { encoding: 'utf8' });
expect('gates still open for the right feet', test.status === 0, true);
if (failed) process.exit(1);
console.log('passed');
