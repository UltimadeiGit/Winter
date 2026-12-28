//! Dynamic audio for Winter: standard clip/bus playback plus graph-grammar
//! signal routing, live DSP effects, sample-locked vertical stems, and
//! beat/bar-quantized horizontal musical transitions.

mod conductor;
mod core;
mod decode;
mod device;
mod dsp;
mod error;
mod mixer;

pub use conductor::Conductor;
pub use decode::{Clip, decode_bytes, decode_file, write_wav};
pub use device::LiveOutput;
pub use dsp::ListenerPose;
pub use error::Error;
pub use mixer::{
    Audio, ClockState, NodeKey, PlayParams, Quantize, SpatialParams, Telemetry, TransitionEvent,
};

/// The canonical `audio.gm` GrGen graph schema, ready to pass to
/// `winter_graph::syntax::parse` or reference via `#using`.
pub const SCHEMA: &str = include_str!("audio.gm");
