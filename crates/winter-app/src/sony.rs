//! DualSense and DualShock 4 controllers, which Windows only offers as plain HID
//! devices. Read on a thread, so that finding one never holds up a frame.
//!
//! Linux has drivers that make plain gamepads of them, so nothing is looked for there. Nor is it on
//! Android, where programs can't read such devices.

// The tests still take reports apart there.
#![cfg_attr(any(target_os = "linux", target_os = "android"), allow(dead_code))]

use std::sync::{Arc, Mutex, mpsc};
#[cfg(not(any(target_os = "linux", target_os = "android")))]
use std::{ffi::CString, sync::Weak, thread, time::Duration};

use gilrs::Button;
use glam::Vec2;
#[cfg(not(any(target_os = "linux", target_os = "android")))]
use hidapi::{HidApi, HidDevice};

pub const SONY: u16 = 0x054C;
/// DualSense, DualSense Edge, and both versions of the DualShock 4.
const PADS: [u16; 4] = [0x0CE6, 0x0DF2, 0x05C4, 0x09CC];

const BUTTONS: [Button; 16] = [
    Button::West,
    Button::South,
    Button::East,
    Button::North,
    Button::LeftTrigger,
    Button::RightTrigger,
    Button::LeftTrigger2,
    Button::RightTrigger2,
    Button::Select,
    Button::Start,
    Button::LeftThumb,
    Button::RightThumb,
    Button::DPadUp,
    Button::DPadRight,
    Button::DPadDown,
    Button::DPadLeft,
];

/// Which controller, which of its buttons, and whether that is down now.
type Change = (usize, Button, bool);

/// Both sticks of every controller so far.
type Sticks = Arc<Mutex<Vec<[Vec2; 2]>>>;

pub struct Sony {
    sticks: Sticks,
    pub changes: mpsc::Receiver<Change>,
}

impl Sony {
    /// None where the system's own drivers do this.
    #[cfg(any(target_os = "linux", target_os = "android"))]
    pub fn look() -> Option<Self> {
        None
    }

    /// None where the system's own drivers do this.
    #[cfg(not(any(target_os = "linux", target_os = "android")))]
    pub fn look() -> Option<Self> {
        let sticks = Sticks::default();
        let (send, changes) = mpsc::channel();
        let shared = sticks.clone();
        let started = thread::Builder::new()
            .name("gamepad".into())
            .spawn(move || watch(&shared, &send));
        if let Err(e) = started {
            eprintln!("cannot look for Sony gamepads: {e}");
        }
        Some(Self { sticks, changes })
    }

    /// How many controllers there have been.
    pub fn count(&self) -> usize {
        self.sticks.lock().expect("never panics while held").len()
    }

    pub fn tilt(&self, pad: usize) -> [Vec2; 2] {
        let all = self.sticks.lock().expect("never panics while held");
        all.get(pad).copied().unwrap_or_default()
    }

    #[cfg(test)]
    pub fn none() -> Self {
        Self::tilted(&[])
    }

    /// Controllers that nobody has pressed a button of.
    #[cfg(test)]
    pub fn tilted(sticks: &[[Vec2; 2]]) -> Self {
        let (_, changes) = mpsc::channel();
        let sticks = Arc::new(Mutex::new(sticks.to_vec()));
        Self { sticks, changes }
    }
}

/// Looks for controllers, and reads each on a thread of its own.
#[cfg(not(any(target_os = "linux", target_os = "android")))]
fn watch(sticks: &Sticks, send: &mpsc::Sender<Change>) {
    let Ok(mut api) = HidApi::new() else { return };
    // Where each was found, and what tells whether it is still there.
    let mut known: Vec<(CString, Weak<()>)> = Vec::new();
    loop {
        let _ = api.refresh_devices();
        for info in api.device_list() {
            // Whatever else such a controller has, such as a microphone, is no gamepad.
            let gamepad = matches!((info.usage_page(), info.usage()), (0, _) | (1, 5));
            if info.vendor_id() != SONY || !PADS.contains(&info.product_id()) || !gamepad {
                continue;
            }
            let number = known.iter().position(|(path, _)| path == info.path());
            if number.is_some_and(|n| known[n].1.strong_count() > 0) {
                continue;
            }
            let Ok(pad) = info.open_device(&api) else {
                continue;
            };
            let name = info.product_string().unwrap_or("Sony controller");
            println!("gamepad ready: {name}");
            let number = number.unwrap_or_else(|| {
                known.push((info.path().to_owned(), Weak::new()));
                let mut all = sticks.lock().expect("never panics while held");
                all.push([Vec2::ZERO; 2]);
                known.len() - 1
            });
            let there = Arc::new(());
            known[number].1 = Arc::downgrade(&there);
            let dual_sense = matches!(info.product_id(), 0x0CE6 | 0x0DF2);
            let (sticks, send) = (sticks.clone(), send.clone());
            thread::spawn(move || {
                follow(&pad, dual_sense, number, &sticks, &send);
                drop(there);
            });
        }
        thread::sleep(Duration::from_secs(2));
    }
}

/// Passes on what one controller does, until it is gone or nobody listens any more.
#[cfg(not(any(target_os = "linux", target_os = "android")))]
fn follow(
    pad: &HidDevice,
    dual_sense: bool,
    number: usize,
    sticks: &Sticks,
    send: &mpsc::Sender<Change>,
) {
    let set = |tilt| sticks.lock().expect("never panics while held")[number] = tilt;
    let (mut held, mut report) = (0, [0; 78]);
    while let Ok(length) = pad.read_timeout(&mut report, 200) {
        if let Some((tilt, buttons)) = read(&report[..length], dual_sense) {
            set(tilt);
            if !tell(send, number, &mut held, buttons) {
                return;
            }
        }
    }
    set([Vec2::ZERO; 2]);
    tell(send, number, &mut held, 0);
}

fn tell(send: &mpsc::Sender<Change>, number: usize, held: &mut u16, now: u16) -> bool {
    let changed = *held ^ now;
    *held = now;
    (0..BUTTONS.len())
        .filter(|i| changed >> i & 1 == 1)
        .all(|i| {
            let down = now >> i & 1 == 1;
            send.send((number, BUTTONS[i], down)).is_ok()
        })
}

/// The sticks, and a bit for each of the buttons. X is right and Y is up.
fn read(report: &[u8], dual_sense: bool) -> Option<([Vec2; 2], u16)> {
    let (sticks, buttons) = match (report.first()?, report.len()) {
        (0x01, 64..) if dual_sense => (1, 8),
        (0x01, 10..) => (1, 5),
        (0x31, 12..) => (2, 9),
        (0x11, 10..) => (3, 7),
        _ => return None,
    };
    let tilt = |at: usize| {
        let one = |b: u8| (f32::from(b) - 127.5) / 127.5;
        Vec2::new(one(report[at]), -one(report[at + 1]))
    };
    let hat = report[buttons] & 15;
    let dpad = [[7, 0, 1], [1, 2, 3], [3, 4, 5], [5, 6, 7]];
    let bits = u16::from(report[buttons] >> 4) | u16::from(report[buttons + 1]) << 4;
    let bits = (0..4).fold(bits, |bits, i| {
        bits | u16::from(dpad[i].contains(&hat)) << (12 + i)
    });
    Some(([tilt(sticks), tilt(sticks + 2)], bits))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_dual_sense_over_usb() {
        let mut report = [0; 64];
        report[..5].copy_from_slice(&[1, 255, 0, 127, 128]);
        // Cross, and the right shoulder button.
        (report[8], report[9]) = (0x28, 0x02);
        let ([left, right], buttons) = read(&report, true).unwrap();
        assert_eq!(left, Vec2::ONE);
        assert!(right.length() < 0.01);
        let (mut held, (send, changes)) = (0, mpsc::channel());
        assert!(tell(&send, 4, &mut held, buttons));
        let pressed: Vec<_> = changes.try_iter().collect();
        assert_eq!(
            pressed,
            [(4, Button::South, true), (4, Button::RightTrigger, true)]
        );
    }
}
