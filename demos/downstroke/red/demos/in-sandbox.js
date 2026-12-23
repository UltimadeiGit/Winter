// Runs the game in a sandbox copy, for the demos: node red/demos/in-sandbox.js ARGUMENTS
// Sandboxes share one folder of builds, and Cargo can take a program that was built from
// another one, with that one's rules. A new date on the source makes it build this copy.
'use strict';
const fs = require('fs');
const { spawnSync } = require('child_process');

if (!fs.existsSync('.red-sandbox.json')) {
  console.error('this is not a sandbox: use cargo run -p downstroke');
  process.exit(2);
}
fs.utimesSync('src/main.rs', new Date(), new Date());
const run = spawnSync('cargo', ['run', '--release', '--quiet', '--', ...process.argv.slice(2)], { stdio: 'inherit' });
process.exit(run.status ?? 1);
