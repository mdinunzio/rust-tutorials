use std::collections::HashMap;
use std::io::{self, BufRead, Write};

use colored::Colorize;

enum Command {
    Set { key: String, value: String },
    Get { key: String },
    Delete { key: String },
    Count,
    Last,
}

fn parse(line: &str) -> Option<Command> {
    let parts: Vec<&str> = line.split_whitespace().collect();

    match parts.as_slice() {
        ["set", key, value] => Some(Command::Set {
            key: key.to_string(),
            value: value.to_string(),
        }),
        ["get", key] => Some(Command::Get {
            key: key.to_string(),
        }),
        ["del", key] => Some(Command::Delete {
            key: key.to_string(),
        }),
        ["count"] => Some(Command::Count),
        ["last"] => Some(Command::Last),
        _ => None,
    }
}

struct Store {
    map: HashMap<String, String>,
    last_key: Option<String>,
}

impl Store {
    fn new() -> Store {
        Store {
            map: HashMap::new(),
            last_key: None,
        }
    }

    fn execute(&mut self, command: Command) -> String {
        match command {
            Command::Set { key, value } => {
                self.last_key = Some(key.clone());
                self.map.insert(key, value);
                "OK".to_string()
            }
            Command::Get { key } => match self.map.get(&key) {
                Some(value) => value.clone(),
                None => "(nil)".to_string(),
            },
            Command::Delete { key } => match self.map.remove(&key) {
                Some(_) => "1".to_string(),
                None => "0".to_string(),
            },
            Command::Count => self.map.len().to_string(),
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
