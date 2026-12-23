// Makes cargo build this sandbox, and not reuse the build of another one.
// Sandboxes of crease share one target folder, and cargo takes copies of the same crate
// for one and the same. If nothing here is newer than the last build, it would run the
// program of another sandbox, with the rules from that sandbox's folder.
// So give a source file the present time. Its text stays as it is.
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
