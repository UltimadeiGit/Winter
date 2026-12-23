// Shared by the checks here, and a small tool of its own.
//
// horizon.grg names the engine's mesh.gm by a path relative to this repository,
// which leads nowhere from a sandbox copy. ready() writes the full path into the
// copy, found through red.toml. It does nothing where the path already works.
// It also gives the copy's files today's date. A copy made afresh keeps the old
// dates, and all copies share one Cargo target folder, so Cargo would take what
// it built from an earlier copy in the same place for up to date.
//
//   node red/activities/checks/sandbox.js              make the copy fit to run
//   node red/activities/checks/sandbox.js COMMAND...   ... and run a command in it
'use strict';
const { spawnSync } = require('child_process');
const fs = require('fs');
const path = require('path');

const RULES = 'rules/horizon.grg';
const inCopy = () => fs.existsSync('.red-sandbox.json');

function ready() {
  if (inCopy()) {
    const now = new Date();
    for (const dir of ['src', 'rules']) {
      for (const file of fs.readdirSync(dir)) fs.utimesSync(path.join(dir, file), now, now);
    }
  }
  const text = fs.readFileSync(RULES, 'utf8');
  const using = /^#using "((?:\.\.\/)+)(crates\/[^"]+)"/m.exec(text);
  if (!using || fs.existsSync(path.join('rules', using[1] + using[2]))) return;
  const engine = /^winter\s*=\s*("[^"]+")/m.exec(fs.readFileSync('red.toml', 'utf8'));
  const root = engine && path.resolve(JSON.parse(engine[1]));
  if (!root || !fs.existsSync(path.join(root, using[2]))) throw new Error('red.toml does not lead to the engine');
  const full = path.join(root, using[2]).split(path.sep).join('/');
  fs.writeFileSync(RULES, text.replace(using[0], () => `#using "${full}"`));
}

// Runs a Rust test inside the game's crate, then takes it out again. The test
// can use whatever the game's own code can: crate::world::World and the rest.
function test(rust) {
  if (!inCopy()) {
    console.error('run this from the root of a sandbox copy, not in the real game');
    process.exit(2);
  }
  ready();
  const [main, extra] = ['src/main.rs', 'src/red_check.rs'];
  const before = fs.readFileSync(main);
  let result;
  try {
    fs.writeFileSync(extra, rust);
    fs.appendFileSync(main, '\n#[cfg(test)]\nmod red_check;\n');
    const args = ['test', '--release', '--quiet', 'red_check::', '--', '--nocapture'];
    result = spawnSync('cargo', args, { stdio: 'inherit' });
  } finally {
    fs.writeFileSync(main, before);
    fs.rmSync(extra, { force: true });
  }
  if (result.error) throw result.error;
  console.log(result.status === 0 ? 'passed' : 'not yet: the lines above say what is wrong');
  process.exit(result.status === 0 ? 0 : 1);
}

module.exports = { ready, test };

if (require.main === module) {
  ready();
  const [command, ...args] = process.argv.slice(2);
  if (command) process.exit(spawnSync(command, args, { stdio: 'inherit' }).status ?? 1);
  console.log('ready');
}
