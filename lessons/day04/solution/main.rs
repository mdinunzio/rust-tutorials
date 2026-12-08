use std::collections::HashMap;
use std::fmt;
use std::io::{self, BufRead, Write};

use colored::Colorize;

enum KvError {
    UnknownCommand(String),
    Usage(&'static str),
    NotANumber(String),
}

impl fmt::Display for KvError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            KvError::UnknownCommand(name) => write!(f, "unknown command '{}'", name),
            KvError::Usage(usage) => write!(f, "usage: {}", usage),
            KvError::NotANumber(text) => write!(f, "'{}' is not a whole number", text),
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

fn parse_number(text: &str) -> Result<i64, KvError> {
    match text.parse::<i64>() {
        Ok(number) => Ok(number),
        Err(_) => Err(KvError::NotANumber(text.to_string())),
    }
}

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
