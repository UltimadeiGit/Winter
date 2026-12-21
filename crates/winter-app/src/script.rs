//! Input written down in advance, for playing without a person.
//!
//! One instruction per line, starting with the tick it happens on:
//!
//! ```text
//! 0   axis move 0 1      # hold a direction until told otherwise
//! 30  press jump
//! 45  release jump
//! 60  tap jump           # press and release in one tick
//! 60  motion look 0.5 0  # for that tick only
//! 90  shot jumping.png
//! 120 end
//! ```

use std::path::PathBuf;

use glam::Vec2;

use crate::{Bindings, Error, Input};

#[derive(Clone, Debug)]
enum Step {
    Press(String),
    Release(String),
    Tap(String),
    Axis(String, Vec2),
    Motion(String, Vec2),
    Shot(PathBuf),
}

#[derive(Clone, Debug)]
pub struct Script {
    steps: Vec<(u64, Step)>,
    end: u64,
}

impl Script {
    /// Reads a script, checking its names against the bindings.
    pub fn parse(text: &str, bindings: &Bindings) -> Result<Self, Error> {
        let mut steps = Vec::new();
        let mut end = None;
        for (i, line) in text.lines().enumerate() {
            let words: Vec<_> = line
                .split('#')
                .next()
                .unwrap_or("")
                .split_whitespace()
                .collect();
            let fail = |why: &str| Error::from(format!("script line {}: {why}", i + 1));
            let [tick, words @ ..] = words.as_slice() else {
                continue;
            };
            let tick: u64 = tick
                .parse()
                .map_err(|_| fail("must start with a tick number"))?;
            if steps.last().is_some_and(|(last, _)| *last > tick) || end.is_some() {
                return Err(fail("is out of order"));
            }
            let pair = |x: &str, y: &str| -> Result<Vec2, Error> {
                let number = |v: &str| v.parse().map_err(|_| fail("needs two numbers"));
                Ok(Vec2::new(number(x)?, number(y)?))
            };
            let step = match *words {
                ["press", name] => Step::Press(name.into()),
                ["release", name] => Step::Release(name.into()),
                ["tap", name] => Step::Tap(name.into()),
                ["axis", name, x, y] => Step::Axis(name.into(), pair(x, y)?),
                ["motion", name, x, y] => Step::Motion(name.into(), pair(x, y)?),
                ["shot", path] => Step::Shot(path.into()),
                ["end"] => {
                    end = Some(tick);
                    continue;
                }
                _ => return Err(fail("is not an instruction")),
            };
            if !apply(&step, &mut Input::new(bindings)) {
                return Err(fail("names something that is not bound"));
            }
            steps.push((tick, step));
        }
        let end = end.ok_or("the script has no 'end'")?;
        Ok(Self { steps, end })
    }

    pub fn end(&self) -> u64 {
        self.end
    }

    /// Updates the input for a tick. Returns the pictures to take after it.
    pub(crate) fn play(&self, tick: u64, input: &mut Input) -> Vec<PathBuf> {
        input.next_tick();
        let first = self.steps.partition_point(|(t, _)| *t < tick);
        let mut shots = Vec::new();
        for (_, step) in self.steps[first..].iter().take_while(|(t, _)| *t == tick) {
            match step {
                Step::Shot(path) => shots.push(path.clone()),
                step => _ = apply(step, input),
            }
        }
        shots
    }
}

/// Returns false if the name is not bound.
fn apply(step: &Step, input: &mut Input) -> bool {
    match step {
        Step::Press(name) => input.set_held(name, true, false),
        Step::Release(name) => input.set_held(name, false, false),
        Step::Tap(name) => input.set_held(name, false, true),
        Step::Axis(name, value) => input.set_axis(name, *value),
        Step::Motion(name, value) => input.add_motion(name, *value),
        Step::Shot(_) => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bindings() -> Bindings {
        Bindings::default().action("jump", &[]).axis("move", &[])
    }

    #[test]
    fn plays_back_in_order() {
        let text =
            "0 axis move 0 1 # go\n\n2 press jump\n4 release jump\n4 shot a.png\n5 tap jump\n6 end";
        let script = Script::parse(text, &bindings()).unwrap();
        let mut input = Input::new(&bindings());
        let mut seen = Vec::new();
        for tick in 0..script.end() {
            let shots = script.play(tick, &mut input);
            assert_eq!(shots.len(), usize::from(tick == 4));
            assert_eq!(input.axis("move"), Vec2::Y);
            seen.push((
                input.pressed("jump"),
                input.held("jump"),
                input.released("jump"),
            ));
        }
        let (no, yes) = (false, true);
        assert_eq!(
            seen[1..],
            [
                (no, no, no),
                (yes, yes, no),
                (no, yes, no),
                (no, no, yes),
                (yes, no, yes)
            ]
        );
    }

    #[test]
    fn mistakes_are_reported_by_line() {
        for (text, expected) in [
            (
                "0 tap jmup\n1 end",
                "line 1: names something that is not bound",
            ),
            ("5 tap jump\n1 end", "line 2: is out of order"),
            ("0 leap\n1 end", "line 1: is not an instruction"),
            ("0 axis move 1 up\n1 end", "line 1: needs two numbers"),
            ("0 tap jump", "no 'end'"),
        ] {
            let error = Script::parse(text, &bindings()).unwrap_err().to_string();
            assert!(error.contains(expected), "{error}");
        }
    }
}
