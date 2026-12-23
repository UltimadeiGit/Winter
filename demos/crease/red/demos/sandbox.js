// Runs the demos in a sandbox: node red/demos/sandbox.js run SCRIPT OUT --page 1
'use strict';
const { spawnSync } = require('child_process');

require('../fresh')();
const run = spawnSync('cargo', ['run', '--release', '--quiet', '--', ...process.argv.slice(2)], { stdio: 'inherit' });
process.exit(run.status === null ? 1 : run.status);
