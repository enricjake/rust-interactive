# Day 19 — Minigrep, Part 1 (Single-File I/O Project)

Phase: Applied Rust · Book: Ch 12.1–12.2 · Time: ~90 min

## Objectives

- Parse CLI args into `Config::build(impl Iterator<Item = String>)` (skip argv[0], two `match`es).
- Implement case-sensitive `search` and case-insensitive `search_case_insensitive` (lowercase both sides).
- Wire `run(config) -> Result<(), Box<dyn Error>>` (`fs::read_to_string` + `?` + print matches).
- Write `main() -> Result<(), Box<dyn Error>>` with demo mode (creates `/tmp/day14_poem.txt`, searches `"frog"`).
- Cover it all with the 7 built-in tests; note Day 20 refactors this file into modules.

## Pre-read

- Book Ch 12 (I/O Project): <https://doc.rust-lang.org/book/ch12-00-an-io-project.html>
- Book Ch 12.1 (CLI args): <https://doc.rust-lang.org/book/ch12-01-accepting-command-line-arguments.html>
- Book Ch 12.2 (Reading a file): <https://doc.rust-lang.org/book/ch12-02-reading-a-file.html>
- Video: Let's Get Rusty (minigrep build): <https://www.youtube.com/@letsgetrusty>

## Demo

`cargo run --manifest-path day-19-minigrep/Cargo.toml` (no args → demo mode) prints:

1. `=== Day 19: minigrep (Part 1) ===` + usage hints for explicit args.
2. `Found 1 match(es) for "frog" in /tmp/day14_poem.txt:` + `How public, like a frog`.
   (Demo file is the Dickinson poem; `IGNORE_CASE=1` previews Day 20 behavior.)
3. With args: `cargo run --manifest-path day-19-minigrep/Cargo.toml -- frog /tmp/day14_poem.txt`
   prints the same hit; a no-hit query prints `No matches for ".." in ..`.

## Tasks

### 1. `Config::build` happy path

Steps: read `Config::build`, trace `args.next()` (skip binary name) + two `match`es,
then run the existing `config_build_ok` test.

Acceptance: `cargo test --manifest-path day-19-minigrep/Cargo.toml config_build_ok` passes
(`query == "query"`, `file_path == "file.txt"`).

### 2. Missing-arg errors

Steps: predict the `Err` strings for zero/one extra args, then run
`config_missing_query` and `config_missing_file_path`.

Acceptance: `cargo test --manifest-path day-19-minigrep/Cargo.toml` passes both
(`"Didn't get a query string"` / `"Didn't get a file path"`); CLI run with one arg
exits non-zero via `main`'s `?`.

### 3. Case-sensitive `search`

Steps: hand-trace `search("duct", ..)` over the 4-line fixture (why is `"Duct tape."`
excluded?), then run `case_sensitive`.

Acceptance: `cargo test --manifest-path day-19-minigrep/Cargo.toml case_sensitive` passes
(`== vec!["safe, fast, productive."]`).

### 4. Case-insensitive variant

Steps: explain why `search_case_insensitive` returns original-case lines while comparing
lowercased; run `case_insensitive` (`"rUsT"` → `["Rust:", "Trust me."]`).

Acceptance: `cargo test --manifest-path day-19-minigrep/Cargo.toml case_insensitive` passes;
changing the fixture to `"RUST"`-only still matches.

### 5. End-to-end CLI + env var

Steps: create `/tmp/day14_mine.txt` with 3 lines (one containing `needle`), run
case-sensitive, then `IGNORE_CASE=1` with an uppercase query.

Acceptance: `cargo run --manifest-path day-19-minigrep/Cargo.toml -- needle /tmp/day14_mine.txt`
prints `Found 1 match(es)`; `IGNORE_CASE=1 ... -- NEEDLE ...` also matches;
`run_on_missing_file_returns_err` passes.

## Stretch

- Add `--ignore-case` CLI flag that ORs with `IGNORE_CASE` (forerunner of Day 20's refactor).
- Print line numbers (`1: ...`) by switching `lines()` to `lines().enumerate()` in `run`.

## Definition of Done checklist

- [ ] `cargo run --manifest-path day-19-minigrep/Cargo.toml` demo finds the `frog` line
- [ ] `cargo fmt --check --manifest-path day-19-minigrep/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-19-minigrep/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-19-minigrep/Cargo.toml` all green (7 built-in tests)
- [ ] Matching quiz in `quizzes.md` answered (`Config`, `search`, `?`, Day 20 refactor preview)

## Resources

- Rust Book Ch 12: <https://doc.rust-lang.org/book/ch12-00-an-io-project.html>
- `std::env::args`: <https://doc.rust-lang.org/std/env/fn.args.html>
- Rustlings (I/O + errors): <https://github.com/rust-lang/rustlings>
- Exercism Rust track: <https://exercism.org/tracks/rust>
