// Copies crates/winter-graph into a workspace of its own, to change it freely.
// Run from the root of Winter: node red/activities/checks/engine-copy.js [FOLDER]
'use strict';
const fs = require('fs');
const os = require('os');
const path = require('path');

const from = path.resolve(__dirname, '../../..');
const to = path.resolve(process.argv[2] || path.join(os.tmpdir(), 'winter-lesson', 'engine'));
const inside = path.relative(from, to);
if (!inside.startsWith('..') && !path.isAbsolute(inside)) {
  console.error('choose a folder outside of ' + from);
  process.exit(2);
}
if (fs.existsSync(to)) {
  console.error(to + ' is there already. Go on working in it, or delete it to start again.');
  process.exit(2);
}
fs.cpSync(path.join(from, 'crates/winter-graph'), path.join(to, 'crates/winter-graph'), { recursive: true });
const root = fs.readFileSync(path.join(from, 'Cargo.toml'), 'utf8');
const { index } = /^\[workspace\.dependencies\]/m.exec(root);
fs.writeFileSync(path.join(to, 'Cargo.toml'), root.slice(0, index).replace(/, "demos\/\*"/, ''));
console.log('copied to ' + to);
