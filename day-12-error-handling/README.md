# Day 12 — Error Handling

Phase: Robust Rust · Book: Ch 9 · Time: ~75 min

## Objectives

- Separate unrecoverable (`panic!`, `unwrap`, `expect`) from recoverable (`Result<T, E>`) failures.
- Use `Option` combinators (`map`, `and_then`, `unwrap_or`, `ok_or`) on the `stock` vec demo.
- Parse with `parse_quantity(&str) -> Result<u32, ParseIntError>` via `match` and `map`.
- Propagate with `?` (`read_username` vs manual-match version, `first_char_upper` with `Option`).
- Design a custom error (`StockError::NotFound / InvalidQuantity`) and propagate it through `ship()`.

## Pre-read

- Book Ch 9 (Error Handling): <https://doc.rust-lang.org/book/ch09-00-error-handling.html>
- Book Ch 9.2 (`Result`): <https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html>
- Book Ch 9.3 (panic vs Result): <https://doc.rust-lang.org/book/ch09-03-to-panic-or-not-to-panic.html>
- Video: Let's Get Rusty (error handling episode): <https://www.youtube.com/@letsgetrusty>

## Demo

`cargo run --manifest-path day-12-error-handling/Cargo.toml` prints:

1. `--- panic! ---`: `unwrap`/`expect` on `Some`/`Ok`, `unwrap_or(0)` and
   `unwrap_or_else` on `Err` (panics stay commented so the run succeeds).
2. `--- Option<T> ---`: `stock.get(0)` match, `get(5) == None`, `if let Some`,
   parse-via-`and_then`, `ok_or("out of stock")` conversions.
3. `--- Result basics ---`: `parse_quantity` on `"42"`, `"  7 "`, `"abc"`, `"-5"`
   (note: `u32` rejects `"-5"`), plus `unwrap_or` fallback and `map` doubling.
4. `--- Propagating with ? ---`: reads `/tmp/day11_username.txt` (created as `dork`)
   via manual + `?` versions, missing-file `Err`, `first_char_upper`, boxed-error mix.
5. `--- Custom errors ---`: `ship` outcomes — `("widget",3)→Ok(7)`, over-order `Err`,
   unknown item `Err`, negative qty `Err` — then the panic-vs-Result guide.

## Tasks

### 1. Trigger the commented panics safely

Steps: uncomment ONE panic line at a time (e.g. `v[99]`), predict the message, run,
then re-comment. Never leave them active together.

Acceptance: `cargo run --manifest-path day-12-error-handling/Cargo.toml` panics with
`index out of bounds` for `v[99]`; re-commented code runs green again.

### 2. `expect` vs `unwrap_or` policy

Steps: in `demo_result_basics`, replace `unwrap_or(0)` with `expect("quantity parse")`
for the `"not_a_number"` input, predict the outcome, run, then revert.

Acceptance: the `expect` version panics with your message; you can state when `expect`
(be loud, bug) beats `unwrap_or` (routine fallback).

### 3. `?` desugar

Steps: rewrite `read_username`'s `File::open(path)?` back into an explicit `match`
returning `Err(e)` early; verify identical behavior on present + missing files.

Acceptance: `cargo run --manifest-path day-12-error-handling/Cargo.toml` prints identical
`Ok("dork")` and `Err` lines for both the manual and `?` versions.

### 4. Extend `ship` + test it

Steps: add `#[cfg(test)] mod tests` covering `ship("widget", 3) == Ok(7)`,
`ship("unknown", 1).is_err()`, `ship("gadget", -2).is_err()`, over-order `Err`.

Acceptance: `cargo test --manifest-path day-12-error-handling/Cargo.toml` passes all four
asserts (`matches!(ship(..), Err(StockError::NotFound(_)))` etc.).

### 5. `main` returns `Result`

Steps: change `fn main()` to `fn main() -> Result<(), Box<dyn std::error::Error>>`,
replace one demo call with `?` propagation, end with `Ok(())`.

Acceptance: `cargo run --manifest-path day-12-error-handling/Cargo.toml` still prints the
full demo and returns exit code `0` (`echo $?`).

## Stretch

- Implement `From<ParseIntError> for StockError` and use a single `?` chain mixing file + parse errors.
- Add `#[should_panic]`-style guard: make `ship` panic on `qty == i32::MIN` (negation overflow) with a documented message.

## Definition of Done checklist

- [ ] `cargo run --manifest-path day-12-error-handling/Cargo.toml` shows all six demo sections
- [ ] `cargo fmt --check --manifest-path day-12-error-handling/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-12-error-handling/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-12-error-handling/Cargo.toml` all green (your Task 4 tests)
- [ ] Matching quiz in `quizzes.md` answered (`panic!` vs `Result`, `?`, `Option` combinators)

## Resources

- Rust Book Ch 9: <https://doc.rust-lang.org/book/ch09-00-error-handling.html>
- `std::result::Result`: <https://doc.rust-lang.org/std/result/enum.Result.html>
- Rustlings (error handling): <https://github.com/rust-lang/rustlings>
- Exercism Rust track: <https://exercism.org/tracks/rust>
