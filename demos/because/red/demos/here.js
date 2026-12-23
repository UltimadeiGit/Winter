// Runs the copy of the game in this folder, whichever copy was built last.
// node red/demos/here.js [arguments for because]
//
// The game reads its rules from the folder it was built in. All sandboxes share one
// build folder, and cargo takes copies of a package for one and the same if no source is
// newer than the last build. So without this, one sandbox could run another's rules.
'use strict';
const fs = require('fs');
const { spawnSync } = require('child_process');

// Makes cargo build this copy again. Does nothing outside a sandbox.
function claim() {
  if (!process.env.CARGO_TARGET_DIR) return;
  const now = new Date();
  fs.utimesSync('src/story.rs', now, now);
}

module.exports = claim;

if (require.main === module) {
  claim();
  const args = ['run', '--release', '--quiet', '--', ...process.argv.slice(2)];
  const run = spawnSync('cargo', args, { stdio: 'inherit' });
  if (run.error) throw run.error;
  process.exit(run.status === null ? 1 : run.status);
}
