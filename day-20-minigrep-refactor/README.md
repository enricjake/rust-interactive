# Day 20 — Minigrep Refactor (Modules, Env, Error Output)

Phase: Applied Rust · Book: Ch 12.3–12.6 · Time: ~90 min

## Objectives

- Split a binary into `src/main.rs` + `src/config.rs` + `src/search.rs` (`mod config; mod search;`).
- Parse CLI args with `Config::build(impl Iterator<Item = String>)`.
- Read `IGNORE_CASE` env var for case-insensitive search.
- Propagate errors with `?` in `run()`; `main() -> Result` with `eprintln!` + `process::exit(1)`.

## Pre-read

- Book Ch 12.3 (Refactoring): <https://doc.rust-lang.org/book/ch12-03-improving-error-handling-and-modularity.html>
- Book Ch 12.4–12.6 (TDD search, env vars, stderr): <https://doc.rust-lang.org/book/ch12-04-testing-the-librarys-functionality.html>

## Demo

- Bare `cargo run --manifest-path day-20-minigrep-refactor/Cargo.toml` → demo mode: creates `/tmp/day15_poem.txt` if missing, searches `"frog"`, prints the matching line.
- `cargo run --manifest-path day-20-minigrep-refactor/Cargo.toml -- Frog /tmp/day15_poem.txt` → case-sensitive hit.
- `IGNORE_CASE=1 cargo run --manifest-path day-20-minigrep-refactor/Cargo.toml -- frog /tmp/day15_poem.txt` → case-insensitive hit.

## Tasks

### 1. `Config::build` from iterator

Steps: in `src/config.rs`, skip argv[0], `match` next two args, derive `ignore_case` from `env::var("IGNORE_CASE").is_ok()`.

Acceptance: `cargo test --manifest-path day-20-minigrep-refactor/Cargo.toml` passes `config_ok_parses_query_and_path` and `config_missing_args_errs`.

### 2. Case-sensitive `search`

Steps: in `src/search.rs`, `contents.lines().filter(|l| l.contains(query)).collect()`.

Acceptance: `cargo test` passes `search_case_sensitive` (`search("Frog", POEM) == ["How public, like a Frog"]`).

### 3. Case-insensitive search

Steps: implement `search_case_insensitive` lowering both sides.

Acceptance: `cargo test` passes `search_case_insensitive` (`search_case_insensitive("frog", POEM)` finds `"Frog"` line).

### 4. No-results + missing-file errors

Steps: return empty `Vec` on no match; `run()` uses `fs::read_to_string(&config.file_path)?`.

Acceptance: `cargo test` passes `search_no_results_is_empty` and `run_missing_file_errs` (`run(missing-path-config).is_err()`).

### 5. `main` error handling

Steps: `main() -> Result<_, Box<dyn Error>>`; `unwrap_or_else` + `eprintln!` + `exit(1)` on bad args; same on `run` error.

Acceptance: `cargo run --manifest-path day-20-minigrep-refactor/Cargo.toml -- only-one-arg 2>&1` exits `1` with `Argument error:` on stderr.

### 6. Demo mode

Steps: when `args.len() <= 1`, `ensure_demo_file()` then `run()` with query `"frog"`.

Acceptance: `cargo run --manifest-path day-20-minigrep-refactor/Cargo.toml` prints `Created/verified demo file: /tmp/day15_poem.txt` and a `frog` match (with `IGNORE_CASE=1`).

## Stretch

- Add `--ignore-case` CLI flag that ORs with the env var.
- Stream the file with `BufReader` instead of `read_to_string` for huge inputs.

## Definition of Done checklist

- [ ] `cargo fmt --check --manifest-path day-20-minigrep-refactor/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-20-minigrep-refactor/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-20-minigrep-refactor/Cargo.toml` all green (≥6 tests across modules)
- [ ] `cargo run --manifest-path day-20-minigrep-refactor/Cargo.toml` demo works; missing-file run errors to stderr with exit 1
- [ ] No `unwrap()` in non-test code

## Resources

- Rust Book Ch 12: <https://doc.rust-lang.org/book/ch12-00-an-io-project.html>
- `std::env::args`: <https://doc.rust-lang.org/std/env/fn.args.html>
