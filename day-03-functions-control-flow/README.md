# Day 03 — Functions & Control Flow

Phase: Foundations · Book: Ch 3.3–3.5 · Time: ~60 min

## Objectives

- Write `fn`s with params, return types, and expression-tail returns.
- Tell expressions apart from statements.
- Branch with `if/else`, loop with `loop`/`while`/`for` (incl. `break` value).
- Implement iterative Fibonacci, an F-to-C converter, and a `first_word` slice fn.

## Pre-read

- Book Ch 3.3 (Functions): <https://doc.rust-lang.org/book/ch03-03-how-functions-work.html>
- Book Ch 3.5 (Control Flow): <https://doc.rust-lang.org/book/ch03-05-control-flow.html>

## Demo

`cargo run --manifest-path day-03-functions-control-flow/Cargo.toml` prints:

1. `fib(0..=10)` table.
2. 32/68/100/212 °F → °C conversions.
3. `first_word` for four inputs.
4. `if/else` classification of −3/0/4/7.
5. `loop` break value (16), `while` countdown, `for` sum 1..=100 = 5050.

## Tasks

### 1. Fibonacci (iterative)

Steps: implement `fibonacci(n: u32) -> u64` with `match` base cases + `for 2..=n` loop.

Acceptance: `cargo test --manifest-path day-03-functions-control-flow/Cargo.toml` passes `fib_known_values` (`fibonacci(10) == 55`).

### 2. F-to-C converter

Steps: implement `fahrenheit_to_celsius(f: f64) -> f64` as `(f − 32) × 5 / 9`.

Acceptance: `cargo test` passes `freezing_and_boiling_points` (`32°F → 0.0`, `212°F → 100.0` within `EPSILON`).

### 3. First-word slice fn

Steps: implement `first_word(&str) -> &str` via `find(' ')` + slicing (no allocation).

Acceptance: `cargo test` passes `first_word_cases` (`first_word("hello world") == "hello"`).

### 4. `loop` with break value

Steps: implement `loop_with_break_value(limit)` doubling until `> limit`, `break counter`.

Acceptance: `cargo test` passes `loop_break_value_doubles_past_limit` (`loop_with_break_value(10) == 16`).

### 5. `while` countdown + `for` sum

Steps: implement `countdown_while(u32) -> Vec<u32>` and `sum_for(u32) -> u32`.

Acceptance: `cargo test` passes `countdown_collects_descending` (`countdown_while(3) == [3,2,1]`) and `for_sum_matches_formula` (`sum_for(100) == 5050`).

## Stretch

- Recursive Fibonacci with memoization; benchmark vs iterative for n = 35.
- Rewrite `first_word` to skip leading spaces and handle Unicode boundaries safely.

## Definition of Done checklist

- [ ] `cargo fmt --check --manifest-path day-03-functions-control-flow/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-03-functions-control-flow/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-03-functions-control-flow/Cargo.toml` all green (9 tests)
- [ ] `cargo run --manifest-path day-03-functions-control-flow/Cargo.toml` shows all demos
- [ ] No `unwrap()` in non-test code

## Resources

- Rust Book Ch 3: <https://doc.rust-lang.org/book/ch03-00-common-programming-concepts.html>
- Rust by Example — flow control: <https://doc.rust-lang.org/rust-by-example/flow_control.html>
