// Plays the whole of play.script and takes the pictures a short script asks for.
// Run from the root of the workspace: node demos/leadlight/red/demos/whole-game.js SHOTS FOLDER
'use strict';
const { spawnSync } = require('child_process');
const fs = require('fs');
const os = require('os');
const path = require('path');

const [shots, folder] = process.argv.slice(2);
const lines = (file) => fs.readFileSync(file, 'utf8').split(/\r?\n/)
  .map((line) => line.split('#')[0].trim()).filter(Boolean);
const tick = (line) => Number(line.split(/\s+/)[0]);

const wanted = lines(shots);
const end = tick(wanted.find((line) => /\send$/.test(line)) || '5246 end');
const play = lines(path.join(__dirname, '..', '..', 'play.script'));
// Of two lines on one tick, the player's goes first.
const all = [...play, ...wanted]
  .filter((line) => !/\send$/.test(line) && tick(line) < end)
  .map((line, i) => [tick(line), i, line])
  .sort((a, b) => a[0] - b[0] || a[1] - b[1])
  .map((entry) => entry[2]);
const script = path.join(os.tmpdir(), `leadlight-whole-${process.pid}.script`);
fs.writeFileSync(script, [...all, `${end} end`, ''].join('\n'));
const run = spawnSync('cargo', ['run', '--release', '--quiet', '-p', 'leadlight', '--', 'run', script, folder], { stdio: 'inherit' });
fs.rmSync(script, { force: true });
process.exit(run.status === null ? 1 : run.status);
