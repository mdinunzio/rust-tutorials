use std::env;
use std::error::Error;
use std::io::{self, BufRead, Write};

use colored::Colorize;
use kv::{run_line, Backend, FileBackend, KvError, MemoryBackend, SortedBackend, Store};

enum Mode {
    Memory,
    Sorted,
    File(String),
}

fn pick_mode(args: &[String]) -> Result<Mode, KvError> {
    match args {
        [] => Ok(Mode::Memory),
        [flag] if flag == "--sorted" => Ok(Mode::Sorted),
        [flag, path] if flag == "--file" => Ok(Mode::File(path.clone())),
        _ => Err(KvError::Usage("kv [--sorted | --file <path>]")),
    }
}

fn prompt() -> Result<(), io::Error> {
    print!("> ");
    io::stdout().flush()?;
    Ok(())
}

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

fn main() -> Result<(), Box<dyn Error>> {
    println!("{} v{}", "kv".green().bold(), env!("CARGO_PKG_VERSION"));

    let args: Vec<String> = env::args().skip(1).collect();

    // Three different types, one variable. Each is boxed, and the
    // variable's type says only "some backend".
    let backend: Box<dyn Backend> = match pick_mode(&args)? {
        Mode::Memory => Box::new(MemoryBackend::new()),
        Mode::Sorted => Box::new(SortedBackend::new()),
        Mode::File(path) => Box::new(FileBackend::open(&path)?),
    };

    repl(Store::new(backend))?;
    Ok(())
}
