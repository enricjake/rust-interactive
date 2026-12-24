# Day 10 — Common Collections

Phase: Core types · Book: Ch 8 · Time: ~75 min

## Objectives

- Grow/shrink a `Vec<T>` (`push`, `pop`, index vs `.get()`, `&` vs `&mut` iteration).
- Contrast owned `String` vs borrowed `&str` (`+` moves, `format!` borrows, UTF-8 slicing rules).
- Count and look up with `HashMap<K, V>` (`insert`, `entry().or_insert()`, `get`).
- Store mixed types via an enum (`InventoryItem`) in one `Vec`.
- Follow the combined warehouse restock report (`Vec<String>` log + `HashMap` stock + `join`).

## Pre-read

- Book Ch 8 (Collections): <https://doc.rust-lang.org/book/ch08-00-common-collections.html>
- Book Ch 8.1 (Vectors): <https://doc.rust-lang.org/book/ch08-01-vectors.html>
- Book Ch 8.2–8.3 (Strings, HashMaps): <https://doc.rust-lang.org/book/ch08-02-strings.html>
- Course: Microsoft Learn Rust path (collections module): <https://learn.microsoft.com/en-us/training/paths/rust-first-steps/>

## Demo

`cargo run --manifest-path day-10-collections/Cargo.toml` prints:

1. `--- Vectors ---`: push `[5, 10, 15]`, index vs `get(10) == None`, push `desk`,
   doubling `nums` to `[10, 20, 30]` via `&mut` iteration, `pop`, mixed-enum vec.
2. `--- Strings ---`: built `"Hello Rust 🦀"` (byte vs char len), `s1 + &s2` move,
   `format!` borrow, `&hello[0..2]` slice, char/byte iteration of `"🦀 Rust"`.
3. `--- Hash Maps ---`: stock inserts, re-insert returning `Some(old)`, `entry`
   inserts, word-frequency map, `get` hit vs `None`, iteration, moved `String` key.
4. `--- Combined ---`: restock log lines, final stock map, sorted item names.

## Tasks

### 1. Index panic vs `.get()`

Steps: predict what `shipments[10]` does, add it temporarily (commented), run,
then replace with `.get(10)` handling.

Acceptance: the index version panics (`index out of bounds`), the `.get()` version
prints `None` and `cargo run --manifest-path day-10-collections/Cargo.toml` stays green.

### 2. `+` moves, `format!` borrows

Steps: uncomment the `println!("{s1}")` line after `s1 + &s2`, predict the error,
then rewrite that line with `format!` so `a` stays valid (as the demo does with `a/b/c`).

Acceptance: the `+` version fails with `E0382` (borrow of moved value); the `format!`
version compiles and prints with `a` still usable.

### 3. UTF-8 boundary

Steps: add `&emojis[0..1]` (commented in code), predict panic vs compile error,
run, then replace with a `.chars().take(2)` collection.

Acceptance: `cargo run --manifest-path day-10-collections/Cargo.toml` panics with
`byte index 1 is not a char boundary`; your chars-based version prints `🦀` + space safely.

### 4. Word-count on new text

Steps: extract the counting loop into `fn word_count(text: &str) -> HashMap<String, u32>`
and run it on `"one fish two fish red fish"`.

Acceptance: `cargo test --manifest-path day-10-collections/Cargo.toml` passes
`assert_eq!(word_count("one fish two fish red fish")["fish"], 3)` (add this `#[test]`).

### 5. Restock report as a tested function

Steps: extract `demo_combined`'s loop into `fn restock(stock: &mut HashMap<String,u32>, item: &str, qty: u32)`
and assert widget `10 + 4 == 14` plus new-key `doohickey == 7`.

Acceptance: `cargo test --manifest-path day-10-collections/Cargo.toml` passes both asserts and
`cargo run` output is unchanged.

## Stretch

- Add an `InventoryItem::Weight(f64)` variant and sum only `Count` items with `filter_map`.
- Sort word frequencies by count (collect to `Vec<(&String, &u32)>`, `sort_by`) and print top-3.

## Definition of Done checklist

- [ ] `cargo run --manifest-path day-10-collections/Cargo.toml` shows all four demo sections
- [ ] `cargo fmt --check --manifest-path day-10-collections/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-10-collections/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-10-collections/Cargo.toml` all green (your Tasks 4–5 tests)
- [ ] Matching quiz in `quizzes.md` answered (`Vec`, `String` vs `&str`, `HashMap` entry API)

## Resources

- Rust Book Ch 8: <https://doc.rust-lang.org/book/ch08-00-common-collections.html>
- `std::collections::HashMap`: <https://doc.rust-lang.org/std/collections/struct.HashMap.html>
- Rustlings (collections): <https://github.com/rust-lang/rustlings>
- Exercism Rust track: <https://exercism.org/tracks/rust>
