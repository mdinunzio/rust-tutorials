// Day 1 starter. Copy this file over kv/src/main.rs, then make it compile.
// There are five blanks. The compiler will lead you to the first two.

use colored::Colorize;
use std::env;

fn main() {
    // `env!` (with a bang) is a macro that reads an environment variable at
    // COMPILE time. Cargo sets this one from the `version` in Cargo.toml.
    let version = env!("CARGO_PKG_VERSION");
    println!("{} v{}", "kv".green().bold(), version);

    // BLANK 3: this collects every argument, including the program's own
    // path as the first item. We only want what the user typed after `kv`.
    let args: Vec<String> = env::args().collect();

    // BLANK 4: if there are no arguments, print exactly
    //     usage: kv <command> [args...]
    // and return early.

    if args.len() == 1 {
        println!("usage: kv <command> [args...]");
        return;
    }

    let command = &args[1];
    let rest = &args[2..];

    println!("command: {}", command);

    // BLANK 5: print `rest` with debug formatting so the output looks like
    //     args: ["name", "matt"]
    println!("args: {:?}", rest);
}
