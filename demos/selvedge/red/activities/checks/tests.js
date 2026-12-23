// Runs the game's own tests on this copy. Used in [[activity:investigate-hom]].
// Run from the root of a sandbox copy of selvedge: node red/activities/checks/tests.js
'use strict';
const { spawnSync } = require('child_process');
require('./fresh')();
const run = spawnSync('cargo', ['test', '--release', '--quiet'], { stdio: 'inherit' });
process.exit(run.status === 0 ? 0 : 1);
