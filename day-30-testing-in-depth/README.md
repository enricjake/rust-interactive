# Day 30 — Testing in Depth

Part II — Beyond the Book · Prerequisite: Day 13 (testing basics) · Time: ~90 min

> **Part II — Beyond the Book.** You should already know: Day 13 (testing basics). New words are defined as they appear.
> Try-it boxes run in this page; the full project runs on your machine (commands below).

### Warm-up (runs in this page)
```rust,playground,tests
fn clamp(v: i32, lo: i32, hi: i32) -> i32 { v.clamp(lo, hi) }
fn main() { println!("{}", clamp(5, 0, 3)); }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn clamps_high() { assert_eq!(clamp(9, 0, 3), 3); }
    #[test] fn clamps_low() { assert_eq!(clamp(-1, 0, 3), 0); }
}
```
**Predict:** Does Run tests pass? **What happens:** `clamp(5, 0, 3)` in main prints `3`; the test run checks both boundaries automatically.

## Objectives

- Split a crate into `src/lib.rs` + `src/main.rs` so tests can import the public API.
- Write **integration tests** in `tests/` that see only the public surface.
- Keep examples honest with **doc tests** (`cargo test` runs them).
- Assert invariants over generated inputs with **property tests** (`proptest`).
- Measure instead of guessing with **Criterion** benchmarks (`cargo bench`).
- Control the runner: `--nocapture`, `--ignored`, `--test <name>`, `--test-threads`.

## Pre-read

- Book Ch 11 (all three sections): <https://doc.rust-lang.org/book/ch11-00-testing.html>
- Cargo Book — tests and benches layout: <https://doc.rust-lang.org/cargo/guide/project-layout.html>
- `proptest` book: <https://proptest-rs.github.io/proptest/intro.html>
- Criterion user guide: <https://bheisler.github.io/criterion.rs/book/criterion_rs.html>

## Demo

`cargo run --manifest-path day-30-testing-in-depth/Cargo.toml` prints the four
functions, the four `parse_range` outcomes, and the test commands.

The real output is from the runner:

```sh
cargo test --manifest-path day-30-testing-in-depth/Cargo.toml
```

runs **6 unit tests + 4 integration tests (1 ignored) + 3 property tests + 4 doc tests**.
`cargo bench` runs the Criterion benchmark (not part of `cargo test`).

## Tasks

### 1. Add a second ignored slow test

Steps: `tests/api.rs` already ships one `#[ignore]`d test. Add another
`#[test] #[ignore = "reason"]` that builds a large `HashMap`; run `cargo test`
(it reports `2 ignored`) and then `cargo test -- --ignored`.

Acceptance: the default run passes with both tests ignored; the `--ignored` run
executes both and passes.

### 2. Test the error `Display`

Steps: add an integration test asserting `RangeError::Reversed.to_string() == "low is greater than high"`
and `RangeError::NotANumber("x".into()).to_string() == "not a number: `x`"`.

Acceptance: `cargo test --test api` passes the new assertions.

### 3. Property-test `word_count`

Steps: add a proptest that generates `Vec<String>` of 0–20 non-empty words, joins
them with a mix of spaces and tabs, and asserts `word_count(&text) == words.len()`.

Acceptance: `cargo test --test properties` passes; deliberately break `word_count`
(use `split(' ')` instead of `split_whitespace`) and confirm proptest finds a
failing input, then revert.

### 4. Benchmark `parse_range`

Steps: add `bench_parse_range` to `benches/parse.rs` with `c.bench_function` over
`"10..20"`; run `cargo bench` and record the time in a comment.

Acceptance: `cargo bench` completes and prints a time; the benchmark is
`black_box`-wrapped so the optimizer cannot remove it.

### 5. Doc test a panic

Steps: add a `# Panics` section to `clamp`'s docs with a doc test that uses
`#[should_panic]` (doc tests support it) for `clamp(1, 10, 0)`.

Acceptance: `cargo test --doc` passes and reports the new doc test.

## Stretch

- Add `cargo-nextest` (`cargo install cargo-nextest`) and compare its output with `cargo test`.
- Measure coverage with `cargo llvm-cov` and find the least-covered function.
- Replace the hand-written `RangeError` with `thiserror` (Day 27) and re-run all tests.
- Add a `tests/common/mod.rs` helper module and use it from two integration files.
- Explain why `#[should_panic]` tests are weaker than `Result`-returning tests.

## Definition of Done checklist

- [ ] `cargo run --manifest-path day-30-testing-in-depth/Cargo.toml` prints the demo
- [ ] `cargo fmt --check --manifest-path day-30-testing-in-depth/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-30-testing-in-depth/Cargo.toml -- -D warnings` zero warnings (benches included)
- [ ] `cargo test --manifest-path day-30-testing-in-depth/Cargo.toml` green: unit + integration + properties + doc tests
- [ ] `cargo bench --manifest-path day-30-testing-in-depth/Cargo.toml --no-run` builds the benchmark
- [ ] Quiz 18 in `quizzes.md` answered (test kinds, `--ignored`, proptest, criterion)

## Resources

- Book Ch 11: <https://doc.rust-lang.org/book/ch11-00-testing.html>
- Cargo Book — tests: <https://doc.rust-lang.org/cargo/guide/tests.html>
- `proptest`: <https://proptest-rs.github.io/proptest/intro.html>
- Criterion: <https://bheisler.github.io/criterion.rs/book/criterion_rs.html>
- `cargo-nextest`: <https://nexte.st/>
- `cargo-llvm-cov`: <https://github.com/taiki-e/cargo-llvm-cov>
