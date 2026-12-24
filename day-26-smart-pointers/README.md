# Day 26 — Smart Pointers

Phase: Ownership deep-dive · Book: Ch 15 · Time: ~90 min

## Objectives

- Allocate with `Box<T>` and build a recursive cons list.
- Implement `Deref` + `Drop` on a custom `MyBox<T>`.
- Share ownership with `Rc<T>` and read `strong_count`.
- Mutate through `RefCell<T>` (interior mutability) and explain runtime borrow rules.
- Combine `Rc<RefCell<T>>` in the mock messenger; break cycles with `Weak`.

## Pre-read

- Book Ch 15.1–15.4 (Box, Deref/Drop, Rc, RefCell): <https://doc.rust-lang.org/book/ch15-00-smart-pointers.html>
- Book Ch 15.5–15.6 (Messenger, cycles + Weak): <https://doc.rust-lang.org/book/ch15-05-interior-mutability.html>

## Demo

`cargo run --manifest-path day-26-smart-pointers/Cargo.toml` prints:

1. Cons list `1 → 2 → 3`, its `len`, and `size_of::<Box<List>>`.
2. `greet(&MyBox)` via deref coercion + a `Dropping MyBox` line.
3. `Rc` strong counts 1 → 2 → 3 → 2 → 1.
4. `RefCell` `5 → 15`.
5. Messenger warnings at 75/90/100%+ quota.
6. `Weak` parent upgrade + the cycle-leak warning.

## Tasks

### 1. `Box<T>` cons list

Steps: `enum List { Cons(i32, Box<List>), Nil }` + `len()` + `demo_list()`.

Acceptance: `cargo test --manifest-path day-26-smart-pointers/Cargo.toml` passes `cons_list_len` (`demo_list().len() == 3`).

### 2. `MyBox` with `Deref`/`Drop`

Steps: `struct MyBox<T>(T)`; `Deref<Target = T>`; `Drop` printing the value; `greet(&str)`.

Acceptance: `cargo test` passes `mybox_deref_coercion` (`greet(&MyBox("Rust")) == "Hello, Rust!"`).

### 3. `Rc<T>` shared ownership

Steps: `Rc::new` + `Rc::clone` in nested scopes; print `strong_count` at each level.

Acceptance: `cargo test` passes `rc_strong_count_tracks_clones` (`1 → 2 → 1`).

### 4. `RefCell<T>` interior mutability

Steps: `RefCell::new(5)`; `borrow()` to read; `borrow_mut()` to add 10.

Acceptance: `cargo test` passes `refcell_borrow_mut_updates` (`1 → 99` in the test).

### 5. `Rc<RefCell>` messenger + `Weak` cycles

Steps: `MockMessenger: Messenger` with `RefCell<Vec<String>>`; `LimitTracker::set_value` warning tiers; `Node` with `parent: RefCell<Weak<Node>>`.

Acceptance: `cargo test` passes `messenger_warns_at_75_percent`, `messenger_errors_over_quota`, and `weak_parent_does_not_leak_strong_count` (`strong == 1`, `weak == 1`, upgrade == parent value).

## Stretch

- Build an intentional `Rc` cycle (strong parent link) and observe the leak with `strong_count` never hitting zero.
- Replace `String` payloads with `RefCell<Vec<Rc<Node>>>` graphs and traverse them.

## Definition of Done checklist

- [ ] `cargo fmt --check --manifest-path day-26-smart-pointers/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-26-smart-pointers/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-26-smart-pointers/Cargo.toml` all green (8 tests)
- [ ] `cargo run --manifest-path day-26-smart-pointers/Cargo.toml` shows all six demos
- [ ] No `unwrap()` in non-test code (`expect` only inside tests)

## Resources

- Rust Book Ch 15: <https://doc.rust-lang.org/book/ch15-00-smart-pointers.html>
- `std::rc`: <https://doc.rust-lang.org/std/rc/index.html> · `std::cell`: <https://doc.rust-lang.org/std/cell/index.html>
