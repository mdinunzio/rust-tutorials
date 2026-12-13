use std::collections::HashMap;

use crate::command::{parse_number, Command};
use crate::error::KvError;

/// The data, plus the logic for running commands against it.
///
/// The struct is public but its fields are not, so code outside this
/// module can only change a Store by calling its methods.
pub struct Store {
    map: HashMap<String, String>,
    last_key: Option<String>,
}

impl Store {
    pub fn new() -> Store {
        Store {
            map: HashMap::new(),
            last_key: None,
        }
    }

    /// Runs one command and returns the reply to show the user.
    pub fn execute(&mut self, command: Command) -> Result<String, KvError> {
        match command {
            Command::Set { key, value } => {
                self.last_key = Some(key.clone());
                self.map.insert(key, value);
                Ok("OK".to_string())
            }
            Command::Get { key } => match self.map.get(&key) {
                Some(value) => Ok(value.clone()),
                None => Ok("(nil)".to_string()),
            },
            Command::Delete { key } => match self.map.remove(&key) {
                Some(_) => Ok("1".to_string()),
                None => Ok("0".to_string()),
            },
            Command::Incr { key, amount } => {
                let current = match self.map.get(&key) {
                    Some(text) => parse_number(text)?,
                    None => 0,
                };
                let next = current + amount;
                self.map.insert(key, next.to_string());
                Ok(next.to_string())
            }
            Command::Count => Ok(self.map.len().to_string()),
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

    #[test]
    fn set_then_get() {
        let mut store = Store::new();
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
    fn a_new_store_is_empty() {
        let mut store = Store::new();

        // Unit tests can see private fields. An integration test could not.
        assert!(store.map.is_empty());
        assert_eq!(store.execute(Command::Count), Ok("0".to_string()));
    }

    #[test]
    fn incr_starts_a_missing_key_at_zero() {
        let mut store = Store::new();
        let incr = Command::Incr {
            key: "hits".to_string(),
            amount: 5,
        };

        assert_eq!(store.execute(incr), Ok("5".to_string()));
    }
}
