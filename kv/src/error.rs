use std::error::Error;
use std::fmt;

/// Everything that can go wrong in kv.
#[derive(Debug, PartialEq)]
pub enum KvError {
    UnknownCommand(String),
    Usage(&'static str),
    NotANumber(String),
}

// BLANK 4: main.rs wants to treat a KvError as "some kind of error".
// Nothing here says that it is one.

impl fmt::Display for KvError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            KvError::UnknownCommand(name) => write!(f, "unknown command '{}'", name),
            KvError::Usage(usage) => write!(f, "usage: {}", usage),
            KvError::NotANumber(text) => write!(f, "'{}' is not a whole number", text),
        }
    }
}

impl Error for KvError {}
