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
//! 61  motion zoom 0 3    # also a motion bound to the wheel, already scaled
//! 70  tap 1/jump         # on the first gamepad, where 0 is the keyboard and mouse
//! 80  touch 0 1.2 -0.5   # finger 0 lands there, or moves there, as `Touch::at` has it
//! 85  lift 0             # and is lifted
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
    Touch(u64, Vec2),
    Lift(u64),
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
            let finger = |id: &str| -> Result<u64, Error> {
                id.parse().map_err(|_| fail("needs the number of a finger"))
            };
            let step = match *words {
                ["press", name] => Step::Press(name.into()),
                ["release", name] => Step::Release(name.into()),
                ["tap", name] => Step::Tap(name.into()),
                ["axis", name, x, y] => Step::Axis(name.into(), pair(x, y)?),
                ["motion", name, x, y] => Step::Motion(name.into(), pair(x, y)?),
                ["touch", id, x, y] => Step::Touch(finger(id)?, pair(x, y)?),
                ["lift", id] => Step::Lift(finger(id)?),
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

    /// How many devices it plays on.
    pub(crate) fn devices(&self) -> usize {
        let used = self.steps.iter().filter_map(|(_, s)| s.name());
        used.map(|name| split(name).0 + 1).max().unwrap_or(1)
    }

    /// Updates the input for a tick. Returns the pictures to take after it.
    pub(crate) fn play(&self, tick: u64, input: &mut Input, each: &mut [Input]) -> Vec<PathBuf> {
        input.next_tick();
        each.iter_mut().for_each(Input::next_tick);
        let first = self.steps.partition_point(|(t, _)| *t < tick);
        let mut shots = Vec::new();
        for (_, step) in self.steps[first..].iter().take_while(|(t, _)| *t == tick) {
            match step {
                Step::Shot(path) => shots.push(path.clone()),
                Step::Touch(..) | Step::Lift(_) => {
                    apply(step, input);
                }
                step => {
                    let (device, name) =
                        split(step.name().expect("only pictures and fingers have none"));
                    apply(step, &mut each[device]);
                    // All together, as real devices are: whatever any of them holds is
                    // held, and of the gamepads the most tilted stick counts.
                    match step {
                        Step::Axis(..) if each.len() > 1 => {
                            let tilts = each.iter().map(|one| one.axis(name));
                            let pads = tilts.clone().skip(1);
                            let most = pads.max_by(|a, b| a.length().total_cmp(&b.length()));
                            let desk = tilts.take(1).sum::<Vec2>();
                            input.set_axis(name, desk + most.unwrap_or_default());
                        }
                        Step::Axis(..) | Step::Motion(..) => {
                            apply(step, input);
                        }
                        _ => {
                            let held = each.iter().any(|one| one.held(name));
                            input.set_held(name, held, matches!(step, Step::Tap(_)));
                        }
                    }
                }
            }
        }
        shots
    }
}

impl Step {
    fn name(&self) -> Option<&str> {
        match self {
            Self::Press(name) | Self::Release(name) | Self::Tap(name) => Some(name),
            Self::Axis(name, _) | Self::Motion(name, _) => Some(name),
            Self::Touch(..) | Self::Lift(_) | Self::Shot(_) => None,
        }
    }
}

/// The number of the device, which may stand before a name, and the name itself.
fn split(name: &str) -> (usize, &str) {
    let parts = name.split_once('/');
    let parts = parts.and_then(|(device, name)| Some((device.parse().ok()?, name)));
    parts.unwrap_or((0, name))
}

/// Returns false if the name is not bound.
fn apply(step: &Step, input: &mut Input) -> bool {
    match step {
        Step::Press(name) => input.set_held(split(name).1, true, false),
        Step::Release(name) => input.set_held(split(name).1, false, false),
        Step::Tap(name) => input.set_held(split(name).1, false, true),
        Step::Axis(name, value) => input.set_axis(split(name).1, *value),
        Step::Motion(name, value) => input.add_motion(split(name).1, *value),
        Step::Touch(id, at) => {
            input.fingers.touch(*id, *at);
            true
        }
        Step::Lift(id) => {
            input.fingers.lift(*id);
            true
        }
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
        let mut each = vec![input.clone()];
        let mut seen = Vec::new();
        for tick in 0..script.end() {
            let shots = script.play(tick, &mut input, &mut each);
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
    fn plays_on_several_devices() {
        let script = Script::parse("0 tap 2/jump\n0 axis move 1 0\n1 end", &bindings()).unwrap();
        let mut input = Input::new(&bindings());
        let mut each = vec![input.clone(); script.devices()];
        script.play(0, &mut input, &mut each);
        let seen: Vec<_> = each
            .iter()
            .map(|i| (i.pressed("jump"), i.axis("move").x))
            .collect();
        assert_eq!(seen, [(false, 1.0), (false, 0.0), (true, 0.0)]);
        assert!(input.pressed("jump"));
    }

    #[test]
    fn what_one_device_holds_stays_held_when_another_lets_go() {
        let text = "0 press jump\n0 axis move 0 1\n0 axis 2/move 0.5 0\n1 press 1/jump\n\
                    1 axis 1/move 1 0\n2 release 1/jump\n2 axis 1/move 0 0\n3 tap 1/jump\n\
                    4 release jump\n4 axis move 0 0\n5 end";
        let script = Script::parse(text, &bindings()).unwrap();
        let mut input = Input::new(&bindings());
        let mut each = vec![input.clone(); script.devices()];
        let seen: Vec<_> = (0..script.end())
            .map(|tick| {
                script.play(tick, &mut input, &mut each);
                let jump = [
                    input.pressed("jump"),
                    input.held("jump"),
                    input.released("jump"),
                ];
                (jump, input.axis("move"))
            })
            .collect();
        let (no, yes) = (false, true);
        // Of the gamepads, the stick that is tilted most counts.
        let (keys, half) = (Vec2::Y, Vec2::new(0.5, 0.0));
        assert_eq!(
            seen,
            [
                ([yes, yes, no], (keys + half).normalize()),
                ([no, yes, no], Vec2::ONE.normalize()),
                ([no, yes, no], (keys + half).normalize()),
                ([yes, yes, no], (keys + half).normalize()),
                ([no, no, yes], half),
            ]
        );
    }

    #[test]
    fn fingers_land_move_and_lift() {
        let text = "0 touch 3 1 0\n1 touch 3 1 0.5\n2 lift 3\n2 touch 3 -1 0\n2 lift 3\n4 end";
        let script = Script::parse(text, &bindings()).unwrap();
        let mut input = Input::new(&bindings());
        let mut each = vec![input.clone()];
        let seen: Vec<Vec<_>> = (0..script.end())
            .map(|tick| {
                script.play(tick, &mut input, &mut each);
                let touches = input.touches().iter();
                touches
                    .map(|t| (t.from.x, t.at.y, t.began, t.ended))
                    .collect()
            })
            .collect();
        // One that lands and is lifted between two ticks is there for one, and isn't the one before it
        // though it has the same number.
        let last = vec![(1.0, 0.5, false, true), (-1.0, 0.0, true, true)];
        let (lands, moves) = ((1.0, 0.0, true, false), (1.0, 0.5, false, false));
        assert_eq!(seen, [vec![lands], vec![moves], last, vec![]]);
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
