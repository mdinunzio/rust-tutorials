use std::fmt;
use std::io;

/// Everything that can go wrong in kv.
#[derive(Debug, PartialEq)]
pub enum KvError {
    UnknownCommand(String),
    Usage(&'static str),
    NotANumber(String),
    /// The backend couldn't read or write its data.
    Storage(String),
}

// The standard "this is an error" trait. All of its methods have
// defaults, so the body is empty. It does require Debug and Display,
// which KvError already has.
impl std::error::Error for KvError {}

// BLANK 2: file_backend.rs uses `?` on file operations, which produce an
// io::Error. Nothing tells Rust how to turn one of those into a KvError.

impl fmt::Display for KvError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            KvError::UnknownCommand(name) => write!(f, "unknown command '{}'", name),
            KvError::Usage(usage) => write!(f, "usage: {}", usage),
            KvError::NotANumber(text) => write!(f, "'{}' is not a whole number", text),
            KvError::Storage(reason) => write!(f, "storage failed: {}", reason),
        }
    }
}
