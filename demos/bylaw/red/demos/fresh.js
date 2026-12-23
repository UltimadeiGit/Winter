// Runs cargo on the copy of the game in this folder, whichever copy was built last.
// node red/demos/fresh.js [arguments for cargo]
//
// Sandboxes share one folder of builds, and Cargo can take two copies for the same package if
// no source is newer than the last build. One sandbox would then run another's rules.
'use strict';
const fs = require('fs');
const { spawnSync } = require('child_process');

const now = new Date();
for (const f of ['src/main.rs']) fs.utimesSync(f, now, now);
const run = spawnSync('cargo', process.argv.slice(2), { stdio: 'inherit' });
if (run.error) throw run.error;
process.exit(run.status === null ? 1 : run.status);
