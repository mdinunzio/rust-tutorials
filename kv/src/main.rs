// Day 2 starter. Copy this file over kv/src/main.rs, then make it compile.
// kv is now a little shell: it reads commands from stdin until you press Ctrl-D.
//
//     set <key> <value>    store a value
//     get <key>            print it, or (nil)
//     count                how many keys are stored
//     last                 the key most recently set
//
// Five blanks. Four are compiler errors, and each one is an ownership rule.

use std::collections::HashMap;
use std::io::{self, BufRead, Write};

use colored::Colorize;

// BLANKS 1 and 2 live in this function.
fn set(store: &mut HashMap<String, String>, key: &str, value: &str) {
    store.insert(key.to_string(), value.to_string());
}

// BLANK 3 is caused by this function's signature.
fn count(store: &HashMap<String, String>) -> usize {
    store.len()
}

// print! doesn't add a newline, and stdout only flushes on newlines,
// so we flush by hand to make the prompt show up.
fn prompt() {
    print!("> ");
    io::stdout().flush().unwrap();
}

fn main() {
    println!("{} v{}", "kv".green().bold(), env!("CARGO_PKG_VERSION"));

    let mut store: HashMap<String, String> = HashMap::new();

    // BLANK 4: the type of this variable is the problem.
    let mut last_key: String = String::new();

    prompt();
    for line in io::stdin().lock().lines() {
        // Reading can fail, so `line` arrives wrapped in a Result.
        // `unwrap` means "give me the value or crash". Day 4 does this properly.
        let line = line.unwrap();

        // `parts` borrows from `line`: each &str points into line's text.
        let parts: Vec<&str> = line.split_whitespace().collect();

        if parts.len() == 3 && parts[0] == "set" {
            set(&mut store, parts[1], parts[2]);
            last_key = parts[1].to_string();
            println!("OK");
        } else if parts.len() == 2 && parts[0] == "get" {
            // BLANK 5: look up parts[1] in the store.
            // Print the value if it's there, or (nil) if it isn't.
            let key = parts[1].to_string();
            match store.get(&key) {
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
