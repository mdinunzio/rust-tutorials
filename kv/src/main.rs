use std::env;
use std::error::Error;
use std::io::{self, BufRead, Write};

use colored::Colorize;
use kv::{run_line, Backend, KvError, MemoryBackend, SortedBackend, Store};

fn prompt() -> Result<(), io::Error> {
    print!("> ");
    io::stdout().flush()?;
    Ok(())
}

// Reads the command line. `kv` alone means the default backend,
// `kv --sorted` means the sorted one, and anything else is a mistake.
fn wants_sorted(args: &[String]) -> Result<bool, KvError> {
    match args {
        [] => Ok(false),
        // An `if` after a pattern is a guard: the arm only matches when it's true.
        [flag] if flag == "--sorted" => Ok(true),
        _ => Err(KvError::Usage("kv [--sorted]")),
    }
}

// The input loop, written once for every backend.
fn repl<B: Backend>(mut store: Store<B>) -> Result<(), io::Error> {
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

// Two different error types can come out of this function: KvError from
// wants_sorted, and io::Error from repl. `Box<dyn Error>` means
// "some error, of a type decided at runtime", and `?` converts into it.
fn main() -> Result<(), Box<dyn Error>> {
    println!("{} v{}", "kv".green().bold(), env!("CARGO_PKG_VERSION"));

    let args: Vec<String> = env::args().skip(1).collect();

    if wants_sorted(&args)? {
        repl(Store::new(SortedBackend::new()))?;
    } else {
        repl(Store::new(MemoryBackend::new()))?;
    }

    Ok(())
}
