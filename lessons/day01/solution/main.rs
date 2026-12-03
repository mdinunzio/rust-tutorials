use std::env;

use colored::Colorize;

fn main() {
    let version = env!("CARGO_PKG_VERSION");
    println!("{} v{}", "kv".green().bold(), version);

    let args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty() {
        println!("usage: kv <command> [args...]");
        return;
    }

    let command = &args[0];
    let rest = &args[1..];

    println!("command: {}", command);
    println!("args: {:?}", rest);
}
