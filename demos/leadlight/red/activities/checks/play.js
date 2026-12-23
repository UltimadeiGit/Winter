// For the checks beside this file: plays the start of play.script until you are
// green and at rest, then whatever a check adds, and says what colour you are.
// Works from the root of a sandbox copy of leadlight.
'use strict';
const { spawnSync } = require('child_process');
const fs = require('fs');
const os = require('os');
const path = require('path');

// From here on you float still, in a green pane of two chips.
const REST = 160;

// Sandboxes share one target folder, and the path of the rules is built into the
// program. Without this, cargo may run the program of another sandbox, with its rules.
const now = new Date();
fs.utimesSync('src/main.rs', now, now);

function colourAfter(steps) {
  const start = fs.readFileSync('play.script', 'utf8').split(/\r?\n/)
    .filter((line) => /^\d/.test(line) && Number(line.split(' ')[0]) < REST);
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'leadlight-check-'));
  const script = path.join(folder, 'check.script');
  fs.writeFileSync(script, [...start, `${REST} axis move 0 0`, ...steps, ''].join('\n'));
  const run = spawnSync('cargo', ['run', '--quiet', '--release', '--', 'run', script, folder], { encoding: 'utf8' });
  fs.rmSync(folder, { recursive: true, force: true });
  // The game says "at [1.2, 5.7], GREEN after 2 s, ..." when a script ends.
  const colour = /, ([A-Z]+) after/.exec(run.stdout || '');
  if (!colour) {
    console.log(run.stdout, run.stderr);
    console.log('the game did not play to the end');
    process.exit(1);
  }
  return colour[1];
}

module.exports = { colourAfter };
