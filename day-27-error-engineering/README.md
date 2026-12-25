# Day 27 — Error Engineering with `thiserror` & `anyhow`

Part II — Beyond the Book · Prerequisite: Day 11 (error handling) · Time: ~80 min

> **Part II — Beyond the Book.** You should already know: Day 11 (error handling). New words are defined as they appear.
> Try-it boxes run in this page; the full project runs on your machine (commands below).

### Warm-up (runs in this page)
```rust,playground
use std::fmt;
#[derive(Debug)]
enum ShopError { OutOfStock(String) }
impl fmt::Display for ShopError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self { Self::OutOfStock(item) => write!(f, "{item} is out of stock") }
    }
}
impl std::error::Error for ShopError {}
fn main() { println!("{}", ShopError::OutOfStock("bolts".into())); }
```
**Predict:** What prints? **What happens:** `bolts is out of stock` — writing this by hand is exactly what the `thiserror` crate shortens in the lesson below.

## Objectives

- Design a typed library error with `thiserror`: `#[error]`, `#[source]`, `#[from]`.
- Keep the error chain intact and print it with `{:#}` / `.chain()`.
- Add context at the application boundary with `anyhow::Context`.
- Use `ensure!` / `bail!` for preconditions instead of `panic!`.
- Still match on the concrete error type when the caller must react differently.
- Explain the library-vs-binary split: typed errors inside, erased errors outside.

## Pre-read

- `thiserror` docs: <https://docs.rs/thiserror/latest/thiserror/>
- `anyhow` docs: <https://docs.rs/anyhow/latest/anyhow/>
- Book Ch 9.3 (when to panic): <https://doc.rust-lang.org/book/ch09-03-to-panic-or-not-to-panic.html>
- `std::error::Error`: <https://doc.rust-lang.org/std/error/trait.Error.html>

## Demo

`cargo run --manifest-path day-27-error-engineering/Cargo.toml` prints:

1. `--- Typed errors ---`: a successful parse and the full `source()` chain for `"many"`.
2. `--- Operations ---`: restock/ship, then `insufficient stock` and `not found`.
3. `--- anyhow context ---`: a missing file reported as
   `load inventory file: io error: ...: No such file or directory`, with each link.
4. `--- ensure / bail ---`: port `80` rejected, port `8080` accepted; mode `turbo` rejected.
5. `--- typed error still matchable ---`: the caller matches `InsufficientStock`
   and reads `available` instead of parsing a string.

## Tasks

### 1. Reject zero quantity

Steps: add `#[error("quantity must be greater than zero")] ZeroQuantity` and return
it from `restock` and `ship` when `quantity == 0`.

Acceptance: `restock("bolt", 0)` and `ship("bolt", 0)` both return `ZeroQuantity`;
tests cover both; the demo prints the message once.

### 2. `#[from]` for `ParseIntError`

Steps: add a variant `BadNumber(#[from] std::num::ParseIntError)` and a function
`parse_quantity_from(value: &str) -> Result<u32>` that uses `?` instead of
`map_err`. Keep the richer `InvalidQuantity` variant for the original function
and write a comment explaining when each is appropriate.

Acceptance: `parse_quantity_from("nope")` returns `BadNumber` and `source()` is
`Some`; both variants are tested.

### 3. Context at the boundary

Steps: in `main`, wrap `load_from(&missing)` with
`.context(format!("load {}", missing.display()))`; print `{error:#}` and iterate
`error.chain()`.

Acceptance: the output contains the file path once, then the `io error` line, then
the OS message; no information is lost.

### 4. Transparent wrapper

Steps: add `#[error(transparent)] Wrapped(#[from] InventoryError)` to a second
error enum and implement `From<InventoryError>` for it. Show that `Display` and
`source()` pass straight through.

Acceptance: `Wrapped(NotFound("x".into())).to_string() == "item `x` not found"`
and `source()` returns the inner error; a test asserts both.

### 5. Retryable classification

Steps: add `impl InventoryError { fn is_retryable(&self) -> bool }` returning
`true` for `Io` and `InsufficientStock`, `false` for the rest. Use it in `main`
to choose between "retry later" and "fix the request".

Acceptance: a test asserts the classification for all six variants; the demo
prints the decision for at least one retryable and one fatal error.

## Stretch

- Replace `anyhow` in `main` with `eyre` and compare the report format.
- Add `#[non_exhaustive]` to `InventoryError` and explain the semver implications.
- Implement `std::error::Error::provide` for a custom `RequestId` context
  (nightly-only API — read the docs, do not add it to this crate).
- Read `anyhow::Error::downcast_ref` and write a function that recovers an
  `InventoryError` from an `anyhow::Error`.

## Definition of Done checklist

- [ ] `cargo run --manifest-path day-27-error-engineering/Cargo.toml` shows all five sections
- [ ] `cargo fmt --check --manifest-path day-27-error-engineering/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-27-error-engineering/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-27-error-engineering/Cargo.toml` all green (≥ 12 tests after tasks)
- [ ] Quiz 13 in `quizzes.md` answered (`#[from]`, `source`, anyhow context)

## Resources

- `thiserror`: <https://docs.rs/thiserror/latest/thiserror/>
- `anyhow`: <https://docs.rs/anyhow/latest/anyhow/>
- Rust Error Handling book (community): <https://www.lurklurk.org/effective-rust/errors.html>
- `std::error::Error`: <https://doc.rust-lang.org/std/error/trait.Error.html>
- Rust API Guidelines — errors: <https://rust-lang.github.io/api-guidelines/interoperability.html#error-types-are-meaningful-and-well-behaved-c-good>
