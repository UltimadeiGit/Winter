// Checks [[activity:modify-hint]]: asks for a hint on page 4, folds while it is being
// thought about, and compares any hint shown afterwards with a fresh answer.
// It has to look inside the game, so it adds a test to src/game.rs and takes it out again.
// Run from the root of a sandbox copy of crease: node red/activities/checks/hint.js
'use strict';
const { spawnSync } = require('child_process');
const fs = require('fs');

require('../../fresh')();
const TEST = [
  '',
  '#[cfg(test)]',
  'mod red_check {',
  '    use super::*;',
  '    use winter::app::{Config, Script, run_script};',
  '    fn play(game: &mut Crease, script: &str) {',
  '        let script = Script::parse(script, &bindings()).unwrap();',
  '        run_script(game, &script, std::path::Path::new("."), &Config::default()).unwrap();',
  '    }',
  '    fn think() {',
  '        std::thread::sleep(std::time::Duration::from_secs(4));',
  '    }',
  '    #[test]',
  '    fn hints_are_about_now() {',
  '        let mut game = Crease::new(3).unwrap();',
  '        play(&mut game, "130 end");',
  '        play(&mut game, "0 tap hint\\n2 end");',
  '        think();',
  '        play(&mut game, "2 end");',
  '        let right = game.world.solve().and_then(|m| m.first().copied());',
  '        assert_eq!(game.hint, right, "a hint should still come if nothing is folded");',
  '        let mut game = Crease::new(3).unwrap();',
  '        play(&mut game, "130 end");',
  '        play(&mut game, "0 tap hint\\n1 tap fold\\n3 end");',
  '        think();',
  '        play(&mut game, "250 end");',
  '        think();',
  '        play(&mut game, "2 end");',
  '        assert_eq!(game.world.folds.len(), 1, "the page should be folded by now");',
  '        let right = game.world.solve().and_then(|m| m.first().copied());',
  '        println!("after folding, the hint is {:?}, and the right one {:?}", game.hint, right);',
  '        assert!(game.hint.is_none() || game.hint == right, "the hint is about an old world");',
  '    }',
  '}',
  '',
].join('\n');

const file = 'src/game.rs';
const before = fs.readFileSync(file);
let run;
try {
  fs.appendFileSync(file, TEST);
  run = spawnSync('cargo', ['test', '--release', '--quiet', 'red_check', '--', '--nocapture'], { encoding: 'utf8' });
} finally {
  fs.writeFileSync(file, before);
}
const said = (run.stdout || '') + (run.stderr || '');
const ran = /1 passed/.test(said);
console.log(said.split('\n').filter((l) => /^error|hint|passed|FAILED|-->/.test(l)).join('\n'));
if (run.status === 0 && ran) {
  console.log('passed');
} else {
  process.exit(run.status === 0 ? 2 : 1);
}
