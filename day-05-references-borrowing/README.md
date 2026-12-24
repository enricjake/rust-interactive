# Day 05 — References & Borrowing

Phase: Ownership · Book: Ch 4.2 · Time: ~60 min

## Objectives

- Borrow with `&String` / `&[i32; 5]` so the caller keeps ownership.
- Explain `calculate_length(&s1) -> usize` and why `s1` is still usable after.
- Describe `divide_and_list(&numbers)` and iterating a borrowed fixed-size array.
- State the borrow rules (many `&` XOR one `&mut`, no dangling).
- Generalize a `&[i32; 5]` parameter to a slice `&[i32]`.

## Pre-read

- Book Ch 4.2 (References & Borrowing): <https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html>
- Book Ch 4 (Ownership recap): <https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html>
- Video: Let's Get Rusty (borrowing episode): <https://www.youtube.com/@letsgetrusty>

## Demo

`cargo run --manifest-path day-05-references-borrowing/Cargo.toml` prints:

1. `The length of 'hello' is 5.` — `calculate_length` borrowed `s1`, `s1` stays valid.
2. `--- Dividing array elements by 5 ---` then `Original: N / 5 = M` for
   `[5, 10, 15, 20, 25]` — `divide_and_list` borrowed the array.
3. `Original array first element is still readable: 5` — proof the borrow ended.

## Tasks

### 1. Prove the borrow: mutate `s1` after the call

Steps: push to `s1` (`s1.push_str(" world");`) after `calculate_length(&s1)` and
print again. Predict whether it compiles before running.

Acceptance: `cargo run --manifest-path day-05-references-borrowing/Cargo.toml`
prints `The length of 'hello world' is 11.` — shared borrows don't freeze the owner later.

### 2. Mutable borrow

Steps: write `fn zero_first(arr: &mut [i32; 5])` setting `arr[0] = 0`; call with
`&mut numbers` (make `numbers` `mut`) and print before/after.

Acceptance: `cargo run --manifest-path day-05-references-borrowing/Cargo.toml`
shows first element `5` then `0`, with no other output changed.

### 3. Predict the double-`&mut` error

Steps: create two `&mut numbers` alive at once, write down the expected error,
then compile.

Acceptance: `cargo build --manifest-path day-05-references-borrowing/Cargo.toml`
fails with `E0499` (cannot borrow as mutable more than once); scoping one borrow fixes it.

### 4. Generalize to a slice `&[i32]`

Steps: change `divide_and_list` to take `arr: &[i32]`, call it with `&numbers`,
`&numbers[1..4]`, and a fresh `&[100, 200]`.

Acceptance: `cargo run --manifest-path day-05-references-borrowing/Cargo.toml`
handles all three call shapes (full array, sub-slice, inline literal slice).

### 5. Add a borrowing test

Steps: add `#[cfg(test)] mod tests` asserting `calculate_length(&String::from("hello")) == 5`
and that the input is still usable afterwards.

Acceptance: `cargo test --manifest-path day-05-references-borrowing/Cargo.toml`
passes (`assert_eq!(calculate_length(&s), 5); assert_eq!(s, "hello")`).

## Stretch

- Write `fn dangle() -> &String` returning a reference to a local; read error `E0106` and fix by returning `String`.
- Change `calculate_length` to take `&str` instead of `&String` and call it with both a `String` and a literal.

## Definition of Done checklist

- [ ] `cargo run --manifest-path day-05-references-borrowing/Cargo.toml` shows length + division table
- [ ] `cargo fmt --check --manifest-path day-05-references-borrowing/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-05-references-borrowing/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-05-references-borrowing/Cargo.toml` all green (your Task 5 test)
- [ ] Matching quiz in `quizzes.md` answered (`&T` vs `&mut T`, borrow rules)

## Resources

- Rust Book Ch 4.2: <https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html>
- `std::primitive::reference`: <https://doc.rust-lang.org/std/primitive.reference.html>
- Rustlings (references): <https://github.com/rust-lang/rustlings>
- Exercism Rust track: <https://exercism.org/tracks/rust>
