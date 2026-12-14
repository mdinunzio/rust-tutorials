//! kv: a small in-memory key-value store.
//!
//! This file is the root of the library crate. Nothing else in src/ is
//! part of the library unless it is declared from here.

// BLANK 1: three files sit next to this one, and the compiler has no idea.
mod command;
mod error;
mod store;

// Re-exports: users of the library write `kv::Store`, and don't need to
// know which file it lives in. Much like imports in a Python __init__.py.
pub use command::{Command, parse};
pub use error::KvError;
pub use store::Store;

/// Parses one line of text and runs it against the store.
pub fn run_line(store: &mut Store, line: &str) -> Result<String, KvError> {
    let command = parse(line)?;
    let reply = store.execute(command)?;
    Ok(reply)
}
