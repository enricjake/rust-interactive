# Day 17 — Writing Automated Tests

Phase: Quality Rust · Book: Ch 11 · Time: ~75 min

## Objectives

- Structure unit tests with `#[cfg(test)] mod tests` + `#[test]` in the same file.
- Assert with `assert!` / `assert_eq!` / `assert_ne!` (incl. custom failure messages).
- Test panics (`#[should_panic(expected = ..)]`) and fallible code (`-> Result<(), String>`).
- Cover this crate's API: `shipping_cost`, `stock_lookup`, `search`, `Rectangle`, `greeting`.
- Control runs: `--nocapture`, `--ignored`, and non-test helpers (no `#[test]`).

## Pre-read

- Book Ch 11 (Testing): <https://doc.rust-lang.org/book/ch11-00-testing.html>
- Book Ch 11.1 (Writing Tests): <https://doc.rust-lang.org/book/ch11-01-writing-tests.html>
- Book Ch 11.2 (Running Tests): <https://doc.rust-lang.org/book/ch11-02-running-tests.html>
- Video: Rust Crash Course testing section: <https://www.youtube.com/watch?v=zF34dRivLOw>

## Demo

`cargo run --manifest-path day-17-testing/Cargo.toml` prints:

1. `=== Day 17 ===` + hint to run `cargo test -- --nocapture`.
2. `shipping_cost(1.2, true) = $18.00`, `stock_lookup("widget") = Some(10)`,
   `search("duct", ..)` finding `" safe, fast, productive."`, `can_hold == true`.
3. The `#[cfg(test)]` tip: test code is excluded from `cargo run` builds.

`cargo test --manifest-path day-17-testing/Cargo.toml` runs 12 tests
(11 active + 1 `#[ignore]`d `expensive_integration_like`).

## Tasks

### 1. Run the suite three ways

Steps: run default, then `-- --nocapture`, then `-- --ignored`. Record counts each time.

Acceptance: default shows `11 passed, 1 ignored`; `--ignored` runs
`expensive_integration_like` alone; `--nocapture` reveals any `println!` output.

### 2. Cover `Rectangle::area`

Steps: add `fn area_is_product` asserting `Rectangle::new(3, 4).area() == 12`
using the existing `make_rects` helper style.

Acceptance: `cargo test --manifest-path day-17-testing/Cargo.toml` reports 12 passed
(your test by name: `tests::area_is_product`).

### 3. Negative weight panics

Steps: extend `shipping_zero_weight_panics` coverage with `shipping_cost(-1.0, true)`
in a new `#[should_panic(expected = "weight must be positive")]` test.

Acceptance: `cargo test --manifest-path day-17-testing/Cargo.toml` passes the new test;
removing `expected =` still passes but is less precise — keep the `expected` form.

### 4. `Result`-style search test

Steps: mirror `search_finds_match` with a `-> Result<(), String>` test asserting
case-sensitivity (`search("rust", "Rust\nrust\nRUST") == ["rust"]`), `Err(...)` on mismatch.

Acceptance: `cargo test --manifest-path day-17-testing/Cargo.toml` passes it, and swapping
the expectation to `["Rust"]` fails with your custom `Err` message visible.

### 5. Zero-stock vs unknown item

Steps: add asserts `stock_lookup("doohickey") == Some(0)` and
`stock_lookup("unknown") == None`, explaining why `Some(0)` differs from `None`.

Acceptance: `cargo test --manifest-path day-17-testing/Cargo.toml` passes
`stock_zero_vs_unknown` (extend `stock_known_items` or add a new test).

## Stretch

- Add an integration test in `tests/cli.rs` (create the dir) calling the crate's `search`; run the full suite.
- Make `shipping_cost` return `Result<f64, String>` instead of panicking; update all callers + tests.

## Definition of Done checklist

- [ ] `cargo run --manifest-path day-17-testing/Cargo.toml` shows the demo values
- [ ] `cargo fmt --check --manifest-path day-17-testing/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-17-testing/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-17-testing/Cargo.toml` all green (12 built-in + your 3–4 new tests)
- [ ] Matching quiz in `quizzes.md` answered (`#[test]`, `should_panic`, `Result` tests)

## Resources

- Rust Book Ch 11: <https://doc.rust-lang.org/book/ch11-00-testing.html>
- `cargo test` reference: <https://doc.rust-lang.org/cargo/commands/cargo-test.html>
- Rustlings (tests): <https://github.com/rust-lang/rustlings>
- Exercism Rust track: <https://exercism.org/tracks/rust>
