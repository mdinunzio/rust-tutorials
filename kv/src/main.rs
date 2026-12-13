// Day 4 starter. Copy this file over kv/src/main.rs, then make it compile.
//
// Nothing in here panics on bad input any more. Every function that can
// fail says so in its return type, and errors carry a real message.
//
// New command today:
//
//     incr <key> <amount>    add a whole number to a stored value
//                            (a missing key counts as 0)
//
// Five blanks. Three are compiler errors, two show up when you run it.

use std::collections::HashMap;
use std::fmt;
use std::io::{self, BufRead, Write};

use colored::Colorize;

// Everything that can go wrong in kv. It's an ordinary enum.
// `&'static str` is a string literal: text baked into the program itself,
// so it lives for the whole run and never needs freeing.
enum KvError {
    UnknownCommand(String),
    Usage(&'static str),
    NotANumber(String),
}

// Display is what `{}` uses to print a value. This is Python's __str__.
// BLANK 3: this match is missing an arm.
impl fmt::Display for KvError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            KvError::UnknownCommand(name) => write!(f, "unknown command '{}'", name),
            KvError::Usage(usage) => write!(f, "usage: {}", usage),
            KvError::NotANumber(number) => write!(f, "'{}' is not a whole number", number),
        }
    }
}

enum Command {
    Set { key: String, value: String },
    Get { key: String },
    Delete { key: String },
    Incr { key: String, amount: i64 },
    Count,
    Last,
}

// BLANK 5: turn text into an i64, or a KvError::NotANumber holding the text.
fn parse_number(text: &str) -> Result<i64, KvError> {
    match text.parse::<i64>() {
        Ok(number) => Ok(number),
        Err(_) => Err(KvError::NotANumber(text.to_string())),
    }
}

// Each command gets two arms: the correct shape, then `[name, ..]`,
// which matches the same first word with any other number of arguments.
fn parse(line: &str) -> Result<Command, KvError> {
    let parts: Vec<&str> = line.split_whitespace().collect();

    match parts.as_slice() {
        ["set", key, value] => Ok(Command::Set {
            key: key.to_string(),
            value: value.to_string(),
        }),
        ["set", ..] => Err(KvError::Usage("set <key> <value>")),

        ["get", key] => Ok(Command::Get {
            key: key.to_string(),
        }),
        ["get", ..] => Err(KvError::Usage("get <key>")),

        ["del", key] => Ok(Command::Delete {
            key: key.to_string(),
        }),
        ["del", ..] => Err(KvError::Usage("del <key>")),

        // BLANK 4: there is no arm for a well-formed `incr <key> <amount>`.
        ["incr", key, amount] => Ok(Command::Incr {
            key: key.to_string(),
            amount: parse_number(amount)?,
        }),
        ["incr", ..] => Err(KvError::Usage("incr <key> <amount>")),

        ["count"] => Ok(Command::Count),
        ["count", ..] => Err(KvError::Usage("count")),

        ["last"] => Ok(Command::Last),
        ["last", ..] => Err(KvError::Usage("last")),

        [name, ..] => Err(KvError::UnknownCommand(name.to_string())),
        [] => Err(KvError::Usage("<command> [args...]")),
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

    fn execute(&mut self, command: Command) -> Result<String, KvError> {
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
                // BLANK 2: the two arms of this match disagree about their type.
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

// One line in, one line out. Both stages can fail, and `?` passes
// either failure straight up to the caller.
fn run_line(store: &mut Store, line: &str) -> Result<String, KvError> {
    let command = parse(line)?;
    let reply = store.execute(command)?;
    Ok(reply)
}

fn prompt() -> Result<(), io::Error> {
    print!("> ");
    io::stdout().flush()?;
    Ok(())
}

// BLANK 1: this function uses `?` three times, but its signature
// doesn't allow that yet. It also needs a final value to return.
fn main() -> Result<(), io::Error> {
    println!("{} v{}", "kv".green().bold(), env!("CARGO_PKG_VERSION"));

    let mut store = Store::new();

    prompt()?;
    for line in io::stdin().lock().lines() {
        let line = line?;

        if !line.trim().is_empty() {
            match run_line(&mut store, &line) {
                Ok(reply) => println!("{}", reply),
                Err(error) => println!("{} {}", "error:".red(), error),
            }
        }

        prompt()?;
    }
    Ok(())
}
