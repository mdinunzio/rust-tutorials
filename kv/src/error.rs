use std::fmt;

/// Everything that can go wrong in kv.
// BLANK 5 (first half): the tests need to print and compare these.
#[derive(Debug, PartialEq)]
pub enum KvError {
    UnknownCommand(String),
    Usage(&'static str),
    NotANumber(String),
}

impl fmt::Display for KvError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            KvError::UnknownCommand(name) => write!(f, "unknown command '{}'", name),
            KvError::Usage(usage) => write!(f, "usage: {}", usage),
            KvError::NotANumber(text) => write!(f, "'{}' is not a whole number", text),
        }
    }
}
