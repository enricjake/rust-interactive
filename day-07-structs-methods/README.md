# Day 07 — Structs & Methods

Phase: Core types · Book: Ch 5 · Time: ~60 min

## Objectives

- Define a `struct Package` grouping `name`, `weight`, `expedited`, `tracking_number`.
- Implement methods (`calculate_shipping`, `print_manifest`) taking `&self`.
- Instantiate two packages (expedited keyboard vs standard textbook) and call methods.
- Verify the pricing rule: `weight * 2.5`, plus `$15` when expedited.
- Add an associated function (`new`) and a `#[test]` for the pricing math.

## Pre-read

- Book Ch 5 (Structs): <https://doc.rust-lang.org/book/ch05-00-using-structs-to-structure-related-data.html>
- Book Ch 5.3 (Method Syntax): <https://doc.rust-lang.org/book/ch05-03-method-syntax.html>
- Course: Microsoft Learn Rust path (structs module): <https://learn.microsoft.com/en-us/training/paths/rust-first-steps/>

## Demo

`cargo run --manifest-path day-07-structs-methods/Cargo.toml` prints:

1. `Package: 'Mechanical Keyboard' | Weight: 1.2kg | Expedited: true | Tracking Number: 1`
   then `Shipping Cost: $18.00` (`1.2 * 2.5 + 15.0`).
2. A `-----------------------------` separator.
3. The textbook manifest (`0.8kg`, not expedited) then `Shipping Cost: $2.00` (`0.8 * 2.5`).

## Tasks

### 1. Predict the missing-field error

Steps: comment out one field (e.g. `tracking_number`) in `pkg2`, predict the error,
then compile.

Acceptance: `cargo build --manifest-path day-07-structs-methods/Cargo.toml` fails with
`E0063` (missing field); restoring the field fixes it.

### 2. Add a constructor `Package::new`

Steps: add `impl Package { fn new(name: &str, weight: f64, expedited: bool, tracking_number: u32) -> Self }`
and rebuild `pkg1`/`pkg2` through it.

Acceptance: `cargo run --manifest-path day-07-structs-methods/Cargo.toml` output is
byte-identical, with no struct literals left in `main`.

### 3. Add a third package + `is_free_upgrade` helper

Steps: add `fn is_heavy(&self) -> bool` (`weight > 5.0`), construct a 7.5kg package,
print its manifest, cost, and heavy flag.

Acceptance: `cargo run --manifest-path day-07-structs-methods/Cargo.toml` shows the third
manifest with `Shipping Cost: $18.75` (non-expedited) and `heavy=true`.

### 4. Struct update syntax

Steps: build `pkg3` from `pkg1` with `Package { name: ..., ..pkg1 }` — predict which
fields move (note: `String` moves, `f64`/`bool`/`u32` copy).

Acceptance: `cargo build --manifest-path day-07-structs-methods/Cargo.toml` succeeds only when
`name` is overridden (else `pkg1.name` is moved); explain why in a comment.

### 5. Test the pricing math

Steps: add `#[cfg(test)] mod tests` asserting `calculate_shipping` for
`(1.2, true) == 18.0` and `(0.8, false) == 2.0` (use `(a - b).abs() < 1e-9` for floats).

Acceptance: `cargo test --manifest-path day-07-structs-methods/Cargo.toml` passes both asserts.

## Stretch

- Derive `Debug` and print `{:#?}` pretty-debug for one package; compare with `print_manifest`.
- Add `fn with_expedited(self, flag: bool) -> Self` builder-style and chain two calls.

## Definition of Done checklist

- [ ] `cargo run --manifest-path day-07-structs-methods/Cargo.toml` shows both manifests + costs
- [ ] `cargo fmt --check --manifest-path day-07-structs-methods/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-07-structs-methods/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-07-structs-methods/Cargo.toml` all green (your Task 5 tests)
- [ ] Matching quiz in `quizzes.md` answered (structs, `&self` methods)

## Resources

- Rust Book Ch 5: <https://doc.rust-lang.org/book/ch05-00-using-structs-to-structure-related-data.html>
- `std::fmt` (Display vs Debug): <https://doc.rust-lang.org/std/fmt/index.html>
- Rustlings (structs): <https://github.com/rust-lang/rustlings>
- Exercism Rust track: <https://exercism.org/tracks/rust>
