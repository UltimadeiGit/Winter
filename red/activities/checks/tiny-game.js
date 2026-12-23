// Checks [[activity:make-tiny-game]]: the rules are sound, the tests pass, a script
// plays the game to its end, and doing nothing doesn't.
//   node red/activities/checks/tiny-game.js FOLDER
'use strict';
const fs = require('fs');
const path = require('path');
const { cargo, fail, gameFolder, readPng, repo } = require('./scripted.js');

const folder = gameFolder();
const rules = fs.readdirSync(path.join(folder, 'rules')).filter((n) => n.endsWith('.grg'));
if (rules.length === 0) fail('there are no rules in rules/');
for (const name of rules) {
  const file = path.join(folder, 'rules', name);
  console.log(cargo(repo, 'run', '--quiet', '-p', 'winter-cli', '--', 'check', file).trim());
}

const tests = cargo(folder, 'test', '--quiet');
const passed = [...tests.matchAll(/(\d+) passed/g)].reduce((sum, m) => sum + Number(m[1]), 0);
console.log(`${passed} tests pass`);
if (passed < 3) fail('the starter came with 2 tests. Add one that plays your game to its end.');

const play = (script, name) => {
  const out = path.join(folder, 'out', name);
  fs.rmSync(out, { recursive: true, force: true });
  const said = cargo(folder, 'run', '--quiet', '--', 'run', script, out).trim();
  const last = said.split('\n').pop();
  const names = fs.readdirSync(out).filter((n) => n.endsWith('.png')).sort();
  return { said, last, names, pictures: names.map((n) => readPng(path.join(out, n)).pixels) };
};
const first = play('play.script', 'first');
console.log(`play.script: ${first.last}`);
if (!/^finished/i.test(first.last)) fail('after play.script, the last line printed should begin with "finished"');
if (first.names.length < 2) fail('play.script should save at least two pictures');
if (first.pictures[0].equals(first.pictures[first.pictures.length - 1])) fail('the first and last pictures are the same');

const second = play('play.script', 'second');
if (first.said !== second.said) fail(`the same script gave something else the second time: ${second.last}`);

const ends = [...fs.readFileSync(path.join(folder, 'play.script'), 'utf8').matchAll(/^\s*(\d+)\s+end/gm)];
const idle = path.join(folder, 'out/idle.script');
fs.writeFileSync(idle, `${ends[0][1]} end\n`);
const nothing = play(idle, 'idle');
console.log(`doing nothing: ${nothing.last}`);
if (/^finished/i.test(nothing.last)) fail('the game finishes by itself when nobody plays');
console.log('passed');
