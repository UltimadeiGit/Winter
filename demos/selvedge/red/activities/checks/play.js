// Plays the game in this folder with a script and returns the line it prints at
// the end, taken apart. Used by the checks beside it, which run from the root of
// a sandbox copy of selvedge.
'use strict';
const { spawnSync } = require('child_process');
const fs = require('fs');
const os = require('os');
const path = require('path');
const fresh = require('./fresh');

let built = false;

module.exports = function play(at, script) {
  if (!built) fresh();
  built = true;
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'selvedge-check-'));
  try {
    const file = path.join(folder, 'check.script');
    fs.writeFileSync(file, script.join('\n') + '\n');
    const run = spawnSync('cargo', ['run', '--release', '--quiet', '--', 'run', file, folder, '--at', String(at)],
      { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] });
    const line = (run.stdout || '').trim().split('\n').pop();
    const yarn = /yarn (\d+),/.exec(line);
    const made = /made \[(.*?)\], \[/.exec(line);
    if (run.status !== 0 || !yarn || !made) {
      console.error('the game did not run to the end of the script');
      fs.rmSync(folder, { recursive: true, force: true }); // exit skips finally
      process.exit(2);
    }
    const works = [...made[1].matchAll(/\((\w+), (\d+), (true|false)\)/g)]
      .map(([, pattern, rows, bound]) => ({ pattern, rows: Number(rows), bound: bound === 'true' }));
    return { line, yarn: Number(yarn[1]), works };
  } finally {
    fs.rmSync(folder, { recursive: true, force: true });
  }
};
