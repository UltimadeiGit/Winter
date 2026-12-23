// Checks [[activity:modify-link]]: Go has to end, tie ten balls in a line, and do
// nothing when it is applied again.
// Run from the root of Winter: node red/activities/checks/link.js [YOUR-FILE]
'use strict';
const { execFileSync, spawnSync } = require('child_process');
const fs = require('fs');
const os = require('os');
const path = require('path');

const file = path.resolve(process.argv[2] || path.join(os.tmpdir(), 'winter-lesson', 'link.grg'));
if (!fs.existsSync(file)) {
  console.error('there is no ' + file + '. Copy link.grg and lesson.gm there first, or say where yours is.');
  process.exit(2);
}

// The program itself, as stopping cargo would leave an endless rule running.
const build = ['build', '--quiet', '--release', '-p', 'winter-cli', '--message-format', 'json-render-diagnostics'];
const messages = execFileSync('cargo', build, { encoding: 'utf8', maxBuffer: 1 << 28, stdio: ['ignore', 'pipe', 'inherit'] });
const winter = messages.split('\n').filter((l) => l.startsWith('{')).map((l) => JSON.parse(l).executable).find(Boolean);

const run = spawnSync(winter, ['graph', file, 'Setup', 'Go', 'Go'], { encoding: 'utf8', timeout: 5000 });
if (run.error) {
  console.log(run.error.code === 'ETIMEDOUT' ? 'Go was still running after 5 seconds, so it was stopped' : run.error.message);
  process.exit(1);
}
process.stdout.write(run.stdout + run.stderr);
if (run.status !== 0) process.exit(1);
const ropes = [...run.stdout.matchAll(/: Go applied in .* 10 nodes, (\d+) edges/g)].map((m) => Number(m[1]));
console.log('ropes after each Go: ' + ropes.join(', '));
if (ropes.length !== 2 || ropes.some((n) => n !== 9)) {
  console.log('wanted 9 both times: one between each ball and the next, and none added the second time');
  process.exit(1);
}
console.log('passed');
