// Shared by the checks here.
'use strict';
const { spawnSync } = require('child_process');
const fs = require('fs');
const path = require('path');

// Makes sure that this is a copy, and gives its files today's date. A copy made
// afresh keeps the old dates, and all copies share one Cargo target folder, so
// Cargo would take what it built from an earlier copy in the same place for up to
// date.
function fresh() {
  if (!fs.existsSync('.red-sandbox.json')) {
    console.error('run this from the root of a sandbox copy, not in the real game');
    process.exit(2);
  }
  const now = new Date();
  for (const dir of ['src', 'rules']) {
    for (const file of fs.readdirSync(dir)) fs.utimesSync(path.join(dir, file), now, now);
  }
}

// Runs all of the game's tests with one module more, which is put at the end of
// src/game.rs for the time being, where it can see what is private there.
function test(rust) {
  fresh();
  const file = 'src/game.rs';
  const before = fs.readFileSync(file);
  let result;
  try {
    fs.appendFileSync(file, `\n#[cfg(test)]\nmod red_check {\n${rust}\n}\n`);
    result = spawnSync('cargo', ['test', '--release', '--quiet'], { stdio: 'inherit' });
  } finally {
    fs.writeFileSync(file, before);
  }
  if (result.error) throw result.error;
  console.log(result.status === 0 ? 'passed' : 'not yet: the lines above say what is wrong');
  process.exit(result.status === 0 ? 0 : 1);
}

module.exports = { fresh, test };
