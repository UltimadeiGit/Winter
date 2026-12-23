// Checks [[activity:make-arcsin]] in a copy made by engine-copy.js: rules can use
// Math::arcsin, and the engine's own tests still pass.
// Run from the root of Winter: node red/activities/checks/arcsin.js [FOLDER]
'use strict';
const { spawnSync } = require('child_process');
const fs = require('fs');
const os = require('os');
const path = require('path');

const copy = path.resolve(process.argv[2] || path.join(os.tmpdir(), 'winter-lesson', 'engine'));
const crate = path.join(copy, 'crates/winter-graph');
if (!fs.existsSync(crate)) {
  console.error('there is no copy in ' + copy + '. Run engine-copy.js first.');
  process.exit(2);
}
fs.writeFileSync(path.join(crate, 'examples/arcsin_check.rs'), `
use std::sync::Arc;
use winter_graph::{Engine, Program, syntax};

fn main() {
    let rules = "#using \\"m.gm\\"
        rule Go { modify { --- emit(Math::arcsin(1.0), \\" \\", Math::arcsin(0), \\" \\", Math::arcsin(-0.5)); } }";
    let source = syntax::parse(&[("r.grg", rules), ("m.gm", "node class N;")]).unwrap();
    let program = match Program::new(&source) {
        Ok(program) => Arc::new(program),
        Err(e) => return println!("{e}"),
    };
    let mut engine = Engine::new(program.clone());
    engine.apply(&mut program.new_graph(), "Go", &[]).unwrap();
    println!("{}", engine.output);
}
`);
const cargo = (...args) => spawnSync('cargo', args, { cwd: copy, encoding: 'utf8' });

const ran = cargo('run', '--quiet', '-p', 'winter-graph', '--example', 'arcsin_check');
process.stdout.write(ran.stdout + ran.stderr);
const values = ran.stdout.trim().split(' ').map(Number);
const wanted = [Math.PI / 2, 0, -Math.PI / 6];
if (ran.status !== 0 || values.length !== 3 || !values.every((v, i) => Math.abs(v - wanted[i]) < 1e-9)) {
  console.log('wanted ' + wanted.join(' '));
  process.exit(1);
}
console.log('the values are right; now the engine\'s own tests');
const tests = cargo('test', '--quiet', '-p', 'winter-graph');
if (tests.status !== 0) {
  process.stdout.write(tests.stdout + tests.stderr);
  process.exit(1);
}
console.log('passed');
