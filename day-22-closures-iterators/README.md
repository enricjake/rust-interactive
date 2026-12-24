# Day 22 — Closures & Iterators

Phase: Idiomatic Rust · Book: Ch 13 · Time: ~75 min

## Objectives

- Write closures (`|args| expr`) and explain capture by borrow / borrow-mut / move.
- Distinguish `Fn` vs `FnMut` vs `FnOnce` and pick the right bound.
- Use `move` closures (incl. `thread::spawn`).
- Chain lazy iterator adaptors (`map` / `filter` / `collect` / `sum`).
- Implement a custom `Iterator` (`Counter`) and the Book's shirt-store example.

## Pre-read

- Book Ch 13.1 (Closures): <https://doc.rust-lang.org/book/ch13-01-closures.html>
- Book Ch 13.2–13.4 (Iterators, `Counter`, performance): <https://doc.rust-lang.org/book/ch13-02-iterators.html>

## Demo

`cargo run --manifest-path day-22-closures-iterators/Cargo.toml` prints:

1. Shirt store: `Some(Red) → Red`, `None → Blue` (most stocked).
2. `Fn` borrow, `FnMut` counter, `FnOnce` consume, `move` thread echo.
3. Even-squares sum of `[1..6]` and uppercased a-names.
4. `Counter` collect `[1..5]`, zip-with-skip, and sum.

## Tasks

### 1. Shirt-store closure example

Steps: `Inventory::giveaway(Option<ShirtColor>)` via `unwrap_or_else(|| self.most_stocked())`; `most_stocked` counts Red vs Blue.

Acceptance: `cargo test --manifest-path day-22-closures-iterators/Cargo.toml` passes `giveaway_falls_back_to_most_stocked` (`giveaway(None) == Blue` for `[Blue, Red, Blue]`).

### 2. Fn / FnMut / FnOnce

Steps: helpers `call_twice_f(impl Fn)`, `call_twice_f_mut(impl FnMut)`, `call_once_f_once(impl FnOnce)`.

Acceptance: `cargo test` passes `fn_mut_closure_accumulates` (`(5, 10)`) and `fn_once_consumes_capture`.

### 3. `move` closure

Steps: `thread::spawn(move || ...)` taking ownership of a `String`; `join` and print.

Acceptance: `cargo run` prints `thread says: hello from main`; `cargo test` green.

### 4. Iterator pipeline

Steps: `sum_even_squares(&[i32])` (`filter` + `map` + `sum`) and `filter_map_collect(&[&str])`.

Acceptance: `cargo test` passes `sum_even_squares_pipeline` (`[1,2,3,4] → 20`) and `filter_map_collect_names`.

### 5. Custom `Counter` iterator

Steps: `struct Counter { count: u32 }`, `impl Iterator<Item = u32>` yielding `1..=5`.

Acceptance: `cargo test` passes `counter_yields_one_through_five` and `counter_composes_with_adaptors` (zip/skip/map/filter/sum == 18).

## Stretch

- Implement `DoubleEndedIterator` for `Counter`.
- Rewrite `most_stocked` with `Iterator::fold` instead of a `for` loop.

## Definition of Done checklist

- [ ] `cargo fmt --check --manifest-path day-22-closures-iterators/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-22-closures-iterators/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-22-closures-iterators/Cargo.toml` all green (9 tests)
- [ ] `cargo run --manifest-path day-22-closures-iterators/Cargo.toml` shows all five demos
- [ ] No `unwrap()` in non-test code

## Resources

- Rust Book Ch 13: <https://doc.rust-lang.org/book/ch13-00-functional-features.html>
- `std::iter::Iterator`: <https://doc.rust-lang.org/std/iter/trait.Iterator.html>
