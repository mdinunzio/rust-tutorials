// The binary crate. It is a separate crate from the library in lib.rs,
// and uses it by name exactly as it would use a crate from crates.io.
use std::io::{self, BufRead, Write};

use colored::Colorize;
use kv::{run_line, Store};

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
