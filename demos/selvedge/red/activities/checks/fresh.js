// Makes cargo build this sandbox again. All sandboxes of selvedge share one target
// folder, and cargo takes their crates for the same one: without this, a check can
// run the program built from another activity's sandbox.
'use strict';
const fs = require('fs');

module.exports = function fresh() {
  if (!fs.existsSync('.red-sandbox.json')) {
    console.error('run this from the root of a sandbox');
    process.exit(2);
  }
  const now = new Date();
  fs.utimesSync('src/main.rs', now, now);
};

if (require.main === module) module.exports();
