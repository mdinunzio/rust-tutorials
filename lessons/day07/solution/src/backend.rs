use std::collections::{BTreeMap, HashMap};

use crate::error::KvError;

/// What the store needs from a place that holds its data.
///
/// New today: `set` and `remove` return a Result, because a backend
/// that writes to disk can fail.
pub trait Backend {
    fn get(&self, key: &str) -> Option<String>;
    fn set(&mut self, key: String, value: String) -> Result<(), KvError>;
    /// Returns true if the key was there.
    fn remove(&mut self, key: &str) -> Result<bool, KvError>;
    fn keys(&self) -> Vec<String>;

    fn len(&self) -> usize {
        self.keys().len()
    }
}

/// Keeps data in a hash map. Fast, and keys come back in no particular order.
pub struct MemoryBackend {
    map: HashMap<String, String>,
}

impl MemoryBackend {
    pub fn new() -> MemoryBackend {
        MemoryBackend {
            map: HashMap::new(),
        }
    }
}

impl Backend for MemoryBackend {
    fn get(&self, key: &str) -> Option<String> {
        self.map.get(key).cloned()
    }

    fn set(&mut self, key: String, value: String) -> Result<(), KvError> {
        self.map.insert(key, value);
        Ok(())
    }

    fn remove(&mut self, key: &str) -> Result<bool, KvError> {
        Ok(self.map.remove(key).is_some())
    }

    fn keys(&self) -> Vec<String> {
        self.map.keys().cloned().collect()
    }

    fn len(&self) -> usize {
        self.map.len()
    }
}

/// Keeps data in a B-tree map, which holds its keys in sorted order.
pub struct SortedBackend {
    map: BTreeMap<String, String>,
}

impl SortedBackend {
    pub fn new() -> SortedBackend {
        SortedBackend {
            map: BTreeMap::new(),
        }
    }
}

impl Backend for SortedBackend {
    fn get(&self, key: &str) -> Option<String> {
        self.map.get(key).cloned()
    }

    fn set(&mut self, key: String, value: String) -> Result<(), KvError> {
        self.map.insert(key, value);
        Ok(())
    }

    fn remove(&mut self, key: &str) -> Result<bool, KvError> {
        Ok(self.map.remove(key).is_some())
    }

    fn keys(&self) -> Vec<String> {
        self.map.keys().cloned().collect()
    }
}

// A boxed backend is itself a backend: every call is passed on to
// whatever is inside the box. This is what lets `Store<Box<dyn Backend>>`
// work, with the real backend type chosen while the program runs.
impl Backend for Box<dyn Backend> {
    fn get(&self, key: &str) -> Option<String> {
        (**self).get(key)
    }

    fn set(&mut self, key: String, value: String) -> Result<(), KvError> {
        (**self).set(key, value)
    }

    fn remove(&mut self, key: &str) -> Result<bool, KvError> {
        (**self).remove(key)
    }

    fn keys(&self) -> Vec<String> {
        (**self).keys()
    }

    fn len(&self) -> usize {
        (**self).len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_contract<B: Backend>(mut backend: B) {
        assert_eq!(backend.len(), 0);
        assert_eq!(backend.get("a"), None);

        backend.set("a".to_string(), "1".to_string()).unwrap();
        backend.set("a".to_string(), "2".to_string()).unwrap();
        assert_eq!(backend.get("a"), Some("2".to_string()));
        assert_eq!(backend.len(), 1);

        assert_eq!(backend.remove("a"), Ok(true));
        assert_eq!(backend.remove("a"), Ok(false));
        assert_eq!(backend.keys(), Vec::<String>::new());
    }

    #[test]
    fn memory_backend_meets_the_contract() {
        check_contract(MemoryBackend::new());
    }

    #[test]
    fn sorted_backend_meets_the_contract() {
        check_contract(SortedBackend::new());
    }

    #[test]
    fn a_boxed_backend_meets_the_contract() {
        let boxed: Box<dyn Backend> = Box::new(MemoryBackend::new());
        check_contract(boxed);
    }

    #[test]
    fn sorted_backend_returns_keys_in_order() {
        let mut backend = SortedBackend::new();
        backend.set("pear".to_string(), "1".to_string()).unwrap();
        backend.set("apple".to_string(), "2".to_string()).unwrap();
        backend.set("fig".to_string(), "3".to_string()).unwrap();

        assert_eq!(backend.keys(), ["apple", "fig", "pear"]);
    }
}
