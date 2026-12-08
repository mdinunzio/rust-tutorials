// Day 3 starter. Copy this file over kv/src/main.rs, then make it compile.
//
// Same shell as yesterday, restructured into three stages:
//
//     text line  --parse-->  Command  --execute-->  reply String  --> print
//
// New command today:
//
//     del <key>    remove a key. Replies 1 if it existed, 0 if it didn't.
//
// And `last` now replies (nil) when nothing has been set yet.
// Six blanks, most of them short.

use std::collections::HashMap;
use std::io::{self, BufRead, Write};

use colored::Colorize;

// Every command kv understands, with exactly the data each one needs.
// BLANK 2: one command is missing from this list.
enum Command {
    Set { key: String, value: String },
    Get { key: String },
    Count,
    Last,
    Delete { key: String },
}

// Turns a line of text into a Command, or None if it isn't one.
fn parse(line: &str) -> Option<Command> {
    let parts: Vec<&str> = line.split_whitespace().collect();

    // A slice pattern matches on length and contents at once.
    // Quoted items must match exactly. Bare names capture whatever is there.
    match parts.as_slice() {
        ["set", key, value] => Some(Command::Set {
            key: key.to_string(),
            value: value.to_string(),
        }),
        // BLANK 5: there is no arm for `get <key>`.
        ["del", key] => Some(Command::Delete {
            key: key.to_string(),
        }),
        ["count"] => Some(Command::Count),
        ["last"] => Some(Command::Last),
        ["get", key] => Some(Command::Get {
            key: key.to_string(),
        }),
        _ => None,
    }
}

struct Store {
    map: HashMap<String, String>,
    // None until the first `set`. No more empty-string stand-in.
    last_key: Option<String>,
}

impl Store {
    // BLANK 1: main calls Store::new(), which doesn't exist yet.
    fn new() -> Store {
        Store {
            map: HashMap::new(),
            last_key: None,
        }
    }
    // Runs one command and returns the reply to show the user.
    fn execute(&mut self, command: Command) -> String {
        match command {
            // BLANK 3: once Delete exists, it needs an arm here.
            Command::Delete { key } => match self.map.remove(&key) {
                Some(_) => "1".to_string(),
                None => "0".to_string(),
            },
            Command::Set { key, value } => {
                // BLANK 4: the compiler will object to these two lines.
                self.map.insert(key.clone(), value);
                self.last_key = Some(key.clone());
                "OK".to_string()
            }
            Command::Get { key } => match self.map.get(&key) {
                Some(value) => value.clone(),
                None => "(nil)".to_string(),
            },
            Command::Count => self.map.len().to_string(),
            // BLANK 6: reply with the last key set, or (nil).
            Command::Last => match &self.last_key {
                Some(key) => key.clone(),
                None => "(nil)".to_string(),
            },
        }
    }
}

fn prompt() {
    print!("> ");
    io::stdout().flush().unwrap();
}

fn main() {
    println!("{} v{}", "kv".green().bold(), env!("CARGO_PKG_VERSION"));

    let mut store = Store::new();

    prompt();
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();

        if !line.trim().is_empty() {
            match parse(&line) {
                Some(command) => println!("{}", store.execute(command)),
                None => println!("unknown command"),
            }
        }

        prompt();
    }
}
