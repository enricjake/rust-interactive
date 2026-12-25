# Day 05 — References and borrowing (Book Ch 4.2)

By the end, you can let a function read your data without taking it away, using `&` (shared) and `&mut` (mutable) references. Time: ~70 minutes. Try-it boxes run in this page — no install needed. The last section takes the same ideas to your own computer.

## Words you'll learn

| Word | What it means | Tiny example |
| --- | --- | --- |
| reference | a pointer to a value owned by someone else | `&s` |
| borrow | using a reference instead of taking ownership | `fn f(s: &str)` |
| shared reference | read-only access; many allowed at once | `&String` |
| mutable reference | access that may change the value; only one at a time | `&mut String` |
| dereference | follow a reference to the value itself | `*r = 5;` |

## Lesson

### 1. Lend a value with `&`

A function can *borrow* a value by taking a reference. Write `&` before the argument, and the function reads the value but does not own it. When the function ends, the value is still yours.

```rust,playground
fn calculate_length(s: &str) -> usize {
    s.len()
}

fn main() {
    let s1 = String::from("hello");
    let len = calculate_length(&s1);
    println!("The length of '{}' is {}.", s1, len);
}
```

**Predict:** Does `s1` still work after the call?

**What happens:** It prints `The length of 'hello' is 5.` — `s1` was only borrowed, so it stays valid and we can print it again after the function returned.

### 2. Borrow a whole list

References work for arrays too. The function below reads every element and prints each one divided by 5. After the call, the array is still usable because we only lent it.

```rust,playground
fn divide_and_list(arr: &[i32; 5]) {
    for element in arr {
        let result = element / 5;
        println!("{} / 5 = {}", element, result);
    }
}

fn main() {
    let numbers: [i32; 5] = [5, 10, 15, 20, 25];
    divide_and_list(&numbers);
    println!("first element still readable: {}", numbers[0]);
}
```

**Predict:** How many `... / 5 = ...` lines print?

**What happens:** Five lines print (`1` through `5` as the results), then `first element still readable: 5` — proof the array survived the borrow.

### 3. Change a value you borrowed with `&mut`

A shared reference only reads. If a function should change your value, lend it a *mutable reference*: `&mut`. The owner must mark the value `mut` too.

```rust,playground
fn add_excitement(s: &mut String) {
    s.push_str("!");
}

fn main() {
    let mut message = String::from("Rust");
    add_excitement(&mut message);
    println!("{}", message);
}
```

**Predict:** What prints?

**What happens:** It prints `Rust!` — the function changed the string *through* the reference, without ever owning it.

### 4. One writer OR many readers, never both

While a mutable reference exists, no other reference may exist. This prevents two writers stepping on each other. The code below tries to have two `&mut` borrows alive at once — the compiler refuses.

```rust,playground,compile_fail
fn main() {
    let mut s = String::from("data");
    let r1 = &mut s;
    let r2 = &mut s;
    println!("{r1} {r2}");
}
```

**Predict:** Will this compile?

**What happens:** No output — the compiler stops with error E0499: cannot borrow `s` as mutable more than once at a time. The fix is to let the first borrow finish before starting the second one.

## Your turn

1. Finish the word-counting borrow: count spaces in a borrowed string so `count_spaces("a b c")` gives `2`.

```rust,playground
fn count_spaces(s: &str) -> usize {
    // TODO: count how many ' ' characters are in s
    0
}

fn main() {
    println!("{}", count_spaces("a b c"));
}
```

**Check:** After your fix, the output is exactly:
```
2
```

2. Grow a borrowed string: make `shout` turn `"hey"` into `"HEY!!"` using `&mut`.

```rust,playground
fn shout(s: &mut String) {
    // TODO: uppercase s, then push '!'
}

fn main() {
    let mut word = String::from("hey");
    shout(&mut word);
    println!("{}", word);
}
```

**Check:** After your fix, the output is exactly:
```
HEY!
```

## Take it to your machine

The boxes above ran in your browser with text typed in code. On your machine, the same borrowing code runs in `src/main.rs`.

```sh
cargo run --manifest-path day-05-references-borrowing/Cargo.toml
cargo test --manifest-path day-05-references-borrowing/Cargo.toml
cargo fmt --check --manifest-path day-05-references-borrowing/Cargo.toml
cargo clippy --all-targets --manifest-path day-05-references-borrowing/Cargo.toml -- -D warnings
```

Now do these steps in `src/main.rs`:

1. Read the demo: `calculate_length(&s1)` and `divide_and_list(&numbers)` borrow without taking. Done when you can point at each `&` and say who owns what.
2. Add a `&mut` demo: write `add_excitement(&mut s)` that appends `"!"` and print the result. Done when the run shows `Rust!`.
3. Break it on purpose: in a scratch copy, make two live `&mut` borrows and read the E0499 error text. Done when you can explain the rule in one sentence.
4. Convert `divide_all` to take `&[i32]` (a slice of any length) instead of `&[i32; 5]`. Done when the tests still pass with the same outputs.

## Recap

- Now you can lend a value to a function with `&` and still use it afterward.
- Now you can borrow a whole list and read every element.
- Now you can let a function change your value through `&mut`.
- Now you can explain why only one mutable borrow may exist at a time.

## Definition of Done

- [ ] Every Try-it box runs; the compile-fail box shows E0499 as expected
- [ ] Both Your turn exercises print their Check outputs
- [ ] `cargo run --manifest-path day-05-references-borrowing/Cargo.toml` prints the full demo
- [ ] `cargo fmt --check`, `cargo clippy`, and `cargo test` are green for this day
- [ ] Day 05 quiz in `quizzes.md` answered
- [ ] Day 05 checked off in your progress tracker

## Resources

- Book Ch 4.2 (References and Borrowing): <https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html> — Read this section; the lesson follows the same order.
- Explanations and examples are written for this course and follow *The Rust Programming Language* (Steve Klabnik & Carol Nichols), freely available under CC BY-SA 4.0 — see the link above.
- Book Ch 4.3 (Slice Type): <https://doc.rust-lang.org/book/ch04-03-slices.html>

## Stretch (optional)

- Write `swap_words(s: &mut String)` that turns `"hello world"` into `"world hello"`.
- Borrow one element of an array mutably with `&mut numbers[0]` and change it, then print the array.
