# Day 01 — Hello, Rust! (Book Ch 1)

By the end, you can write a simple program that prints text to the screen and understand how variables work. Time: ~60 minutes. Try-it boxes run in this page — no install needed. The last section takes the same ideas to your own computer.

## Words you'll learn

| Word | What it means | Tiny example |
| --- | --- | --- |
| program | a set of instructions that the computer runs | `fn main() { ... }` |
| compiler | the program that translates Rust code into something the computer can run | `rustc` |
| println | prints text to the console | `println!("Hello");` |
| variable | a name that holds a value | `let x = 5;` |
| integer | whole numbers like 42 | `let n = 10;` |
| immutable | cannot change after being created | `let age = 25;` |

## Lesson

### 1. A Rust program starts with `fn main()`

Every Rust program has a `main` function. This is where the computer begins running your code. It looks like a block of code between curly braces, and it always has this name.

```rust,playground
fn main() {
    println!("Hello, world!");
}
```

**Predict:** What does this program print?

**What happens:** It prints `Hello, world!` to the console, then stops. The `println!` macro shows text on the screen.

### 2. `println!` prints text

The `println!` macro is how you show text on the screen. It takes a string with placeholders like `{}` and values to fill them in.

```rust,playground
fn main() {
    println!("The answer is {}", 42);
}
```

**Predict:** What prints?

**What happens:** It prints `The answer is 42` followed by a newline. The `{}` is replaced with `42`.

### 3. `let` binds an immutable variable

You can create a variable with `let`. By default it cannot change. This is called immutable because its value stays the same.

```rust,playground
fn main() {
    let age = 25;
    println!("Age is {}", age);
}
```

**Predict:** What prints?

**What happens:** It prints `Age is 25`, then stops. The value of `age` cannot change later.

### 4. `let mut` binds a mutable variable

If you need to change a variable's value, use `let mut`. This makes it mutable, so you can assign a new value later.

```rust,playground
fn main() {
    let mut temperature = 72.5;
    println!("Temp: {}", temperature);
    temperature = 75.0;
    println!("Updated temp: {}", temperature);
}
```

**Predict:** What two lines print?

**What happens:** First `Temp: 72.5`, then `Updated temp: 75` because `temperature` was changed.

## Your turn

1. Change the first `println!` to print `"Hello, Rust!"` instead of `"Hello, world!"`. Keep the rest of the code the same.

```rust,playground
fn main() {
    println!("Hello, world!");
    println!("The answer is {}", 42);
}
```

**Check:** After your fix, the output is exactly:
```
Hello, Rust!
The answer is 42
```

2. Add a new line after the first `println!` that declares `let x = 5;` and then `println!("x = {}", x);`. The code should compile and run.

```rust,playground
fn main() {
    println!("Hello, world!");
    // TODO: add let x = 5; and println!("x = {}", x);
    println!("The answer is {}", 42);
}
```

**Check:** After your fix, the output is exactly:
```
Hello, Rust!
x = 5
The answer is 42
```

## Take it to your machine

The boxes above ran in your browser with text typed in code. On your machine, the same `println!` and variable code runs in `src/main.rs`, including reading a real file there.

```sh
cargo run --manifest-path day-01-hello-world/Cargo.toml
cargo test --manifest-path day-01-hello-world/Cargo.toml
cargo fmt --check --manifest-path day-01-hello-world/Cargo.toml
cargo clippy --all-targets --manifest-path day-01-hello-world/Cargo.toml -- -D warnings
```

Now do these steps in `src/main.rs`:

1. Panics, safely: uncomment (remove the leading `//`) ONE panic line at a time in `demo_panic`, predict the message, run, then comment it again. Done when a run with `v[99]` stops with an "index out of bounds" message, and the normal run is green again.
2. Loud vs quiet: in `demo_result_basics`, replace the `unwrap_or(0)` fallback for `"not_a_number"` with `expect("quantity parse")` (`expect` is like `unwrap()` but panics with your message). Predict, run, then revert. Done when the `expect` run stops with your message, and you can say when `expect` (a loud bug) beats a backup value (a routine fallback).
3. `?` by hand: rewrite `read_username` so opening the file uses an explicit `match` that returns `Err(e)` early, instead of `?`. Done when the manual and `?` versions print identical `Ok("dork")` and Err lines for the present and missing files.
4. Test the custom errors: add tests in `src/main.rs` checking `ship("widget", 3)` gives `Ok(7)`, `ship("unknown", 1)` is Err, `ship("gadget", -2)` is Err, and ordering more than the stock is Err. Done when `cargo test` passes all four checks.
5. `main` returns a Result: change `main` to return `Result<(), Box<dyn std::error::Error>>` (a boxed error type that can hold different errors), use `?` for one demo call, and end with `Ok(())`. Done when the full demo still prints and the exit code is 0.

## Recap

- Now you can write a program that starts with `fn main()` and prints text.
- Now you can use `println!` to show text on the screen.
- Now you can bind a value to a name with `let` (immutable) or `let mut` (mutable).
- Now you can see what your program prints before running it.

## Definition of Done

- [ ] Every Try-it box runs; the last one shows a compile error, as expected
- [ ] Both Your turn exercises print their Check outputs
- [ ] `cargo run --manifest-path day-01-hello-world/Cargo.toml` prints the full demo
- [ ] `cargo fmt --check`, `cargo clippy`, and `cargo test` are green for this day
- [ ] Day 01 quiz in `quizzes.md` answered
- [ ] Day 01 checked off in your progress tracker

## Resources

- Book Ch 1: <https://doc.rust-lang.org/book/ch01-00-hello-world.html> — Read this section; the lesson follows the same order.
- Explanations and examples are written for this course and follow *The Rust Programming Language* (Steve Klabnik & Carol Nichols), freely available under CC BY-SA 4.0 — see the link above.
- Book Ch 1.1 (Hello, world!): <https://doc.rust-lang.org/book/ch01-01-introduction.html>

## Stretch (optional)

- Redo the first `println!` from memory without looking.