// Runs because's own test that pulls every thread of every page, and reads what it
// prints: how each page goes at first, and how it ends without each event.
// Used by the checks beside it. Runs from the root of a sandbox copy.
'use strict';
const { spawnSync } = require('child_process');
const claim = require('../../demos/here');

const TEST = 'every_scene_has_one_small_thing';

// Returns { passed, pages: [{ name, first: ['Rang.phone', ...], without: { 'Rang.phone': 'Burned.grey', ... } }] }.
module.exports = function scenes() {
  claim();
  const run = spawnSync('cargo', ['test', '--quiet', TEST, '--', '--nocapture'], { encoding: 'utf8' });
  if (run.error) throw run.error;
  const out = run.stdout + run.stderr;
  const key = (text) => (/\("(\w+)", "(\w+)"\)/.exec(text) || []).slice(1).join('.');
  const pages = [];
  for (const line of out.split(/\r?\n/)) {
    const page = /^([A-Z :']+): \[(.*)\]$/.exec(line);
    const pull = /^  without (\(.*?\)): (.*) in \d+$/.exec(line);
    if (page) {
      const first = [...page[2].matchAll(/\(("\w+", "\w+")\)/g)].map((m) => key(m[0]));
      pages.push({ name: page[1], first, without: {} });
    } else if (pull) {
      pages[pages.length - 1].without[key(pull[1])] = key(pull[2]);
    }
  }
  if (!pages.length) {
    console.log(out.trim());
    console.log('\nthe test did not get as far as telling a page: see above');
    process.exit(2);
  }
  const why = /panicked at[^\n]*\n([\s\S]*?)(?:\nnote:|\n\n|$)/.exec(out);
  return { passed: run.status === 0, why: why ? why[1].trim() : '', pages };
};
