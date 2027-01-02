//! Runs a game: in a window with live input, or headless from a script.

mod input;
mod live;
mod run;
mod script;
mod sony;
mod time;

pub use input::{AxisSource, Bindings, Button, Input, MotionSource};
pub use live::Live;
pub use run::{Config, Error, Game, Screen, Tick, run_script, run_window};
pub use script::Script;
pub use time::FixedStep;

pub use gilrs::Button as PadButton;
pub use winit::{event::MouseButton, keyboard::KeyCode};
