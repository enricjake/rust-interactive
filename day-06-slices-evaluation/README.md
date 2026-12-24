# Day 06 — Slices & Week-1 Evaluation

Phase: Ownership · Book: Ch 4.3 + Week-1 review · Time: ~90 min

## Objectives

- Explain string/array slices (`&str`, `&[u32]`) as borrowed views (ptr + len).
- Trace this day's `OperationalLog` evaluation: `display_status(&self)`,
  `record_failure(&mut self)`, and the `simulated_impacts` iteration loop.
- State `evaluate_impact(impact, threshold) -> bool` and its boundary behavior (`>=`).
- Convert fixed-array iteration to slice-taking functions (`&[u32]`).
- Promote the inline `test_evaluate_impact` / `test_record_failure` checks into `cargo test`.

## Pre-read

- Book Ch 4.3 (Slice Type): <https://doc.rust-lang.org/book/ch04-03-slices.html>
- Book Ch 4 recap: <https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html>
- Course: Microsoft Learn Rust path (ownership module): <https://learn.microsoft.com/en-us/training/paths/rust-first-steps/>

## Demo

`cargo run --manifest-path day-06-slices-evaluation/Cargo.toml` prints:

1. `Service: 'dorkserver_backend' (Threshold: 50)` via `display_status(&self)`.
2. `--- Starting Data Evaluation Loop ---` then one alert/stable line per impact in
   `[12, 55, 34, 89, 42]` (`record_failure(&mut self)`), ending with
   `Total severe failures recorded: 2` (55 and 89 clear the threshold).
3. `--- Evaluating Impact Scores ---` with `Impact Score: N | Meets Severity Threshold: bool`
   per element via `evaluate_impact` (note: second loop consumes by value — see Task 1).

## Tasks

### 1. Take slices instead of arrays

Steps: add `fn severe_count(impacts: &[u32], threshold: u32) -> usize` using
`impacts.iter().filter(|&&i| i >= threshold).count()`. Call it with the full array,
`&simulated_impacts[1..4]`, and an empty `&[]`.

Acceptance: `cargo run --manifest-path day-06-slices-evaluation/Cargo.toml` prints
`2` for the full array, `1` for `[1..4]`, `0` for empty — same logic, three shapes.

### 2. Write `first_word`

Steps: implement the Book's `fn first_word(s: &str) -> &str` (bytes loop or
`split_whitespace().next()`), returning a slice into the input.

Acceptance: `cargo test --manifest-path day-06-slices-evaluation/Cargo.toml` passes
`assert_eq!(first_word("dorkserver backend"), "dorkserver")` and the empty-string case.

### 3. Slice the impact window

Steps: in `main`, bind `let window = &simulated_impacts[1..4];` and run both the
`record_failure` loop and `evaluate_impact` loop over `window` on a fresh log.

Acceptance: `cargo run --manifest-path day-06-slices-evaluation/Cargo.toml` shows the
window run recording exactly `2` failures (55, 89) without touching the original loop.

### 4. Borrow-checker prediction: `&` then `&mut`

Steps: hold an immutable borrow (`let status = &core_log.service_name;`) across a
`core_log.record_failure(..)` call. Predict the error, compile, then fix with a scope.

Acceptance: `cargo build --manifest-path day-06-slices-evaluation/Cargo.toml` fails with
`E0502` (immutable borrow while mutably borrowed); the scoped version builds clean.

### 5. Promote inline checks to real tests

Steps: move `test_evaluate_impact` / `test_record_failure` bodies into
`#[cfg(test)] mod tests` (`evaluate_impact_edges`, `record_failure_counts`),
keeping boundary `50 >= 50 == true`.

Acceptance: `cargo test --manifest-path day-06-slices-evaluation/Cargo.toml` passes both
tests and `cargo run` output is unchanged.

## Stretch

- Add `fn top_impact(impacts: &[u32]) -> Option<u32>` via iterators; test empty vs non-empty.
- Make `record_failure` return `bool` (severe or not) and assert the return in your tests.

## Definition of Done checklist

- [ ] `cargo run --manifest-path day-06-slices-evaluation/Cargo.toml` shows status + 2 severe failures
- [ ] `cargo fmt --check --manifest-path day-06-slices-evaluation/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-06-slices-evaluation/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-06-slices-evaluation/Cargo.toml` all green (Task 5 tests)
- [ ] Matching quiz in `quizzes.md` answered (slices, borrowing, Week-1 review)

## Resources

- Rust Book Ch 4.3: <https://doc.rust-lang.org/book/ch04-03-slices.html>
- `std::slice`: <https://doc.rust-lang.org/std/slice/index.html>
- Rustlings (slices): <https://github.com/rust-lang/rustlings>
- Exercism Rust track: <https://exercism.org/tracks/rust>
