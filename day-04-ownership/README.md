# Day 04 — Ownership & Move Semantics

Phase: Ownership · Book: Ch 4.1 · Time: ~60 min

## Objectives

- State the three ownership rules and what `String` owns on the heap.
- Explain why `let s2 = s1;` *moves* (not copies) a `String`.
- Predict use-after-move compile errors (`E0382`) before running.
- Contrast move types (`String`) with `Copy` types (`i32`, `bool`).
- Fix a move with `.clone()` and explain its cost.

## Pre-read

- Book Ch 4 (Ownership): <https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html>
- Book Ch 4.1 (What is Ownership): <https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html>
- Video: Let's Get Rusty (ownership series): <https://www.youtube.com/@letsgetrusty>

## Demo

`cargo run --manifest-path day-04-ownership/Cargo.toml` prints:

1. `s2 says: Rust` — `s1` was moved into `s2`, so only `s2` is valid.
2. Nothing else: the `println!("s1 says: {}", s1)` line stays commented out because
   uncommenting it is a compile error (use of moved value `s1`).

## Tasks

### 1. Uncomment `s1`, predict the error

Steps: uncomment the `s1` print, write down the error code and message you expect,
then compile.

Acceptance: `cargo build --manifest-path day-04-ownership/Cargo.toml` fails with
`E0382` (use of moved value); re-commenting restores a green build.

### 2. `clone()` and compare

Steps: replace `let s2 = s1;` with `let s2 = s1.clone();`, then print *both* `s1`
and `s2`.

Acceptance: `cargo run --manifest-path day-04-ownership/Cargo.toml` prints both
`s1 says: Rust` and `s2 says: Rust` (deep copy, two owners of equal data).

### 3. `Copy` types don't move

Steps: add `let x = 5; let y = x; println!("{x} {y}");` plus the same with
`String` for contrast.

Acceptance: `cargo run --manifest-path day-04-ownership/Cargo.toml` prints `5 5`
for integers, while the `String` version only compiles with `.clone()`.

### 4. Ownership through a function

Steps: write `fn take(s: String) -> String` that prints and returns `s`; call it as
`let s2 = take(s2);` and try using the old binding mid-way.

Acceptance: `cargo run --manifest-path day-04-ownership/Cargo.toml` prints from
inside `take`, and moving-then-using predicts `E0382` before you compile.

### 5. Add a move-behavior test

Steps: add `#[cfg(test)] mod tests` with `fn takes_and_returns(s: String) -> String`
asserting round-trip equality and length.

Acceptance: `cargo test --manifest-path day-04-ownership/Cargo.toml` passes
(`assert_eq!(takes_and_returns(String::from("Rust")), "Rust")`).

## Stretch

- Implement `fn shout(s: String) -> String` returning `s.to_uppercase()` without cloning at the call site.
- Benchmark (with `std::time::Instant`) `clone()` in a 100k-iteration loop vs moving; explain the gap.

## Definition of Done checklist

- [ ] `cargo run --manifest-path day-04-ownership/Cargo.toml` prints the `s2` demo
- [ ] `cargo fmt --check --manifest-path day-04-ownership/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-04-ownership/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-04-ownership/Cargo.toml` all green (your Task 5 test)
- [ ] Matching quiz in `quizzes.md` answered (ownership rules, move vs copy)

## Resources

- Rust Book Ch 4.1: <https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html>
- `String` vs `&str`: <https://doc.rust-lang.org/std/string/struct.String.html>
- Rustlings (move semantics): <https://github.com/rust-lang/rustlings>
- Exercism Rust track: <https://exercism.org/tracks/rust>
