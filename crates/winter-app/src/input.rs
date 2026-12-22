//! Input as named actions, so games never deal with particular devices.

use std::collections::{BTreeMap, HashSet};

use gilrs::{Axis, Gilrs};
use glam::Vec2;
use winit::{event::MouseButton, keyboard::KeyCode};

use crate::sony::Sony;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Button {
    Key(KeyCode),
    Mouse(MouseButton),
    Pad(gilrs::Button),
}

/// Something that can be held in a direction.
#[derive(Clone, Copy, Debug)]
pub enum AxisSource {
    Keys {
        up: KeyCode,
        down: KeyCode,
        left: KeyCode,
        right: KeyCode,
    },
    LeftStick,
    RightStick,
}

/// Something that can turn or push by an amount.
#[derive(Clone, Copy, Debug)]
pub enum MotionSource {
    /// Amount per pixel moved.
    Mouse(f32),
    /// Amount per second when fully tilted.
    LeftStick(f32),
    RightStick(f32),
}

/// Which devices drive each action.
#[derive(Clone, Debug, Default)]
pub struct Bindings {
    actions: BTreeMap<&'static str, Vec<Button>>,
    axes: BTreeMap<&'static str, Vec<AxisSource>>,
    motions: BTreeMap<&'static str, Vec<MotionSource>>,
}

impl Bindings {
    /// Something pressed, such as a jump.
    pub fn action(mut self, name: &'static str, buttons: &[Button]) -> Self {
        self.actions.insert(name, buttons.to_vec());
        self
    }

    /// A direction held, no longer than 1. X is right and Y is up.
    pub fn axis(mut self, name: &'static str, sources: &[AxisSource]) -> Self {
        self.axes.insert(name, sources.to_vec());
        self
    }

    /// An amount moved since the last tick, such as turning a camera.
    pub fn motion(mut self, name: &'static str, sources: &[MotionSource]) -> Self {
        self.motions.insert(name, sources.to_vec());
        self
    }
}

impl Bindings {
    /// What cannot be done with a gamepad, which a game should have none of.
    pub fn beyond_gamepads(&self) -> Vec<&'static str> {
        let on_pad = |b: &Button| matches!(b, Button::Pad(_));
        let actions = self.actions.iter().filter(|(_, on)| !on.iter().any(on_pad));
        let stick = |a: &AxisSource| !matches!(a, AxisSource::Keys { .. });
        let axes = self.axes.iter().filter(|(_, on)| !on.iter().any(stick));
        let turns = |m: &MotionSource| !matches!(m, MotionSource::Mouse(_));
        let motions = self.motions.iter().filter(|(_, on)| !on.iter().any(turns));
        let names = actions.map(|(n, _)| *n).chain(axes.map(|(n, _)| *n));
        names.chain(motions.map(|(n, _)| *n)).collect()
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Action {
    held: bool,
    pressed: bool,
    released: bool,
}

/// The state of every action for one tick. Asking for a name that was never
/// bound panics, since it can only be a typo.
#[derive(Clone, Debug)]
pub struct Input {
    actions: BTreeMap<&'static str, Action>,
    axes: BTreeMap<&'static str, Vec2>,
    motions: BTreeMap<&'static str, Vec2>,
}

impl Input {
    pub fn new(bindings: &Bindings) -> Self {
        Self {
            actions: bindings
                .actions
                .keys()
                .map(|&k| (k, Action::default()))
                .collect(),
            axes: bindings.axes.keys().map(|&k| (k, Vec2::ZERO)).collect(),
            motions: bindings.motions.keys().map(|&k| (k, Vec2::ZERO)).collect(),
        }
    }

    pub fn held(&self, action: &str) -> bool {
        find(&self.actions, action).held
    }

    /// True for the one tick in which the action began, even if it was let go
    /// again before that tick ran.
    pub fn pressed(&self, action: &str) -> bool {
        find(&self.actions, action).pressed
    }

    pub fn released(&self, action: &str) -> bool {
        find(&self.actions, action).released
    }

    pub fn axis(&self, name: &str) -> Vec2 {
        find(&self.axes, name)
    }

    pub fn motion(&self, name: &str) -> Vec2 {
        find(&self.motions, name)
    }

    /// Clears what lasts a single tick, leaving what is held.
    pub(crate) fn next_tick(&mut self) {
        for action in self.actions.values_mut() {
            action.pressed = false;
            action.released = false;
        }
        self.motions.values_mut().for_each(|m| *m = Vec2::ZERO);
    }

    pub(crate) fn set_held(&mut self, name: &str, held: bool, tapped: bool) -> bool {
        let Some(action) = self.actions.get_mut(name) else {
            return false;
        };
        action.pressed |= tapped || (held && !action.held);
        action.released |= !held && (action.held || tapped);
        action.held = held;
        true
    }

    pub(crate) fn set_axis(&mut self, name: &str, value: Vec2) -> bool {
        self.axes
            .get_mut(name)
            .map(|axis| *axis = value.clamp_length_max(1.0))
            .is_some()
    }

    pub(crate) fn add_motion(&mut self, name: &str, value: Vec2) -> bool {
        self.motions
            .get_mut(name)
            .map(|motion| *motion += value)
            .is_some()
    }
}

fn find<T: Copy>(map: &BTreeMap<&'static str, T>, name: &str) -> T {
    *map.get(name)
        .unwrap_or_else(|| panic!("nothing is bound to '{name}'"))
}

/// The state of the actual devices.
pub(crate) struct Devices {
    down: HashSet<Button>,
    /// Pressed since the last tick, whether or not still down.
    tapped: HashSet<Button>,
    mouse: Vec2,
    pads: Option<Gilrs>,
    sony: Option<Sony>,
}

impl Devices {
    pub fn new() -> Self {
        // Without gamepad support the keyboard and mouse still work.
        let pads = Gilrs::new()
            .inspect_err(|e| eprintln!("gamepads unavailable: {e}"))
            .ok();
        for (_, pad) in pads.iter().flat_map(Gilrs::gamepads) {
            println!("gamepad ready: {}", pad.name());
        }
        Self {
            down: HashSet::new(),
            tapped: HashSet::new(),
            mouse: Vec2::ZERO,
            pads,
            sony: Some(Sony::new()),
        }
    }

    pub fn button(&mut self, button: Button, down: bool) {
        if down {
            if self.down.insert(button) {
                self.tapped.insert(button);
            }
        } else {
            self.down.remove(&button);
        }
    }

    pub fn move_mouse(&mut self, pixels: Vec2) {
        self.mouse += pixels;
    }

    /// Lets go of everything, for when the window loses focus.
    pub fn release_all(&mut self) {
        self.down.clear();
    }

    pub fn poll_pads(&mut self) {
        let sony: Vec<_> = self
            .sony
            .iter()
            .flat_map(|s| s.changes.try_iter())
            .collect();
        for (button, down) in sony {
            self.button(Button::Pad(button), down);
        }
        let Some(pads) = &mut self.pads else { return };
        let mut changes = Vec::new();
        while let Some(event) = pads.next_event() {
            match event.event {
                gilrs::EventType::ButtonPressed(b, _) => changes.push((b, true)),
                gilrs::EventType::ButtonReleased(b, _) => changes.push((b, false)),
                gilrs::EventType::Connected => {
                    println!("gamepad connected: {}", pads.gamepad(event.id).name());
                }
                gilrs::EventType::Disconnected => {
                    self.down.retain(|b| !matches!(b, Button::Pad(_)));
                }
                _ => {}
            }
        }
        for (button, down) in changes {
            self.button(Button::Pad(button), down);
        }
    }

    /// Fills in `input` for the next tick, using up taps and mouse movement.
    pub fn read(&mut self, bindings: &Bindings, input: &mut Input, seconds: f32) {
        input.next_tick();
        for (name, buttons) in &bindings.actions {
            let held = buttons.iter().any(|b| self.down.contains(b));
            let tapped = buttons.iter().any(|b| self.tapped.contains(b));
            input.set_held(name, held, tapped);
        }
        let left = self.stick(Axis::LeftStickX, Axis::LeftStickY);
        let right = self.stick(Axis::RightStickX, Axis::RightStickY);
        for (name, sources) in &bindings.axes {
            let value = sources.iter().map(|source| match *source {
                AxisSource::Keys {
                    up,
                    down,
                    left,
                    right,
                } => {
                    let key = |k| f32::from(self.down.contains(&Button::Key(k)));
                    Vec2::new(key(right) - key(left), key(up) - key(down))
                }
                AxisSource::LeftStick => left,
                AxisSource::RightStick => right,
            });
            input.set_axis(name, value.sum());
        }
        for (name, sources) in &bindings.motions {
            let value = sources.iter().map(|source| match *source {
                // Screens measure downwards.
                MotionSource::Mouse(scale) => self.mouse * Vec2::new(scale, -scale),
                MotionSource::LeftStick(speed) => left * speed * seconds,
                MotionSource::RightStick(speed) => right * speed * seconds,
            });
            input.add_motion(name, value.sum());
        }
        self.tapped.clear();
        self.mouse = Vec2::ZERO;
    }

    /// The most tilted stick of any gamepad, ignoring small wobbles at rest.
    fn stick(&self, x: Axis, y: Axis) -> Vec2 {
        const DEAD_ZONE: f32 = 0.15;
        let pads = self.pads.iter().flat_map(|pads| pads.gamepads());
        let tilt = pads
            .map(|(_, pad)| Vec2::new(pad.value(x), pad.value(y)))
            .chain(self.sony.iter().map(|s| {
                let sticks = s.sticks.lock().expect("never panics while held");
                sticks[usize::from(x == Axis::RightStickX)]
            }))
            .max_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
            .unwrap_or_default();
        let amount = ((tilt.length() - DEAD_ZONE) / (1.0 - DEAD_ZONE)).clamp(0.0, 1.0);
        tilt.normalize_or_zero() * amount
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const JUMP: Button = Button::Key(KeyCode::Space);

    fn setup() -> (Bindings, Input, Devices) {
        let bindings = Bindings::default()
            .action("jump", &[JUMP])
            .axis(
                "move",
                &[AxisSource::Keys {
                    up: KeyCode::KeyW,
                    down: KeyCode::KeyS,
                    left: KeyCode::KeyA,
                    right: KeyCode::KeyD,
                }],
            )
            .motion("look", &[MotionSource::Mouse(0.5)]);
        let input = Input::new(&bindings);
        let devices = Devices {
            down: HashSet::new(),
            tapped: HashSet::new(),
            mouse: Vec2::ZERO,
            pads: None,
            sony: None,
        };
        (bindings, input, devices)
    }

    #[test]
    fn a_tap_between_ticks_is_not_lost() {
        let (bindings, mut input, mut devices) = setup();
        devices.button(JUMP, true);
        devices.button(JUMP, false);
        devices.read(&bindings, &mut input, 0.01);
        assert!(input.pressed("jump") && input.released("jump") && !input.held("jump"));
        devices.read(&bindings, &mut input, 0.01);
        assert!(!input.pressed("jump") && !input.released("jump"));
    }

    #[test]
    fn gamepad_buttons_work_like_keys() {
        let (bindings, _, mut devices) = setup();
        let south = Button::Pad(gilrs::Button::South);
        assert_eq!(bindings.beyond_gamepads(), ["jump", "move", "look"]);
        let bindings = bindings.action("jump", &[JUMP, south]);
        assert_eq!(bindings.beyond_gamepads(), ["move", "look"]);
        let mut input = Input::new(&bindings);
        devices.button(south, true);
        devices.read(&bindings, &mut input, 0.01);
        assert!(input.pressed("jump") && input.held("jump"));
    }

    #[test]
    fn holding_presses_once() {
        let (bindings, mut input, mut devices) = setup();
        devices.button(JUMP, true);
        devices.read(&bindings, &mut input, 0.01);
        assert!(input.pressed("jump") && input.held("jump"));
        // Key repeat sends the press again.
        devices.button(JUMP, true);
        devices.read(&bindings, &mut input, 0.01);
        assert!(!input.pressed("jump") && input.held("jump"));
        devices.button(JUMP, false);
        devices.read(&bindings, &mut input, 0.01);
        assert!(input.released("jump") && !input.held("jump"));
    }

    #[test]
    fn diagonals_are_no_faster_and_mouse_movement_is_used_once() {
        let (bindings, mut input, mut devices) = setup();
        devices.button(Button::Key(KeyCode::KeyW), true);
        devices.button(Button::Key(KeyCode::KeyD), true);
        devices.move_mouse(Vec2::new(4.0, 2.0));
        devices.read(&bindings, &mut input, 0.01);
        assert!((input.axis("move").length() - 1.0).abs() < 1e-6);
        assert_eq!(input.motion("look"), Vec2::new(2.0, -1.0));
        devices.read(&bindings, &mut input, 0.01);
        assert_eq!(input.motion("look"), Vec2::ZERO);
    }

    #[test]
    #[should_panic(expected = "nothing is bound to 'jmup'")]
    fn a_misspelt_action_is_reported() {
        setup().1.held("jmup");
    }
}
