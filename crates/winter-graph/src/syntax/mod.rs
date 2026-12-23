//! Reading GrGen's model (`.gm`) and rule (`.grg`) files.

pub mod ast;
mod lexer;
mod load;
mod parser;

use std::{fmt, ops::Deref, path::Path, sync::Arc};

pub use load::{load, parse, read};

/// A place in a source file.
#[derive(Clone, Debug, PartialEq)]
pub struct Position {
    pub file: Arc<Path>,
    pub line: u32,
    pub column: u32,
}

impl Position {
    pub(crate) fn error(&self, problem: impl Into<String>) -> Error {
        Error {
            at: Some(self.clone()),
            problem: problem.into(),
        }
    }
}

/// An identifier and where it was written.
#[derive(Clone, Debug, PartialEq)]
pub struct Name {
    pub text: Arc<str>,
    pub at: Position,
}

impl Name {
    pub(crate) fn error(&self, problem: impl fmt::Display) -> Error {
        self.at.error(format!("'{}': {problem}", self.text))
    }
}

impl Deref for Name {
    type Target = str;

    fn deref(&self) -> &str {
        &self.text
    }
}

/// Something wrong with a source file.
#[derive(Clone, Debug, PartialEq)]
pub struct Error {
    pub at: Option<Position>,
    pub problem: String,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if let Some(Position { file, line, column }) = &self.at {
            write!(f, "{}:{line}:{column}: ", file.display())?;
        }
        f.write_str(&self.problem)
    }
}

impl std::error::Error for Error {}
