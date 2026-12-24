# Day 02 — Variables, Mutability & Data Types

Phase: Foundations · Book: Ch 3.1–3.2 · Time: ~45 min

## Objectives

- Distinguish `let`, `let mut`, shadowing, and `const`.
- Name and use scalar types (`int` / `float` / `bool` / `char`) with annotations.
- Use compound types (tuple / array) and destructure tuples.
- Access arrays safely via `Option` and parse strings via `Result`.

## Pre-read

- Book Ch 3.1 (Variables & Mutability): <https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html>
- Book Ch 3.2 (Data Types): <https://doc.rust-lang.org/book/ch03-02-data-types.html>

## Demo

`cargo run --manifest-path day-02-variables-types/Cargo.toml` prints:

1. Immutable vs `mut` bindings.
2. `shadowing_chain()` result (12) + a type-changing shadow (`"   "` → `3`).
3. `const THREE_HOURS_IN_SECONDS` vs runtime `let`.
4. Scalar samples, tuple destructure, array first/len.
5. Safe access `Some(30)` / `None` and parse `"42"` → `Ok` / `"forty-two"` → `Err`.

## Tasks

### 1. Shadowing chain

Steps: implement `shadowing_chain()` with three successive `let x` shadows (`5 → +1 → *2`).

Acceptance: `cargo test --manifest-path day-02-variables-types/Cargo.toml` passes `shadowing_chain_yields_twelve` (`assert_eq!(shadowing_chain(), 12)`).

### 2. `const` vs `let`

Steps: keep `const THREE_HOURS_IN_SECONDS: u32`; implement `const_vs_let(hours)` returning `(const, hours*3600)`.

Acceptance: `cargo test` passes `const_vs_let_runtime_scales` (`assert_eq!(const_vs_let(2), (10_800, 7_200))`).

### 3. Tuple destructure fn

Steps: implement `describe_tuple((i32, f64, u8)) -> String` via `let (x, y, z) = tup`.

Acceptance: `cargo test` passes `tuple_destructure_formats` (`describe_tuple((500, 6.4, 1)) == "int=500, float=6.4, byte=1"`).

### 4. Array bounds-safe access fn

Steps: implement `safe_array_access(&[i32], usize) -> Option<i32>` with `.get().copied()`.

Acceptance: `cargo test` passes `safe_access_out_of_bounds_is_none` (`safe_array_access(&[10,20,30], 3) == None`).

### 5. String → number parse fn

Steps: implement `parse_number(&str) -> Result<i32, ParseIntError>` via `s.trim().parse()`.

Acceptance: `cargo test` passes `parse_invalid_number_errs` (`parse_number("forty-two").is_err()`).

## Stretch

- Parse a float or a hex literal; return a custom error enum.
- Demonstrate integer overflow in debug (`u8` 255 + 1 panics) vs `wrapping_add`.

## Definition of Done checklist

- [ ] `cargo fmt --check --manifest-path day-02-variables-types/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-02-variables-types/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-02-variables-types/Cargo.toml` all green (8 tests)
- [ ] `cargo run --manifest-path day-02-variables-types/Cargo.toml` shows all five demos
- [ ] No `unwrap()` in non-test code

## Resources

- Rust Book Ch 3: <https://doc.rust-lang.org/book/ch03-00-common-programming-concepts.html>
- `std::primitive`: <https://doc.rust-lang.org/std/primitive/index.html>
