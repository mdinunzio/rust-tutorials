use crate::backend::Backend;
use crate::command::{parse_number, Command};
use crate::error::KvError;

/// Runs commands against some backend.
pub struct Store<B> {
    backend: B,
    last_key: Option<String>,
}

fn list(keys: Vec<String>) -> String {
    if keys.is_empty() {
        "(empty)".to_string()
    } else {
        keys.join(" ")
    }
}

impl<B: Backend> Store<B> {
    pub fn new(backend: B) -> Store<B> {
        Store {
            backend,
            last_key: None,
        }
    }

    /// Runs one command and returns the reply to show the user.
    pub fn execute(&mut self, command: Command) -> Result<String, KvError> {
        match command {
            Command::Set { key, value } => {
                // The `?` matters: if the backend can't save, the user
                // gets an error instead of a false "OK".
                self.backend.set(key.clone(), value)?;
                self.last_key = Some(key);
                Ok("OK".to_string())
            }
            Command::Get { key } => match self.backend.get(&key) {
                Some(value) => Ok(value),
                None => Ok("(nil)".to_string()),
            },
            Command::Delete { key } => {
                if self.backend.remove(&key)? {
                    Ok("1".to_string())
                } else {
                    Ok("0".to_string())
                }
            }
            Command::Incr { key, amount } => {
                let current = match self.backend.get(&key) {
                    Some(text) => parse_number(&text)?,
                    None => 0,
                };
                let next = current + amount;
                self.backend.set(key, next.to_string())?;
                Ok(next.to_string())
            }
            Command::Count => Ok(self.backend.len().to_string()),
            Command::Keys => Ok(list(self.backend.keys())),
            Command::Find { prefix } => {
                let mut matches: Vec<String> = self
                    .backend
                    .keys()
                    .into_iter()
                    .filter(|key| key.starts_with(&prefix))
                    .collect();
                // Sorted, so the reply is the same whatever the backend.
                matches.sort();
                Ok(list(matches))
            }
            Command::Last => match &self.last_key {
                Some(key) => Ok(key.clone()),
                None => Ok("(nil)".to_string()),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::{MemoryBackend, SortedBackend};
    use crate::run_line;

    #[test]
    fn set_then_get() {
        let mut store = Store::new(MemoryBackend::new());

        assert_eq!(run_line(&mut store, "set name matt"), Ok("OK".to_string()));
        assert_eq!(run_line(&mut store, "get name"), Ok("matt".to_string()));
    }

    #[test]
    fn incr_starts_a_missing_key_at_zero() {
        let mut store = Store::new(MemoryBackend::new());

        assert_eq!(run_line(&mut store, "incr hits 5"), Ok("5".to_string()));
    }

    #[test]
    fn keys_are_joined_with_spaces() {
        let mut store = Store::new(SortedBackend::new());

        assert_eq!(run_line(&mut store, "keys"), Ok("(empty)".to_string()));
        run_line(&mut store, "set b 1").unwrap();
        run_line(&mut store, "set a 2").unwrap();
        assert_eq!(run_line(&mut store, "keys"), Ok("a b".to_string()));
    }

    #[test]
    fn find_returns_keys_with_a_prefix() {
        let mut store = Store::new(MemoryBackend::new());
        for line in ["set user:2 bo", "set page:1 home", "set user:1 al"] {
            run_line(&mut store, line).unwrap();
        }

        assert_eq!(
            run_line(&mut store, "find user:"),
            Ok("user:1 user:2".to_string())
        );
        assert_eq!(run_line(&mut store, "find zzz"), Ok("(empty)".to_string()));
    }
}
