# Day 14 — Generics, Traits & Lifetimes

Phase: Abstract Rust · Book: Ch 10 · Time: ~90 min

## Objectives

- Write generic fns/structs (`largest<T: PartialOrd>`, `Point<T, U>::mixup`, `Shipment<T>`).
- Define the `Summary` trait (required `summarize` + default `preview`) and impl it for
  `NewsArticle` and `Tweet` (override in `Tweet`).
- Bound generics with `impl Summary` and `where T: Summary + Display` (`notify`, `notify_verbose`).
- Annotate lifetimes (`longest<'a>`, `Excerpt<'a>`, `&'static str`) and apply elision (`first_word`).
- Explain monomorphization (zero-cost generics) from the demo's closing section.

## Pre-read

- Book Ch 10 (Generics, Traits, Lifetimes): <https://doc.rust-lang.org/book/ch10-00-generics.html>
- Book Ch 10.2 (Traits): <https://doc.rust-lang.org/book/ch10-02-traits.html>
- Book Ch 10.3 (Lifetimes): <https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html>
- Course: Microsoft Learn Rust path (generics module): <https://learn.microsoft.com/en-us/training/paths/rust-first-steps/>

## Demo

`cargo run --manifest-path day-14-generics-traits-lifetimes/Cargo.toml` prints:

1. `--- Generics ---`: `largest` over `[34, 50, 25, 100, 65]` → `100` and over
   `['y','m','a','q']` → `'y'`; `Point` mixup `(5, 'c')`; `Shipment::Pending/Delivered`.
2. `--- Traits ---`: article + tweet summaries, default vs overridden `preview`,
   `notify` for both, `notify_verbose` for the article, `Pair::cmp_display`.
3. `--- Lifetimes ---`: `longest("long string is long", "xyz")`, inner-scope borrow,
   `Excerpt` announce, `&'static str` demo, `first_word("hello world")`.
4. `--- Monomorphization ---`: why `largest::<i32>` / `largest::<char>` are zero-cost.

## Tasks

### 1. `largest` on new types

Steps: call `largest` on `vec![1.5, 0.5, 2.5]` and `vec!["pear", "apple"]`; predict
which trait bound makes both work before compiling.

Acceptance: `cargo run --manifest-path day-14-generics-traits-lifetimes/Cargo.toml`
prints `2.5` and `"pear"` (both `PartialOrd`); an empty-vec call is predicted to panic.

### 2. New `Summary` implementor

Steps: add `struct Alert { msg: String }`, impl `Summary` (keep default `preview`),
and pass it to `notify`.

Acceptance: `cargo run --manifest-path day-14-generics-traits-lifetimes/Cargo.toml`
prints `🔔 Breaking news!` with your alert text plus the default `(preview)` line.

### 3. `where`-clause bound

Steps: write `fn announce_twice<T: Summary + Display>(item: &T)` and call it with the
article; then try the `Tweet` (no `Display`) and predict the error.

Acceptance: article compiles and prints twice; `Tweet` fails with `E0277`
(`Display` not satisfied) — record the exact bound the compiler asks for.

### 4. Lifetime scope prediction

Steps: move the `println!("longest inside inner scope")` line *after* the inner block
(so `r` outlives `s4`), predict the error, compile, then revert.

Acceptance: `cargo build --manifest-path day-14-generics-traits-lifetimes/Cargo.toml`
fails with `E0597` (borrowed value does not live long enough); reverted code builds.

### 5. Test `longest` + `first_word`

Steps: add `#[cfg(test)] mod tests` asserting `longest("abcd", "xyz") == "abcd"`,
`longest("a", "bb") == "bb"`, `first_word("hello world") == "hello"`,
`first_word("") == ""`.

Acceptance: `cargo test --manifest-path day-14-generics-traits-lifetimes/Cargo.toml`
passes all four asserts.

## Stretch

- Add `fn longest_with<'a>(x: &'a str, y: &'a str, ann: &str) -> &'a str` (announcement pattern from `Excerpt`) and test it.
- Implement `Summary for Pair<T> where T: Display` and `notify` a pair.

## Definition of Done checklist

- [ ] `cargo run --manifest-path day-14-generics-traits-lifetimes/Cargo.toml` shows generics + traits + lifetimes + monomorphization
- [ ] `cargo fmt --check --manifest-path day-14-generics-traits-lifetimes/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-14-generics-traits-lifetimes/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-14-generics-traits-lifetimes/Cargo.toml` all green (your Task 5 tests)
- [ ] Matching quiz in `quizzes.md` answered (generics, traits, lifetimes/elision)

## Resources

- Rust Book Ch 10: <https://doc.rust-lang.org/book/ch10-00-generics.html>
- `std::fmt::Display`: <https://doc.rust-lang.org/std/fmt/trait.Display.html>
- Rustlings (generics/traits): <https://github.com/rust-lang/rustlings>
- Exercism Rust track: <https://exercism.org/tracks/rust>
