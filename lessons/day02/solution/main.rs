use std::collections::HashMap;
use std::io::{self, BufRead, Write};

use colored::Colorize;

fn set(store: &mut HashMap<String, String>, key: &str, value: &str) {
    store.insert(key.to_string(), value.to_string());
}

fn count(store: &HashMap<String, String>) -> usize {
    store.len()
}

fn prompt() {
    print!("> ");
    io::stdout().flush().unwrap();
}

fn main() {
    println!("{} v{}", "kv".green().bold(), env!("CARGO_PKG_VERSION"));

    let mut store: HashMap<String, String> = HashMap::new();
    let mut last_key = String::new();

    prompt();
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let parts: Vec<&str> = line.split_whitespace().collect();

        if parts.len() == 3 && parts[0] == "set" {
            set(&mut store, parts[1], parts[2]);
            last_key = parts[1].to_string();
            println!("OK");
        } else if parts.len() == 2 && parts[0] == "get" {
            match store.get(parts[1]) {
                Some(value) => println!("{}", value),
                None => println!("(nil)"),
            }
        } else if parts.len() == 1 && parts[0] == "count" {
            println!("{}", count(&store));
        } else if parts.len() == 1 && parts[0] == "last" {
            println!("{}", last_key);
        } else if !parts.is_empty() {
            println!("unknown command");
        }

        prompt();
    }
}
