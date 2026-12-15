//! kv: a small in-memory key-value store.

mod backend;
mod command;
mod error;
mod store;

pub use backend::{Backend, MemoryBackend, SortedBackend};
pub use command::{Command, parse};
pub use error::KvError;
pub use store::Store;

/// Parses one line of text and runs it against the store.
// BLANK 2: B could be any type at all here. That's the problem.
pub fn run_line<B: Backend>(store: &mut Store<B>, line: &str) -> Result<String, KvError> {
    let command = parse(line)?;
    let reply = store.execute(command)?;
    Ok(reply)
}
