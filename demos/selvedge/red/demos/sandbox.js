// Runs the demos in a sandbox: node red/demos/sandbox.js run SCRIPT OUT --at 45
'use strict';
const { spawnSync } = require('child_process');

require('../activities/checks/fresh')();
const run = spawnSync('cargo', ['run', '--release', '--quiet', '--', ...process.argv.slice(2)], { stdio: 'inherit' });
process.exit(run.status === null ? 1 : run.status);
