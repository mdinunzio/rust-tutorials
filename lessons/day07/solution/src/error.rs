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

// Teaches `?` how to turn an io::Error into a KvError. With this in
// place, any function returning Result<_, KvError> can use `?` on
// file operations directly.
impl From<io::Error> for KvError {
    fn from(error: io::Error) -> KvError {
        KvError::Storage(error.to_string())
    }
}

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
