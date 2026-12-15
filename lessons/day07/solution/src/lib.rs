//! kv: a small key-value store.

mod backend;
mod command;
mod error;
mod file_backend;
mod store;

pub use backend::{Backend, MemoryBackend, SortedBackend};
pub use command::{parse, Command};
pub use error::KvError;
pub use file_backend::FileBackend;
pub use store::Store;

/// Parses one line of text and runs it against the store.
pub fn run_line<B: Backend>(store: &mut Store<B>, line: &str) -> Result<String, KvError> {
    let command = parse(line)?;
    let reply = store.execute(command)?;
    Ok(reply)
}
