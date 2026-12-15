// An integration test. Cargo compiles each file in tests/ as its own
// crate, so this code sees kv exactly as an outside user would:
// public items only.
use kv::{run_line, KvError, MemoryBackend, SortedBackend, Store};

#[test]
fn a_whole_session() {
    let mut store = Store::new(MemoryBackend::new());

    assert_eq!(run_line(&mut store, "set name matt"), Ok("OK".to_string()));
    assert_eq!(run_line(&mut store, "get name"), Ok("matt".to_string()));
    assert_eq!(run_line(&mut store, "incr hits 2"), Ok("2".to_string()));
    assert_eq!(run_line(&mut store, "count"), Ok("2".to_string()));
    assert_eq!(run_line(&mut store, "del name"), Ok("1".to_string()));
    assert_eq!(run_line(&mut store, "get name"), Ok("(nil)".to_string()));
}

#[test]
fn errors_do_not_change_the_store() {
    let mut store = Store::new(MemoryBackend::new());

    assert_eq!(run_line(&mut store, "set name matt"), Ok("OK".to_string()));
    assert_eq!(
        run_line(&mut store, "incr name 1"),
        Err(KvError::NotANumber("matt".to_string()))
    );
    assert_eq!(run_line(&mut store, "get name"), Ok("matt".to_string()));
}

#[test]
fn the_sorted_backend_lists_keys_in_order() {
    let mut store = Store::new(SortedBackend::new());

    for line in ["set pear 1", "set apple 2", "set fig 3"] {
        assert_eq!(run_line(&mut store, line), Ok("OK".to_string()));
    }
    assert_eq!(run_line(&mut store, "keys"), Ok("apple fig pear".to_string()));
}
