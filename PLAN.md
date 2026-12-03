# Rust learning plan: days 1–10

30 minutes a day, weekdays. One project, `kv` (a mini-Redis), grows a layer per day.

| Day | You build | Rust concept | Mechanics / architecture |
|---|---|---|---|
| 1 | `kv` skeleton that echoes its args | `fn main`, variables, `println!`, basic types | Cargo, `Cargo.toml` vs `pyproject.toml`, `src/main.rs` as entry point, `target/`, crates.io, adding a dependency |
| 2 | In-memory `set` / `get` with a `HashMap` | Ownership, borrowing, `String` vs `&str` | Why there's no garbage collector, and what the compiler checks instead |
| 3 | A `Command` enum parsed from args | Structs, enums, `match`, `Option` | "Make invalid states unrepresentable" |
| 4 | Proper failures for bad input | `Result`, `?`, custom error types | Errors as values vs Python exceptions |
| 5 | Split into library + binary, with tests | `mod`, `pub`, `use`, unit and integration tests | Library crate vs binary crate, file layout rules, workspaces. **Quiz 1** |
| 6 | Swappable storage backends | Traits, generics, `dyn` | Dependency inversion (ports and adapters) |
| 7 | Data survives restarts | Iterators, closures, `serde` | Append-only log, replay on startup, durability |
| 8 | TCP server with a line protocol | Threads, `Arc<Mutex<T>>`, `Send`/`Sync` | Protocol design, shared-state concurrency vs the GIL |
| 9 | Same server, async | `async`/`await`, `tokio` | Threads vs async, compared to `asyncio` |
| 10 | HTTP API plus a live `/events` SSE stream | `axum`, channels | Pub/sub and the capstone. **Quiz 2** |

Days 8–10 are dense and may spill into an extra day or two.

## How each session works

- Open `lessons/dayNN/lesson.html` in a browser (large type, with a Listen button per section).
- The code is mostly written. You fill the blanks: a missing import, a missing dependency, a file to put in the right place, a few lines to write.
- `./lessons/dayNN/check.sh` tells you when you're done.
- `lessons/dayNN/solution/` is there if you get stuck.

## Candidates for days 11–20

- A Python extension written in Rust (PyO3)
- Publishing a crate, with docs and CI
- A polished CLI with `clap`
- Benchmarking and profiling
- A small Tauri GUI on top of `kv`
