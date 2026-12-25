# Day 29 — Advanced Generics, Lifetimes & Type-Level Rust

Part II — Beyond the Book · Prerequisite: Day 12 (generics, traits, lifetimes) · Time: ~90 min

> **Part II — Beyond the Book.** You should already know: Day 12 (generics, traits, lifetimes). New words are defined as they appear.
> Try-it boxes run in this page; the full project runs on your machine (commands below).

### Warm-up (runs in this page)
```rust,playground
fn largest<T: PartialOrd>(items: &[T]) -> &T {
    items.iter().max_by(|a, b| a.partial_cmp(b).unwrap()).unwrap()
}
fn main() {
    println!("{}", largest(&[3, 9, 4]));
    println!("{}", largest(&['a', 'z', 'm']));
}
```
**Predict:** Which values print? **What happens:** `9` then `z` — one function, many types, thanks to the trait bound.

## Objectives

- Put array lengths in the type with **const generics** (`FixedBuffer<T, const N: usize>`).
- Write a **GAT** (`type View<'a> where Self: 'a`) so an associated type can borrow from `self`.
- Read and write **higher-ranked trait bounds** (`F: for<'a> Fn(&'a str) -> &'a str`).
- Explain **variance**: why `&'static str` coerces to `&'a str` but not the reverse.
- Choose between `impl Trait` (static) and `dyn Trait` (dynamic), and state the **object-safety** rules.
- Use `PhantomData` to make `Length<Meters>` and `Length<Feet>` different types at zero cost.

## Pre-read

- Book Ch 10.3 (lifetimes, again — this time for the *rules*, not the syntax).
- Rust Reference — variance: <https://doc.rust-lang.org/reference/subtyping.html>
- Rust Reference — GATs: <https://doc.rust-lang.org/reference/items/associated-items.html#generic-associated-types>
- `std::marker::PhantomData`: <https://doc.rust-lang.org/std/marker/struct.PhantomData.html>
- Rustonomicon — variance: <https://doc.rust-lang.org/nomicon/subtyping.html>

## Demo

`cargo run --manifest-path day-29-advanced-generics-lifetimes/Cargo.toml` prints:

1. `--- Const generics ---`: a `FixedBuffer<&str, 3>` fills, rejects a fourth item
   with `Err("delta")`, and reports `len = 3`.
2. `--- GATs ---`: `snapshot()` returns a `&[Option<T>]` tied to the buffer's lifetime.
3. `--- HRTB ---`: `pick_longer("alpha", "beta", longer)` returns `alpha`.
4. `--- Variance ---`: a `&'static str` is viewed through a shorter lifetime.
5. `--- impl Trait ---`: `evens(10)` is lazy; `describe_all` accepts any iterable of `Display`.
6. `--- Trait objects ---`: `Vec<Box<dyn Shape>>` sums areas of a circle and a rectangle.
7. `--- PhantomData ---`: `100.0 m = 328.1 ft`, with `Meters` and `Feet` as distinct types.

## Tasks

### 1. `pop()` on `FixedBuffer`

Steps: add `fn pop(&mut self) -> Option<T>` that decrements `len` and clears the
slot; keep the buffer reusable after popping.

Acceptance: push `1`, `2`; `pop()` returns `Some(2)`, then `Some(1)`, then `None`;
`len()` is `0`; a test covers the sequence.

### 2. Implement `Snapshot` for `Vec<T>`

Steps: write `impl<T> Snapshot for Vec<T>` with `type View<'a> = &'a [T] where Self: 'a`;
make `snapshot()` return `self.as_slice()`.

Acceptance: `vec![1, 2, 3].snapshot()` has length `3` and indexes to `1`; a test
compiles without cloning the vector.

### 3. HRTB with a different return type

Steps: write `fn apply_both<F>(f: F, a: &str, b: &str) -> (usize, usize) where F: for<'a> Fn(&'a str) -> usize`
and call it with `str::len`.

Acceptance: `apply_both(str::len, "abc", "de") == (3, 2)`; a test asserts it.

### 4. Break object safety, then fix it

Steps: add `fn scaled<T: Into<f64>>(&self, factor: T) -> f64` to `Shape`; run
`cargo build` and read **E0038**. Then move the method behind a `where Self: Sized`
bound (or delete it) and explain in a comment why the trait is object-safe again.

Acceptance: the first build fails with E0038 mentioning "generic method"; after the
fix, `Vec<Box<dyn Shape>>` compiles and the demo runs.

### 5. Variance prediction

Steps: write `fn only_static(value: &'static str) -> &'static str`; call it with a
`String` created in `main` (not a literal). Predict the error before compiling.

Acceptance: the compiler rejects the call with a lifetime error (`E0597` or
"does not live long enough"); revert the call and keep a comment explaining
that `&'a str` cannot be upgraded to `&'static str`.

## Stretch

- Add a `Length<Feet>::to_meters` conversion and a test that round-trips within `1e-9`.
- Implement `Display` for `Length<Unit>` and constrain `Unit` with a `UnitName` trait.
- Replace `Box<dyn Shape>` with `&dyn Shape` and measure the difference in the demo output.
- Read the `serde` `Deserializer` trait signature and identify one GAT and one HRTB in it.

## Definition of Done checklist

- [ ] `cargo run --manifest-path day-29-advanced-generics-lifetimes/Cargo.toml` shows all seven sections
- [ ] `cargo fmt --check --manifest-path day-29-advanced-generics-lifetimes/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-29-advanced-generics-lifetimes/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-29-advanced-generics-lifetimes/Cargo.toml` all green (≥ 10 tests after tasks)
- [ ] Quiz 16 in `quizzes.md` answered (GATs, HRTB, variance, object safety)

## Resources

- Rust Reference — generic parameters: <https://doc.rust-lang.org/reference/items/generics.html>
- Rust Reference — associated types: <https://doc.rust-lang.org/reference/items/associated-items.html>
- `std::marker::PhantomData`: <https://doc.rust-lang.org/std/marker/struct.PhantomData.html>
- Comprehensive Rust — generics/lifetimes: <https://google.github.io/comprehensive-rust/>
- Rustonomicon — subtyping and variance: <https://doc.rust-lang.org/nomicon/subtyping.html>
