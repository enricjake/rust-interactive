# Day 28 — Idiomatic Trait Implementations

Part II — Beyond the Book · Prerequisite: Day 12 (generics, traits, lifetimes) · Time: ~75 min

> **Part II — Beyond the Book.** You should already know: Day 12 (generics, traits, lifetimes). New words are defined as they appear.
> Try-it boxes run in this page; the full project runs on your machine (commands below).

### Warm-up (runs in this page)
```rust,playground
use std::fmt;
struct Celsius(f64);
impl fmt::Display for Celsius {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "{:.1}C", self.0) }
}
fn main() { println!("{}", Celsius(21.5)); }
```
**Predict:** What prints? **What happens:** `21.5C` — Display decides how a value looks when printed with `{}`.

## Objectives

- Convert between types with `From` / `Into` / `TryFrom` / `FromStr` instead of ad-hoc methods.
- Accept borrowed views with `impl AsRef<str>` and explain why `&String` parameters are a smell.
- Give a type a meaningful zero value with a hand-written `Default`.
- Overload operators with `Add` / `AddAssign` / `Sum` and keep money in integer cents.
- Separate `Display` (users) from `Debug` (developers), and know when *not* to use `Deref`.

## Pre-read

- Rust API Guidelines — type safety and conversions: <https://rust-lang.github.io/api-guidelines/type-safety.html>
- `std::convert` (`From`, `Into`, `TryFrom`, `AsRef`): <https://doc.rust-lang.org/std/convert/index.html>
- Book Ch 10.2 (traits) — re-read the `Summary` example with conversions in mind.
- Book Ch 19.2 (advanced traits) — operator overloading section.

## Demo

`cargo run --manifest-path day-28-idiomatic-traits/Cargo.toml` prints:

1. `--- From / Into ---`: a `Name` built from `&str` (trimmed) and from `String`,
   then `greet(&name)` and `greet("borrowed &str")` through `impl AsRef<str>`.
2. `--- TryFrom / FromStr ---`: five inputs through `Celsius::try_from`, including
   the three error variants, then `"-12.5".parse::<Celsius>()`.
3. `--- Operators ---`: `.sum()` over `Cents`, `+=`, and `a + b` printing `$18.48`.
4. `--- Default ---`: `Config::default()` is `localhost:8080` with 3 retries — not
   `String::new()` / `0` / `0`.
5. `--- Display vs Debug ---`: `Ada Lovelace` vs `Name("Ada Lovelace")`.

## Tasks

### 1. Add `From<u16>` for `Cents`

Steps: implement `From<u16>` so `Cents::from(25_u16)` is `$0.25`; use it in `main`.

Acceptance: `cargo test` passes a new test asserting `Cents::from(25_u16).to_string() == "$0.25"`;
the demo prints the value.

### 2. Implement `TryFrom<&str>` for `Name`

Steps: reject empty/whitespace-only names with a `NameError::Empty` variant;
keep `From<&str>` working for the happy path by delegating to the new check
(hint: `From` cannot fail, so `From<&str>` may keep the old behaviour and
`TryFrom` adds validation — explain the trade-off in a comment).

Acceptance: `Name::try_from("   ")` returns `Err(NameError::Empty)`;
`cargo test` covers both the error and the happy path.

### 3. `Borrow<str>` vs `AsRef<str>`

Steps: implement `std::borrow::Borrow<str>` for `Name`; write
`fn lookup<'a, Q>(map: &'a HashMap<String, u32>, key: &Q) -> Option<u32> where String: Borrow<Q>, Q: Hash + Eq + ?Sized`.

Acceptance: `lookup(&map, "ada")` finds the entry inserted under `String::from("ada")`;
a test proves `&str` lookup works without allocating.

### 4. Operator round-trip

Steps: implement `Sub` for `Cents` and a `checked_sub` returning `Option<Cents>`;
decide which one should panic and which should not, and write the reasoning in a comment.

Acceptance: `Cents::from(500) - Cents::from(200) == Cents::from(300)`;
`Cents::from(1).checked_sub(Cents::from(2)) == None`; both tested.

### 5. `Display` for `Config`

Steps: implement `Display` as `host:port (retries: N)` and use `{config}` in `main`
instead of the three-field `println!`.

Acceptance: `Config::default().to_string() == "localhost:8080 (retries: 3)"`;
`cargo test` asserts it.

## Stretch

- Implement `FromIterator<Cents> for Cents` and compare it with `Sum`.
- Add `impl fmt::Display for TempError` tests for all three messages.
- Read the `Deref` section of the API guidelines and write three sentences on why
  `impl Deref<Target = str> for Name` would be a mistake here.
- Replace `greet(impl AsRef<str>)` with `greet(&str)` and count how many call
  sites now need `.as_ref()`.

## Definition of Done checklist

- [ ] `cargo run --manifest-path day-28-idiomatic-traits/Cargo.toml` shows all five sections
- [ ] `cargo fmt --check --manifest-path day-28-idiomatic-traits/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-28-idiomatic-traits/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-28-idiomatic-traits/Cargo.toml` all green (≥ 8 tests)
- [ ] Quiz 15 in `quizzes.md` answered (conversions, `AsRef`, operators)

## Resources

- Rust API Guidelines: <https://rust-lang.github.io/api-guidelines/>
- `std::convert`: <https://doc.rust-lang.org/std/convert/index.html>
- `std::ops`: <https://doc.rust-lang.org/std/ops/index.html>
- Book Ch 19.2 (operator overloading): <https://doc.rust-lang.org/book/ch19-03-advanced-traits.html>
- Clippy lint list (search for `should_implement_trait`): <https://rust-lang.github.io/rust-clippy/master/>
