# Day 08 — Enums & Pattern Matching

Phase: Core types · Book: Ch 6 · Time: ~60 min

## Objectives

- Define `enum LogSeverity` with unit (`Info`, `Warning`) and payload (`Critical(String)`) variants.
- Dispatch exhaustively with `match` in `handle_log`.
- Bind payload data (`Critical(subsystem)`) and interpolate it in output.
- Contrast `match` vs `if let` for single-variant handling.
- Add a pure `level(&self) -> u8` method and test it.

## Pre-read

- Book Ch 6 (Enums & Matching): <https://doc.rust-lang.org/book/ch06-00-enums.html>
- Book Ch 6.2 (`match`): <https://doc.rust-lang.org/book/ch06-02-match-control-flow-construct.html>
- Video: Let's Get Rusty (enums episode): <https://www.youtube.com/@letsgetrusty>

## Demo

`cargo run --manifest-path day-08-enums-matching/Cargo.toml` prints:

1. `💡 INFO: System operating normally.` (`LogSeverity::Info`).
2. `⚠️ WARNING: High resource usage detected.` (`LogSeverity::Warning`).
3. `🚨 CRITICAL ERROR: Component 'Database' has crashed!`
   (`LogSeverity::Critical(String::from("Database"))` — payload bound in `match`).

## Tasks

### 1. Predict the non-exhaustive-match error

Steps: delete the `Warning` arm, predict the error code, then compile.

Acceptance: `cargo build --manifest-path day-08-enums-matching/Cargo.toml` fails with
`E0004` (non-exhaustive patterns, `Warning` not covered); restoring the arm fixes it.

### 2. Add a `Debug(String)` variant

Steps: add `Debug(String)`, handle it in `match` (e.g. `🔧 DEBUG: {msg}`), construct
one in `main` and pass it to `handle_log`.

Acceptance: `cargo run --manifest-path day-08-enums-matching/Cargo.toml` prints all four
lines including your `DEBUG` line.

### 3. `if let` for the critical case

Steps: in `main`, add an `if let LogSeverity::Critical(sys) = &log3`-style check that
prints `escalating {sys}` without touching the other two logs.

Acceptance: `cargo run --manifest-path day-08-enums-matching/Cargo.toml` prints the extra
`escalating Database` line and nothing else changes.

### 4. Payload with data: `Critical { subsystem, code }` (struct variant)

Steps: convert `Critical(String)` to `Critical { subsystem: String, code: u32 }`,
update the `match` arm and the `log3` construction.

Acceptance: `cargo run --manifest-path day-08-enums-matching/Cargo.toml` prints
`Component 'Database'` plus your code (e.g. `#500`).

### 5. Test a pure method

Steps: add `impl LogSeverity { fn level(&self) -> u8 }` (`Info=0, Warning=1, Debug=2,
Critical=3`) and a `#[cfg(test)] mod tests` asserting all levels.

Acceptance: `cargo test --manifest-path day-08-enums-matching/Cargo.toml` passes
`assert_eq!(LogSeverity::Info.level(), 0)` through `Critical(..).level() == 3`.

## Stretch

- Return `Option<&str>` subsystem accessor (`critical_subsystem`) — `Some` only for `Critical`; test `None` for `Info`.
- Replace `handle_log` prints with a `fn render(&self) -> String` and assert exact strings in tests.

## Definition of Done checklist

- [ ] `cargo run --manifest-path day-08-enums-matching/Cargo.toml` shows info/warning/critical lines
- [ ] `cargo fmt --check --manifest-path day-08-enums-matching/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-08-enums-matching/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-08-enums-matching/Cargo.toml` all green (your Task 5 tests)
- [ ] Matching quiz in `quizzes.md` answered (enums, `match`, payloads)

## Resources

- Rust Book Ch 6: <https://doc.rust-lang.org/book/ch06-00-enums.html>
- `Option` / `Result` enums: <https://doc.rust-lang.org/std/option/enum.Option.html>
- Rustlings (enums): <https://github.com/rust-lang/rustlings>
- Exercism Rust track: <https://exercism.org/tracks/rust>
