# Day 32 — Macros: `macro_rules!` to Proc Macros

Part II — Beyond the Book · Prerequisite: Day 17 (Cargo) · Time: ~80 min

> **Part II — Beyond the Book.** You should already know: Day 17 (Cargo). New words are defined as they appear.
> Try-it boxes run in this page; the full project runs on your machine (commands below).

### Warm-up (runs in this page)
```rust,playground
macro_rules! twice {
    ($e:expr) => { $e + $e };
}
fn main() { println!("{}", twice!(21)); }
```
**Predict:** What prints? **What happens:** `42` — the macro pastes your expression in twice. The lesson builds macros that generate whole functions.

## Objectives

- Write declarative macros with `$x:expr`, `$name:ident`, `$ty:ty`, and repetition (`$( ... ),*`).
- Generate structs, impls, and assertions from a single macro invocation.
- Explain **hygiene** and why macro locals do not collide with caller locals.
- Use `$crate` so an exported macro resolves items in the defining crate.
- Know the three macro families and when each requires a separate `proc-macro` crate.
- Recognise the parser limitation that an `expr` fragment cannot be followed by `..=`.

## Pre-read

- Book Ch 19.5 (Macros): <https://doc.rust-lang.org/book/ch19-05-macros.html>
- Rust Reference — macros by example: <https://doc.rust-lang.org/reference/macros-by-example.html>
- Rust Reference — procedural macros: <https://doc.rust-lang.org/reference/procedural-macros.html>
- `macro_rules!` fragment specifiers: <https://doc.rust-lang.org/reference/macros-by-example.html#metavariables>

## Demo

`cargo run --manifest-path day-32-macros/Cargo.toml` prints:

1. `--- Repetition ---`: `sum_all!(1,2,3,4) = 10`, `max_of!(3,9,2,7) = 9`,
   a `map!` literal, and `assert_between!` accepting port `8080`.
2. `--- Item generation ---`: `make_record!(Server { ... })` creates a struct plus
   `host()`, `port()`, `secure()` getters; `impl_display_newtype!(Port)` prints `443`.
3. `--- Hygiene ---`: caller `answer = 7` survives while the macro's `answer = 42`.
4. `--- Compile-time built-ins ---`: `stringify!`, `concat!`, `env!`, `include_str!`,
   and `cfg!(debug_assertions)` selecting `debug` vs `release`.
5. `--- Derives ---`: `#[derive(Debug, Clone, PartialEq, Eq)]` on `Point`.

## Tasks

### 1. `unique_vec!`

Steps: write `macro_rules! unique_vec { ($($item:expr),* $(,)?) => {{ ... }} }`
that pushes each item and skips duplicates (use `Vec::contains`); use it in `main`.

Acceptance: `unique_vec![1, 2, 2, 3, 1]` has length `3`; a test asserts the contents.

### 2. Reuse `impl_display_newtype!`

Steps: define `struct Meters(f64);` and invoke the macro for it; call
`Meters(12.5).to_string()` in `main`.

Acceptance: the demo prints `12.5`; `cargo test` asserts the string.

### 3. `$crate` hygiene

Steps: add `mod util { pub fn double(n: i32) -> i32 { n * 2 } }` and a
`macro_rules! doubled!` that expands to `$crate::util::double($value)`; export it
with `pub(crate) use doubled;` and call it from `main`.

Acceptance: `doubled!(21) == 42`; the macro still resolves if you move the call
into a nested module (prove it with a test in that module).

### 4. Manual `Debug` that redacts

Steps: define `struct Secret(String);` and implement `Debug` by hand to print
`Secret(***)`; contrast it with `#[derive(Debug)]` on a second struct.

Acceptance: `format!("{:?}", Secret("hunter2".into()))` does **not** contain
`hunter2`; a test asserts the redaction.

### 5. Fix the `expr` limitation

Steps: rewrite `assert_between!` to take `$low:literal..=$high:literal` instead of
a single `$range:expr`, so the call site reads `assert_between!(x, 1..=3)` with the
range destructured inside the macro. Explain in a comment which inputs this rejects
(non-literal bounds) and why the `$range:expr` version is usually better.

Acceptance: the literal version compiles and all existing tests pass; the comment
names at least one rejected input such as `assert_between!(x, lo..=hi)`.

## Stretch

- Install `cargo-expand` (`cargo install cargo-expand`) and run `cargo expand` on
  this day to see the generated structs and impls.
- Write a `macro_rules!` that generates a `From<&str>` impl for an enum, returning
  `Err(format!("unknown variant: {s}"))` on a miss.
- Read the `serde_derive` crate's `lib.rs` and identify the `#[proc_macro_derive]`
  entry point. You do not need to build it.
- Explain why `macro_rules!` cannot inspect the *value* of an expression.

## Definition of Done checklist

- [ ] `cargo run --manifest-path day-32-macros/Cargo.toml` shows all five sections
- [ ] `cargo fmt --check --manifest-path day-32-macros/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-32-macros/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-32-macros/Cargo.toml` all green (≥ 8 tests)
- [ ] Quiz 24 in `quizzes.md` answered (fragment specifiers, hygiene, proc macros)

## Resources

- Book Ch 19.5: <https://doc.rust-lang.org/book/ch19-05-macros.html>
- `macro_rules!` reference: <https://doc.rust-lang.org/reference/macros-by-example.html>
- Proc macros reference: <https://doc.rust-lang.org/reference/procedural-macros.html>
- `cargo-expand`: <https://github.com/dtolnay/cargo-expand>
- `syn` + `quote` (proc-macro toolkit): <https://docs.rs/syn/latest/syn/>
