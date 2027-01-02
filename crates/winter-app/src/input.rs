//! Input as named actions, so games never deal with particular devices.

use std::collections::{BTreeMap, HashSet};

use gilrs::{Axis, GamepadId, Gilrs};
use glam::Vec2;
use winit::{event::MouseButton, keyboard::KeyCode};

use crate::sony::{SONY, Sony};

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
    /// Amount per notch of the mouse wheel. Y is rolling it away from you, X is to the right.
    Wheel(f32),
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
        let turns =
            |m: &MotionSource| !matches!(m, MotionSource::Mouse(_) | MotionSource::Wheel(_));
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

/// A finger on a touch screen, in one tick. Places are measured from the middle of the screen in
/// halves of its height, up positive, as [`winter_render::Camera::project`] has them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Touch {
    /// The same for as long as the finger is down. Another finger may have it later.
    pub id: u64,
    /// Where it landed.
    pub from: Vec2,
    /// Where it is now, or was last.
    pub at: Vec2,
    /// It landed since the last tick.
    pub began: bool,
    /// It was lifted since the last tick, which may be the same one in which it landed.
    pub ended: bool,
}

/// Every finger that is down, or was since the last tick, in the order in which they landed.
#[derive(Clone, Debug, Default)]
pub(crate) struct Fingers(Vec<Touch>);

impl Fingers {
    /// A finger has landed, or has moved if it was down already.
    pub fn touch(&mut self, id: u64, at: Vec2) {
        match self.0.iter_mut().find(|t| t.id == id && !t.ended) {
            Some(touch) => touch.at = at,
            None => self.0.push(Touch {
                id,
                from: at,
                at,
                began: true,
                ended: false,
            }),
        }
    }

    pub fn lift(&mut self, id: u64) {
        let down = self.0.iter_mut().filter(|t| t.id == id);
        down.for_each(|t| t.ended = true);
    }

    fn lift_all(&mut self) {
        self.0.iter_mut().for_each(|t| t.ended = true);
    }

    fn next_tick(&mut self) {
        self.0.retain(|t| !t.ended);
        self.0.iter_mut().for_each(|t| t.began = false);
    }
}

/// The state of every action for one tick. Asking for a name that was never
/// bound panics, since it can only be a typo.
#[derive(Clone, Debug)]
pub struct Input {
    actions: BTreeMap<&'static str, Action>,
    axes: BTreeMap<&'static str, Vec2>,
    motions: BTreeMap<&'static str, Vec2>,
    pub(crate) fingers: Fingers,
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
            fingers: Fingers::default(),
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

    /// Every finger on a touch screen in this tick, in the order in which they landed. Only a
    /// tick's `input` has them, and no single device does.
    pub fn touches(&self) -> &[Touch] {
        &self.fingers.0
    }

    /// Clears what lasts a single tick, leaving what is held. A game only needs this, and
    /// those after it, for an input that it makes itself, such as of fingers.
    pub fn next_tick(&mut self) {
        for action in self.actions.values_mut() {
            action.pressed = false;
            action.released = false;
        }
        self.motions.values_mut().for_each(|m| *m = Vec2::ZERO);
        self.fingers.next_tick();
    }

    /// Whether an action is held from now on, and whether it was `tapped` since the last tick,
    /// however briefly. Returns false if there is none by that name.
    pub fn set_held(&mut self, name: &str, held: bool, tapped: bool) -> bool {
        let Some(action) = self.actions.get_mut(name) else {
            return false;
        };
        action.pressed |= tapped || (held && !action.held);
        action.released |= !held && (action.held || tapped);
        action.held = held;
        true
    }

    /// Holds an axis in a direction until told otherwise. Returns false if there is none by that
    /// name.
    pub fn set_axis(&mut self, name: &str, value: Vec2) -> bool {
        // What was cut down once can still be a rounding error too long, and a script that was written from
        // what a player did has to give exactly that again.
        let value = match value.length() > 1.0 + 1e-6 {
            true => value.clamp_length_max(1.0),
            false => value,
        };
        self.axes.get_mut(name).map(|axis| *axis = value).is_some()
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

/// The number of the keyboard and mouse. Gamepads come after it, in the order they were first
/// seen, and one that is plugged in again keeps its number.
const DESK: usize = 0;

/// What a gamepad is known by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pad {
    Plain(GamepadId),
    Sony(usize),
}

/// The state of the actual devices.
pub(crate) struct Devices {
    /// By the number of the device.
    down: HashSet<(usize, Button)>,
    /// Pressed since the last tick, whether or not still down.
    tapped: HashSet<(usize, Button)>,
    mouse: Vec2,
    /// Notches the wheel has turned since the last tick.
    wheel: Vec2,
    pads: Option<Gilrs>,
    sony: Option<Sony>,
    known: Vec<Pad>,
    pub fingers: Fingers,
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
            wheel: Vec2::ZERO,
            pads,
            sony: Sony::look(),
            known: Vec::new(),
            fingers: Fingers::default(),
        }
    }

    /// A key or a button of the mouse.
    pub fn button(&mut self, button: Button, down: bool) {
        self.change(DESK, button, down);
    }

    fn change(&mut self, device: usize, button: Button, down: bool) {
        if down {
            if self.down.insert((device, button)) {
                self.tapped.insert((device, button));
            }
        } else {
            self.down.remove(&(device, button));
        }
    }

    fn number(&mut self, pad: Pad) -> usize {
        let found = self.known.iter().position(|p| *p == pad);
        found.unwrap_or_else(|| {
            self.known.push(pad);
            self.known.len() - 1
        }) + 1
    }

    pub fn move_mouse(&mut self, pixels: Vec2) {
        self.mouse += pixels;
    }

    pub fn turn_wheel(&mut self, notches: Vec2) {
        self.wheel += notches;
    }

    /// Lets go of everything, for when the window loses focus.
    pub fn release_all(&mut self) {
        self.down.clear();
        self.fingers.lift_all();
    }

    pub fn poll_pads(&mut self) {
        // Known from the start, as a stick may be all that is ever touched.
        for pad in 0..self.sony.as_ref().map_or(0, Sony::count) {
            self.number(Pad::Sony(pad));
        }
        let sony: Vec<_> = self
            .sony
            .iter()
            .flat_map(|s| s.changes.try_iter())
            .collect();
        for (pad, button, down) in sony {
            let device = self.number(Pad::Sony(pad));
            self.change(device, Button::Pad(button), down);
        }
        let Some(pads) = &mut self.pads else { return };
        let mut changes = Vec::new();
        while let Some(event) = pads.next_event() {
            match event.event {
                gilrs::EventType::ButtonPressed(b, _) => changes.push((event.id, Some((b, true)))),
                gilrs::EventType::ButtonReleased(b, _) => {
                    changes.push((event.id, Some((b, false))));
                }
                gilrs::EventType::Connected => {
                    println!("gamepad connected: {}", pads.gamepad(event.id).name());
                }
                gilrs::EventType::Disconnected => changes.push((event.id, None)),
                _ => {}
            }
        }
        // Windows may offer a Sony controller here, too. Linux offers them only here.
        let read_there = self.sony.is_some();
        let twice = |id| read_there && pads.gamepad(id).vendor_id() == Some(SONY);
        let connected = pads.gamepads().map(|(id, _)| id);
        let connected: Vec<_> = connected.filter(|id| !twice(*id)).collect();
        changes.retain(|(id, _)| !twice(*id));
        for id in connected {
            self.number(Pad::Plain(id));
        }
        for (id, change) in changes {
            let device = self.number(Pad::Plain(id));
            match change {
                Some((button, down)) => self.change(device, Button::Pad(button), down),
                None => self.down.retain(|(d, _)| *d != device),
            }
        }
    }

    /// Fills in `input` for the next tick, and what each device does by itself, using up taps
    /// and mouse movement.
    pub fn read(
        &mut self,
        bindings: &Bindings,
        input: &mut Input,
        each: &mut Vec<Input>,
        seconds: f32,
    ) {
        each.resize_with(self.known.len() + 1, || Input::new(bindings));
        self.fill(None, bindings, input, seconds);
        input.fingers = self.fingers.clone();
        for (device, input) in each.iter_mut().enumerate() {
            self.fill(Some(device), bindings, input, seconds);
        }
        self.tapped.clear();
        self.fingers.next_tick();
        self.mouse = Vec2::ZERO;
        self.wheel = Vec2::ZERO;
    }

    /// What one device does, or all of them together.
    fn fill(&self, only: Option<usize>, bindings: &Bindings, input: &mut Input, seconds: f32) {
        input.next_tick();
        let devices = only.map_or(0..self.known.len() + 1, |d| d..d + 1);
        let any = |set: &HashSet<_>, b: &Button| devices.clone().any(|d| set.contains(&(d, *b)));
        for (name, buttons) in &bindings.actions {
            let held = buttons.iter().any(|b| any(&self.down, b));
            let tapped = buttons.iter().any(|b| any(&self.tapped, b));
            input.set_held(name, held, tapped);
        }
        let [left, right] = [
            [Axis::LeftStickX, Axis::LeftStickY],
            [Axis::RightStickX, Axis::RightStickY],
        ]
        .map(|axes| self.stick(only, axes));
        let [mouse, wheel] = if devices.contains(&DESK) {
            [self.mouse, self.wheel]
        } else {
            [Vec2::ZERO; 2]
        };
        for (name, sources) in &bindings.axes {
            let value = sources.iter().map(|source| match *source {
                AxisSource::Keys {
                    up,
                    down,
                    left,
                    right,
                } => {
                    let key = |k| f32::from(any(&self.down, &Button::Key(k)));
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
                MotionSource::Mouse(scale) => mouse * Vec2::new(scale, -scale),
                MotionSource::Wheel(scale) => wheel * scale,
                MotionSource::LeftStick(speed) => left * speed * seconds,
                MotionSource::RightStick(speed) => right * speed * seconds,
            });
            input.add_motion(name, value.sum());
        }
    }

    /// The most tilted stick of one gamepad or of all, ignoring small wobbles at rest.
    fn stick(&self, only: Option<usize>, [x, y]: [Axis; 2]) -> Vec2 {
        const DEAD_ZONE: f32 = 0.15;
        let chosen = self
            .known
            .iter()
            .enumerate()
            .filter(|(i, _)| only.is_none_or(|device| device == i + 1));
        let tilt = chosen
            .map(|(_, pad)| match pad {
                Pad::Plain(id) => {
                    let pad = self.pads.as_ref().and_then(|p| p.connected_gamepad(*id));
                    pad.map_or(Vec2::ZERO, |p| Vec2::new(p.value(x), p.value(y)))
                }
                Pad::Sony(number) => {
                    let sony = self.sony.as_ref().expect("it was seen there");
                    sony.tilt(*number)[usize::from(x == Axis::RightStickX)]
                }
            })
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
            wheel: Vec2::ZERO,
            pads: None,
            sony: None,
            known: Vec::new(),
            fingers: Fingers::default(),
        };
        (bindings, input, devices)
    }

    #[test]
    fn an_axis_that_was_cut_down_stays_as_it_is() {
        let (_, mut input, _) = setup();
        for i in 0..1000 {
            input.set_axis("move", Vec2::from_angle(i as f32) * 1.4);
            let once = input.axis("move");
            assert!((once.length() - 1.0).abs() < 1e-6);
            input.set_axis("move", once);
            assert_eq!(input.axis("move"), once);
        }
    }

    #[test]
    fn a_tap_between_ticks_is_not_lost() {
        let (bindings, mut input, mut devices) = setup();
        let mut each = Vec::new();
        devices.button(JUMP, true);
        devices.button(JUMP, false);
        devices.read(&bindings, &mut input, &mut each, 0.01);
        assert!(input.pressed("jump") && input.released("jump") && !input.held("jump"));
        devices.read(&bindings, &mut input, &mut each, 0.01);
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
        let mut each = Vec::new();
        devices.button(south, true);
        devices.read(&bindings, &mut input, &mut each, 0.01);
        assert!(input.pressed("jump") && input.held("jump"));
    }

    #[test]
    fn devices_can_be_told_apart() {
        let (bindings, mut input, mut devices) = setup();
        let mut each = Vec::new();
        let bindings = bindings.action("jump", &[JUMP, Button::Pad(gilrs::Button::South)]);
        let [first, second] = [7, 3].map(|n| devices.number(Pad::Sony(n)));
        assert_eq!([first, second], [1, 2]);
        assert_eq!(devices.number(Pad::Sony(7)), first);
        devices.change(second, Button::Pad(gilrs::Button::South), true);
        devices.move_mouse(Vec2::X);
        devices.sony = Some(Sony::none());
        devices.read(&bindings, &mut input, &mut each, 0.01);
        assert!(input.pressed("jump"));
        let jumps: Vec<_> = each.iter().map(|i| i.pressed("jump")).collect();
        assert_eq!(jumps, [false, false, true]);
        let looks: Vec<_> = each.iter().map(|i| i.motion("look").x > 0.0).collect();
        assert_eq!(looks, [true, false, false]);
    }

    #[test]
    fn a_sony_pad_counts_before_any_button_is_pressed() {
        let bindings = Bindings::default().axis("move", &[AxisSource::LeftStick]);
        let (mut input, mut devices) = (Input::new(&bindings), setup().2);
        let mut each = Vec::new();
        devices.sony = Some(Sony::tilted(&[[Vec2::ZERO; 2], [Vec2::Y, Vec2::ZERO]]));
        devices.poll_pads();
        devices.read(&bindings, &mut input, &mut each, 0.01);
        assert_eq!(input.axis("move"), Vec2::Y);
        let moves: Vec<_> = each.iter().map(|i| i.axis("move")).collect();
        assert_eq!(moves, [Vec2::ZERO, Vec2::ZERO, Vec2::Y]);
    }

    #[test]
    fn holding_presses_once() {
        let (bindings, mut input, mut devices) = setup();
        let mut each = Vec::new();
        devices.button(JUMP, true);
        devices.read(&bindings, &mut input, &mut each, 0.01);
        assert!(input.pressed("jump") && input.held("jump"));
        // Key repeat sends the press again.
        devices.button(JUMP, true);
        devices.read(&bindings, &mut input, &mut each, 0.01);
        assert!(!input.pressed("jump") && input.held("jump"));
        devices.button(JUMP, false);
        devices.read(&bindings, &mut input, &mut each, 0.01);
        assert!(input.released("jump") && !input.held("jump"));
    }

    #[test]
    fn diagonals_are_no_faster_and_mouse_movement_is_used_once() {
        let (bindings, mut input, mut devices) = setup();
        let mut each = Vec::new();
        devices.button(Button::Key(KeyCode::KeyW), true);
        devices.button(Button::Key(KeyCode::KeyD), true);
        devices.move_mouse(Vec2::new(4.0, 2.0));
        devices.read(&bindings, &mut input, &mut each, 0.01);
        assert!((input.axis("move").length() - 1.0).abs() < 1e-6);
        assert_eq!(input.motion("look"), Vec2::new(2.0, -1.0));
        devices.read(&bindings, &mut input, &mut each, 0.01);
        assert_eq!(input.motion("look"), Vec2::ZERO);
    }

    #[test]
    fn the_wheel_turns_once_and_only_on_the_desk() {
        let (bindings, _, mut devices) = setup();
        let bindings = bindings.motion("zoom", &[MotionSource::Wheel(2.0)]);
        assert!(bindings.beyond_gamepads().contains(&"zoom"));
        let mut input = Input::new(&bindings);
        let mut each = Vec::new();
        devices.number(Pad::Sony(0));
        devices.sony = Some(Sony::none());
        devices.turn_wheel(Vec2::new(0.0, 1.0));
        devices.turn_wheel(Vec2::new(0.5, 1.0));
        devices.read(&bindings, &mut input, &mut each, 0.01);
        assert_eq!(input.motion("zoom"), Vec2::new(1.0, 4.0));
        let zooms: Vec<_> = each.iter().map(|i| i.motion("zoom")).collect();
        assert_eq!(zooms, [Vec2::new(1.0, 4.0), Vec2::ZERO]);
        devices.read(&bindings, &mut input, &mut each, 0.01);
        assert_eq!(input.motion("zoom"), Vec2::ZERO);
    }

    #[test]
    #[should_panic(expected = "nothing is bound to 'jmup'")]
    fn a_misspelt_action_is_reported() {
        setup().1.held("jmup");
    }
}
