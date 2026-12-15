use std::collections::{BTreeMap, HashMap};

/// What the store needs from a place that holds its data.
///
/// A trait is a list of method signatures. Any type that implements all
/// of them can be used wherever a `Backend` is asked for.
pub trait Backend {
    fn get(&self, key: &str) -> Option<String>;
    fn set(&mut self, key: String, value: String);
    /// Returns true if the key was there.
    fn remove(&mut self, key: &str) -> bool;
    fn keys(&self) -> Vec<String>;

    /// A default method: implementors get this for free, built from the
    /// required methods above. They may override it with a faster one.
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

    fn set(&mut self, key: String, value: String) {
        self.map.insert(key, value);
    }

    // BLANK 1: the trait lists a method that this impl doesn't provide.
    fn remove(&mut self, key: &str) -> bool {
        self.map.remove(key).is_some()
    }

    fn keys(&self) -> Vec<String> {
        self.map.keys().cloned().collect()
    }

    // Overrides the default, which would build a whole list just to count it.
    fn len(&self) -> usize {
        self.map.len()
    }
}

/// Keeps data in a B-tree map, which holds its keys in sorted order.
/// `BTreeMap` has the same methods as `HashMap`.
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

// BLANK 3: SortedBackend has data and a constructor, but it isn't a
// Backend yet. Write the whole `impl Backend for SortedBackend` block.
impl Backend for SortedBackend {
    fn get(&self, key: &str) -> Option<String> {
        self.map.get(key).cloned()
    }

    fn set(&mut self, key: String, value: String) {
        self.map.insert(key, value);
    }

    fn remove(&mut self, key: &str) -> bool {
        self.map.remove(key).is_some()
    }

    fn keys(&self) -> Vec<String> {
        self.map.keys().cloned().collect()
    }

    // Overrides the default, which would build a whole list just to count it.
    fn len(&self) -> usize {
        self.map.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // One test body for every backend. `B: Backend` reads as
    // "any type B, as long as it implements Backend".
    fn check_contract<B: Backend>(mut backend: B) {
        assert_eq!(backend.len(), 0);
        assert_eq!(backend.get("a"), None);

        backend.set("a".to_string(), "1".to_string());
        backend.set("a".to_string(), "2".to_string());
        assert_eq!(backend.get("a"), Some("2".to_string()));
        assert_eq!(backend.len(), 1);

        assert!(backend.remove("a"));
        assert!(!backend.remove("a"));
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
    fn sorted_backend_returns_keys_in_order() {
        let mut backend = SortedBackend::new();
        backend.set("pear".to_string(), "1".to_string());
        backend.set("apple".to_string(), "2".to_string());
        backend.set("fig".to_string(), "3".to_string());

        assert_eq!(backend.keys(), ["apple", "fig", "pear"]);
    }
}
