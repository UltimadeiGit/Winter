// Checks [[activity:modify-poster]]: every picture of play.script is made of exactly
// three colours, each of which can be seen.
//   node red/activities/checks/poster.js FOLDER
'use strict';
const fs = require('fs');
const path = require('path');
const { cargo, fail, gameFolder, readPng } = require('./scripted.js');

const folder = gameFolder();
const out = path.join(folder, 'out/poster');
fs.rmSync(out, { recursive: true, force: true });
cargo(folder, 'run', '--quiet', '--', 'run', 'play.script', out);
const names = fs.readdirSync(out).filter((n) => n.endsWith('.png')).sort();
if (names.length < 2) fail('play.script should save at least two pictures');
const all = new Set();
const pictures = names.map((name) => {
  const { width, height, pixels } = readPng(path.join(out, name));
  const count = new Map();
  for (let i = 0; i < pixels.length; i += 4) {
    const color = pixels.toString('hex', i, i + 3);
    count.set(color, (count.get(color) || 0) + 1);
    all.add(color);
  }
  const most = [...count].sort((a, b) => b[1] - a[1]);
  const shares = most.slice(0, 5).map(([c, n]) => `#${c} ${((n / width / height) * 100).toFixed(1)}%`);
  console.log(`${name}: ${count.size} colours: ${shares.join(', ')}`);
  return { name, pixels, most, area: width * height };
});
for (const { name, most, area } of pictures) {
  if (most.length !== 3) fail(`${name} has ${most.length} colours, not 3`);
  if (most[2][1] < area * 0.001) fail(`#${most[2][0]} can hardly be seen in ${name}`);
}
if (all.size !== 3) fail('the pictures should share the same three colours');
if (pictures[0].pixels.equals(pictures[pictures.length - 1].pixels)) fail('the first and last pictures are the same: does the look show the game?');
console.log('passed');
