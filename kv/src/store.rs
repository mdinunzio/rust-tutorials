use crate::backend::Backend;
use crate::command::{Command, parse_number};
use crate::error::KvError;

/// Runs commands against some backend.
///
/// `B` is a type parameter: a blank to be filled in with a concrete
/// backend type by whoever creates the store. The store itself never
/// names one.
pub struct Store<B> {
    backend: B,
    last_key: Option<String>,
}

// "For any type B that implements Backend, here are Store<B>'s methods."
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
                self.last_key = Some(key.clone());
                self.backend.set(key, value);
                Ok("OK".to_string())
            }
            Command::Get { key } => match self.backend.get(&key) {
                Some(value) => Ok(value),
                None => Ok("(nil)".to_string()),
            },
            Command::Delete { key } => {
                if self.backend.remove(&key) {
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
                self.backend.set(key, next.to_string());
                Ok(next.to_string())
            }
            Command::Count => Ok(self.backend.len().to_string()),
            // BLANK 5: reply with all the keys separated by single spaces,
            // or (empty) if there are none.
            Command::Keys => Ok(if self.backend.len() == 0 {
                "(empty)".to_string()
            } else {
                self.backend.keys().join(" ")
            }),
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

    #[test]
    fn set_then_get() {
        let mut store = Store::new(MemoryBackend::new());
        let set = Command::Set {
            key: "name".to_string(),
            value: "matt".to_string(),
        };
        let get = Command::Get {
            key: "name".to_string(),
        };

        assert_eq!(store.execute(set), Ok("OK".to_string()));
        assert_eq!(store.execute(get), Ok("matt".to_string()));
    }

    #[test]
    fn incr_starts_a_missing_key_at_zero() {
        let mut store = Store::new(MemoryBackend::new());
        let incr = Command::Incr {
            key: "hits".to_string(),
            amount: 5,
        };

        assert_eq!(store.execute(incr), Ok("5".to_string()));
    }

    #[test]
    fn keys_on_an_empty_store() {
        let mut store = Store::new(SortedBackend::new());

        assert_eq!(store.execute(Command::Keys), Ok("(empty)".to_string()));
    }

    #[test]
    fn keys_are_joined_with_spaces() {
        let mut store = Store::new(SortedBackend::new());
        for key in ["b", "a"] {
            let set = Command::Set {
                key: key.to_string(),
                value: "x".to_string(),
            };
            store.execute(set).unwrap();
        }

        assert_eq!(store.execute(Command::Keys), Ok("a b".to_string()));
    }
}
