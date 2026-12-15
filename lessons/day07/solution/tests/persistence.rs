// Checks that data written through a FileBackend is still there after
// the store is dropped and a new one is opened on the same file.
use std::fs;

use kv::{run_line, FileBackend, Store};

// A fresh file path in the system's temp folder, unique to this test.
fn temp_log(name: &str) -> String {
    let path = std::env::temp_dir().join(format!("kv-test-{}-{}.log", std::process::id(), name));
    let _ = fs::remove_file(&path);
    path.to_string_lossy().to_string()
}

#[test]
fn data_survives_a_restart() {
    let path = temp_log("restart");

    // The inner braces make a scope. The store, and the file inside it,
    // are dropped at the closing brace, which closes the file.
    {
        let mut store = Store::new(FileBackend::open(&path).unwrap());
        run_line(&mut store, "set name matt").unwrap();
        run_line(&mut store, "set lang python").unwrap();
        run_line(&mut store, "set lang rust").unwrap();
        run_line(&mut store, "incr hits 5").unwrap();
        run_line(&mut store, "del name").unwrap();
    }

    let mut store = Store::new(FileBackend::open(&path).unwrap());
    assert_eq!(run_line(&mut store, "get name"), Ok("(nil)".to_string()));
    assert_eq!(run_line(&mut store, "get lang"), Ok("rust".to_string()));
    assert_eq!(run_line(&mut store, "get hits"), Ok("5".to_string()));
    assert_eq!(run_line(&mut store, "count"), Ok("2".to_string()));

    fs::remove_file(&path).unwrap();
}

#[test]
fn the_log_is_one_json_object_per_line() {
    let path = temp_log("format");

    {
        let mut store = Store::new(FileBackend::open(&path).unwrap());
        run_line(&mut store, "set name matt").unwrap();
        run_line(&mut store, "del name").unwrap();
    }

    let contents = fs::read_to_string(&path).unwrap();
    let lines: Vec<&str> = contents.lines().collect();
    assert_eq!(
        lines,
        [
            r#"{"op":"set","key":"name","value":"matt"}"#,
            r#"{"op":"remove","key":"name"}"#,
        ]
    );

    fs::remove_file(&path).unwrap();
}

#[test]
fn a_damaged_log_is_an_error_not_a_crash() {
    let path = temp_log("damaged");
    fs::write(&path, "this is not json\n").unwrap();

    assert!(FileBackend::open(&path).is_err());

    fs::remove_file(&path).unwrap();
}
