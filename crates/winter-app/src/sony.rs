//! DualSense and DualShock 4 controllers, which Windows only offers as plain HID
//! devices. Read on a thread, so that finding one never holds up a frame.

use std::{
    sync::{
        Arc, Mutex,
        mpsc::{self, Receiver, Sender},
    },
    thread,
    time::Duration,
};

use gilrs::Button;
use glam::Vec2;
use hidapi::HidApi;

const SONY: u16 = 0x054C;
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

pub struct Sony {
    pub sticks: Arc<Mutex<[Vec2; 2]>>,
    pub changes: Receiver<(Button, bool)>,
}

impl Sony {
    pub fn new() -> Self {
        let sticks = Arc::new(Mutex::new([Vec2::ZERO; 2]));
        let (send, changes) = mpsc::channel();
        let shared = sticks.clone();
        let started = thread::Builder::new()
            .name("gamepad".into())
            .spawn(move || watch(&shared, &send));
        if let Err(e) = started {
            eprintln!("cannot look for Sony gamepads: {e}");
        }
        Self { sticks, changes }
    }
}

/// Ends once nobody listens any more.
fn watch(sticks: &Mutex<[Vec2; 2]>, send: &Sender<(Button, bool)>) {
    let Ok(mut api) = HidApi::new() else { return };
    let mut held = 0;
    loop {
        let _ = api.refresh_devices();
        let mut found = api
            .device_list()
            .filter(|d| d.vendor_id() == SONY && PADS.contains(&d.product_id()));
        if let Some(info) = found.next()
            && let Ok(pad) = info.open_device(&api)
        {
            println!(
                "gamepad ready: {}",
                info.product_string().unwrap_or("Sony controller")
            );
            let dual_sense = matches!(info.product_id(), 0x0CE6 | 0x0DF2);
            let mut report = [0; 78];
            while let Ok(length) = pad.read_timeout(&mut report, 200) {
                if let Some((tilt, buttons)) = read(&report[..length], dual_sense) {
                    *sticks.lock().expect("never panics while held") = tilt;
                    if !tell(send, &mut held, buttons) {
                        return;
                    }
                }
            }
            *sticks.lock().expect("never panics while held") = [Vec2::ZERO; 2];
        }
        if !tell(send, &mut held, 0) {
            return;
        }
        thread::sleep(Duration::from_secs(1));
    }
}

fn tell(send: &Sender<(Button, bool)>, held: &mut u16, now: u16) -> bool {
    let changed = *held ^ now;
    *held = now;
    (0..BUTTONS.len())
        .filter(|i| changed >> i & 1 == 1)
        .all(|i| send.send((BUTTONS[i], now >> i & 1 == 1)).is_ok())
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
        assert!(tell(&send, &mut held, buttons));
        let pressed: Vec<_> = changes.try_iter().collect();
        assert_eq!(
            pressed,
            [(Button::South, true), (Button::RightTrigger, true)]
        );
    }
}
