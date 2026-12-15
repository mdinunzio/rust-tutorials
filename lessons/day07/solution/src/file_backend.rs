use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};

use serde::{Deserialize, Serialize};

use crate::backend::Backend;
use crate::error::KvError;

/// One line of the log file: a change that was made to the data.
///
/// The derives generate the code that converts this to and from JSON.
/// The `serde` attribute picks the shape: an "op" field naming the
/// variant in lower case, so a line looks like
///     {"op":"set","key":"name","value":"matt"}
#[derive(Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
enum LogEntry {
    Set { key: String, value: String },
    Remove { key: String },
}

/// Keeps data in memory for reading, and records every change in an
/// append-only log file so it can be rebuilt after a restart.
pub struct FileBackend {
    map: HashMap<String, String>,
    log: File,
}

impl FileBackend {
    /// Opens the log at `path`, creating it if needed, and replays it.
    pub fn open(path: &str) -> Result<FileBackend, KvError> {
        let log = OpenOptions::new()
            .create(true)
            .read(true)
            .append(true)
            .open(path)?;

        let mut map = HashMap::new();

        for line in BufReader::new(&log).lines() {
            let line = line?;

            // serde_json has its own error type. `map_err` takes a closure
            // that turns it into ours, and then `?` works as usual.
            let entry: LogEntry = serde_json::from_str(&line)
                .map_err(|error| KvError::Storage(format!("bad log line: {}", error)))?;

            match entry {
                LogEntry::Set { key, value } => {
                    map.insert(key, value);
                }
                LogEntry::Remove { key } => {
                    map.remove(&key);
                }
            }
        }

        Ok(FileBackend { map, log })
    }

    /// Writes one entry to the end of the log and forces it to disk.
    fn append(&mut self, entry: &LogEntry) -> Result<(), KvError> {
        let line = serde_json::to_string(entry)
            .map_err(|error| KvError::Storage(error.to_string()))?;

        writeln!(self.log, "{}", line)?;
        // Without this, the line may sit in the operating system's memory
        // for a while, and a power cut would lose it.
        self.log.sync_all()?;
        Ok(())
    }
}

impl Backend for FileBackend {
    fn get(&self, key: &str) -> Option<String> {
        self.map.get(key).cloned()
    }

    // Log first, memory second. If the write fails, memory is untouched
    // and the caller gets the error.
    fn set(&mut self, key: String, value: String) -> Result<(), KvError> {
        let entry = LogEntry::Set {
            key: key.clone(),
            value: value.clone(),
        };
        self.append(&entry)?;
        self.map.insert(key, value);
        Ok(())
    }

    fn remove(&mut self, key: &str) -> Result<bool, KvError> {
        if !self.map.contains_key(key) {
            return Ok(false);
        }

        let entry = LogEntry::Remove {
            key: key.to_string(),
        };
        self.append(&entry)?;
        self.map.remove(key);
        Ok(true)
    }

    fn keys(&self) -> Vec<String> {
        self.map.keys().cloned().collect()
    }

    fn len(&self) -> usize {
        self.map.len()
    }
}
