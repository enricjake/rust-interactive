# Day 01 — Hello World, Cargo & Setup

Phase: Foundations · Book: Ch 1 · Time: ~60 min

## Objectives

- Create, build, and run a Cargo project (`cargo new`, `cargo run`, `cargo build`).
- Explain `fn main()` and `println!` as the program entry point and output macro.
- Use `let` (immutable), `let mut` (mutable), and `const` as shown in this day's `main.rs`.
- Read compiler errors for reassignment of immutable bindings.
- NOTE: this day's `main.rs` currently demos variables/mutability/const
  (`age`, `temperature`, `PLANET`) — Task 1 restores a real hello-world for comparison.

## Pre-read

- Book Ch 1 (Getting Started): <https://doc.rust-lang.org/book/ch01-00-getting-started.html>
- Book Ch 1.2 (Hello, World!): <https://doc.rust-lang.org/book/ch01-02-hello-world.html>
- Book Ch 1.3 (Hello, Cargo!): <https://doc.rust-lang.org/book/ch01-03-hello-cargo.html>
- Video: Rust Crash Course (Traversy Media): <https://www.youtube.com/watch?v=zF34dRivLOw>

## Demo

`cargo run --manifest-path day-01-hello-world/Cargo.toml` prints:

1. `I am 25 years old.` (`let age = 25`, inferred `i32`).
2. `Initial temperature: 72.5`, then `Updated temperature: 75` (`let mut temperature: f64`).
3. `We are on Earth` (`const PLANET: &str`).

## Tasks

### 1. Real hello-world + `cargo new` compare

Steps: run `cargo new /tmp/hello_day1`, replace its `main.rs` body with
`println!("Hello, world!");`, run it, then diff its structure against this day's `main.rs`.

Acceptance: `/tmp/hello_day1` prints `Hello, world!` via `cargo run`, and you can
name two differences vs `day-01-hello-world/src/main.rs` (variables vs plain print).

### 2. Break mutability, predict the error

Steps: delete `mut` from `temperature`, predict the error code/message, then run.

Acceptance: `cargo run --manifest-path day-01-hello-world/Cargo.toml` fails with
`E0384` (cannot assign twice to immutable variable); restoring `mut` fixes it.

### 3. `const` rules

Steps: try to reassign `PLANET` (e.g. `PLANET = "Mars";`), then try shadowing it
with `let PLANET = "Mars";`. Predict which compiles before running.

Acceptance: reassignment fails to compile; `let`-shadowing compiles and
`cargo run --manifest-path day-01-hello-world/Cargo.toml` prints the shadowed value.

### 4. Formatting experiment

Steps: add one `println!` using named args (`println!("{age} on {PLANET}")`) and one
`eprintln!` line. Run normally and with stderr suppressed.

Acceptance: `cargo run --manifest-path day-01-hello-world/Cargo.toml 2>/dev/null`
hides the `eprintln!` line but keeps the `println!` lines.

### 5. First `#[test]`

Steps: extract a pure helper (e.g. `fn f_to_c(f: f64) -> f64`) and add
`#[cfg(test)] mod tests` asserting `f_to_c(72.5)` ≈ `22.5`.

Acceptance: `cargo test --manifest-path day-01-hello-world/Cargo.toml` passes your new test.

## Stretch

- Read a name from `std::env::args()` and greet it; fall back to `"world"` when absent.
- Print with `{:?}` vs `{}` for `temperature` and explain which traits each requires.

## Definition of Done checklist

- [ ] `cargo run --manifest-path day-01-hello-world/Cargo.toml` shows all demo lines
- [ ] `cargo fmt --check --manifest-path day-01-hello-world/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-01-hello-world/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-01-hello-world/Cargo.toml` all green (your Task 5 test)
- [ ] Matching quiz in `quizzes.md` answered (Day 01: `println!`, `.rs`, `main`)

## Resources

- Rust Book Ch 1: <https://doc.rust-lang.org/book/ch01-00-getting-started.html>
- `println!` / formatting: <https://doc.rust-lang.org/std/macro.println.html>
- Rustlings (setup + intro exercises): <https://github.com/rust-lang/rustlings>
- Exercism Rust track: <https://exercism.org/tracks/rust>
