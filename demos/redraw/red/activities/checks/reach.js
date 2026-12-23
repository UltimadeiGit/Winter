// Checks [[activity:modify-reach]]: cast in the middle of a wide patch of one
// medium, let the wave run out, and measure how far it went.
// Run from the root of a sandbox copy of redraw: node red/activities/checks/reach.js [WANTED]
'use strict';
const { spawn } = require('child_process');
const fs = require('fs');
const readline = require('readline');

// Sandboxes share one folder of builds, and Cargo can take a program that was built from
// another one, with that one's rules. A new date on the sources makes it build this copy.
for (const f of ['red/demos/stepper.rs', 'src/main.rs']) fs.utimesSync(f, new Date(), new Date());

const wanted = Number(process.argv[2] || 4);
const stepper = spawn('cargo', ['run', '--quiet', '--bin', 'redraw-stepper'], { stdio: ['pipe', 'pipe', 'inherit'] });
const lines = readline.createInterface({ input: stepper.stdout });
const waiting = [];
lines.on('line', (l) => waiting.shift()(JSON.parse(l)));
const ask = (command) => new Promise((done) => { waiting.push(done); stepper.stdin.write(command + '\n'); });

function hops(from, near) {
  const d = new Map([[from, 0]]);
  const queue = [from];
  while (queue.length) {
    const n = queue.shift();
    for (const m of near.get(n) || []) if (!d.has(m)) (d.set(m, d.get(n) + 1), queue.push(m));
  }
  return d;
}

(async () => {
  const before = await ask('state');
  const plots = new Map(before.nodes.filter((n) => n.class === 'Plot').map((n) => [n.id, n]));
  const near = new Map();
  for (const [cls, a, b] of before.edges) {
    if (cls !== 'Beside') continue;
    for (const [x, y] of [[a, b], [b, a]]) (near.get(x) || near.set(x, []).get(x)).push(y);
  }
  // A plot whose whole neighbourhood, well past the wanted reach, is one medium.
  const radius = Math.max(wanted, 8) + 2;
  const start = [...plots.keys()].find((id) => {
    const m = plots.get(id).attrs.medium;
    return [...hops(id, near)].every(([n, d]) => d > radius || plots.get(n).attrs.medium === m);
  });
  if (start === undefined) throw new Error('no wide enough patch of one medium to test in');
  await ask(`apply Cast n${start}`);
  for (let i = 0; i < 20; i++) await ask('apply Tick');
  const after = await ask('state');
  const changed = after.nodes.filter((n) => n.class === 'Plot' && n.attrs.medium !== plots.get(n.id).attrs.medium);
  const d = hops(start, near);
  const reach = Math.max(...changed.map((n) => d.get(n.id)));
  stepper.kill();
  console.log(`the wave reached ${reach} step(s) from the cast plot, changing ${changed.length} plots`);
  if (reach !== wanted) {
    console.log(`wanted ${wanted}`);
    process.exit(1);
  }
  console.log('passed');
})().catch((e) => {
  console.error(e.message);
  stepper.kill();
  process.exit(2);
});
