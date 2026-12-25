# Day 04 — Ownership and moving (Book Ch 4)

By the end, you can understand that Rust moves values out of a function instead of copying them, and that sharing uses references (`&str`, `&T`) so the caller keeps ownership. Time: ~70 minutes. Try-it boxes run in this page — no install needed. The last section takes the same ideas to your own computer.

## Words you'll learn

| Word | What it means | Tiny example |
| --- | --- | --- |
| `fn main()` | the program's starting block | `fn main() { ... }` |
| `println!` | shows text on the console | `println!("hello");` |
| variable | a name holding a value | `let s = String::from("Rust");` |
| move | taking ownership out of a function; the original becomes invalid | `let s2 = s1;` |
| borrow | looking at a value without taking it away | `let len = s.len();` |

## Lesson

### 1. A program starts with `fn main()`

Every Rust program has one `main` function. It runs when you execute the binary. Everything else lives inside `main`.

```rust,playground
fn main() {
    let s1 = String::from("Rust");
    // s1 is moved into s2. s1 is no longer valid!
    let s2 = s1;
    println!("s2 says: {}", s2);
}
```

**Predict:** Will printing `s2` show "Rust" or an empty string?

**What happens:** It prints `s2 says: Rust`. The value was *moved* from `s1` into `s2`; `s1` is now invalid, so using it after would be a compile error.

### 2. Moving copies data out of a function

When you assign a local variable to another variable, Rust *moves* the value rather than copying it. After the move, the original name no longer points to anything useful.

```rust,playground
fn take_ownership(s: String) -> (String, usize) {
    let len = s.len();
    (s, len)
}

fn main() {
    let s = String::from("Rust");
    let (new_s, _len) = take_ownership(s);
    println!("new_s says: {}", new_s);
}
```

**Predict:** What does `new_s` say?

**What happens:** It prints `new_s says: Rust`. The original `s` still exists as a separate copy? No — because we passed `s` by value, Rust moved its contents into `new_s`. Calling `take_ownership(String::from("Rust"))` returns `(String, usize)` where the returned `String` is the moved content.

### 3. Borrowing lets you share without moving

You can look at a value through a reference (`&str`, `&T`). The reference gives read-only access; the owner stays put.

```rust,playground
fn borrowed_length(s: &str) -> usize {
    s.len()
}

fn main() {
    let s = String::from("Rust");
    let ref_len = borrowed_length(&s);
    println!("borrowed length = {}", ref_len);
    assert_eq!(s, "Rust"); // s is still usable
}
```

**Predict:** What number prints?

**What happens:** It prints `4`. Passing `&s` borrows `s` for reading only; `s` remains valid afterward.

### 4. Moves are not copies — they transfer ownership

A move transfers all fields of a struct or value into the receiver. After the call, the source is gone unless you keep a clone.

```rust,playground
fn take_ownership(s: String) -> (String, usize) {
    let len = s.len();
    (s, len)
}

fn main() {
    let s = String::from("Rust");
    let (_, new_s) = take_ownership(s);
    println!("received new_s: {}", new_s);
}
```

**Predict:** Which line should fail to compile?

**What happens:** Uncommenting the first `println!("original s...")` will cause a compile error because `s` was moved into `new_s`.

## Your turn

1. Finish `take_ownership`: return the original string unchanged and the byte length. Done when `cargo test` passes all four tests.

```rust,playground
fn take_ownership(s: String) -> (String, usize) {
    let len = s.len();
    (s, len)
}

fn main() {
    let s = String::from("Rust");
    let (new_s, len) = take_ownership(s);
    println!("new_s says: {}", new_s);
    println!("length is {}", len);
}
```

**Check:** After your fix, the output is exactly:
```
new_s says: Rust
length is 4
```

2. In `main`, add a second call to `take_ownership` on a different string and print both results.

```rust,playground
fn take_ownership(s: String) -> (String, usize) {
    let len = s.len();
    (s, len)
}

fn main() {
    let a = String::from("Rust");
    let b = String::from("Rust");
    let (a_new, len_a) = take_ownership(a);
    let (b_new, len_b) = take_ownership(b);
    println!("a_new={}, len_a={}", a_new, len_a);
    println!("b_new={}, len_b={}", b_new, len_b);
}
```

**Check:** Both lines print `"Rust"` and `4` each.

## Take it to your machine

The boxes above ran in your browser with text typed in code. On your machine, the same `println!` and variable code runs in `src/main.rs`.

```sh
cargo run --manifest-path day-04-ownership/Cargo.toml
cargo test --manifest-path day-04-ownership/Cargo.toml
cargo fmt --check --manifest-path day-04-ownership/Cargo.toml
cargo clippy --all-targets --manifest-path day-04-ownership/Cargo.toml -- -D warnings
```

Now do these steps in `src/main.rs`:

1. Keep the existing `take_ownership` working.
2. Add a second call to `take_ownership` on a different string and print both results.

## Recap

- Now you can start a program with `fn main()`.
- Now you can see what `println!` outputs.
- Now you can bind a value to a name with `let` (immutable).
- Now you can move a value out of a function with `let x = y;` and notice the original becomes invalid.

## Definition of Done

- [ ] Every Try-it box runs; the last one shows a compile error, as expected
- [ ] Both Your turn exercises print their Check outputs
- [ ] `cargo run --manifest-path day-04-ownership/Cargo.toml` prints the full demo
- [ ] `cargo fmt --check`, `cargo clippy`, and `cargo test` are green for this day
- [ ] Day 04 quiz in `quizzes.md` answered
- [ ] Day 04 checked off in your progress tracker

## Resources

- Book Ch 4: <https://doc.rust-lang.org/book/ch04-00-ownership.html> — Read this section; the lesson follows the same order.
- Explanations and examples are written for this course and follow *The Rust Programming Language* (Steve Klabnik & Carol Nichols), freely available under CC BY-SA 4.0 — see the link above.
- Book Ch 4.1 (Ownership): <https://doc.rust-lang.org/book/ch04-01-ownership.html>

## Stretch (optional)

- Move a whole struct into a function and then try to use the original.
- Print the length of every word in a sentence using a loop over characters.