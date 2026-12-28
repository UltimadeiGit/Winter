//! Errors returned while decoding clips or opening an audio device.

use std::fmt;

#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),
    Decode(String),
    Device(String),
    MissingClip(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "audio io error: {e}"),
            Self::Decode(msg) => write!(f, "audio decode error: {msg}"),
            Self::Device(msg) => write!(f, "audio device error: {msg}"),
            Self::MissingClip(name) => write!(f, "missing audio clip '{name}'"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}
