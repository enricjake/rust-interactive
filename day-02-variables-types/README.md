# Day 02 — Variables and types (Book Ch 3.1)

By the end, you can name the different kinds of values Rust can hold, and change a value safely with shadowing. Time: ~70 minutes. Try-it boxes run in this page — no install needed. The last section takes the same ideas to your own computer.

## Words you'll learn

| Word | What it means | Tiny example |
| --- | --- | --- |
| variable | a name bound to a value | `let x = 5;` |
| mutability | whether a value can change | `let mut n = 1;` |
| shadowing | creating a new variable that reuses an old name | `let x = x + 1;` |
| const | a fixed value set at compile time | `const HOURS: u32 = 3;` |
| integer | whole number type | `i32`, `u8` |
| float | decimal number type | `f64` |
| bool | true or false | `true`, `false` |
| char | single character | `'a'` |
| tuple | fixed group of values in one | `(1, 2.5, 'a')` |
| array | fixed list of one type | `[1, 2, 3]` |

## Lesson

### 1. Shadowing a variable

A variable is a name bound to a value. When you write `let x = 5;` you make `x` hold the number 5. If you write `let x = x + 1;` you create a *new* variable with the same name, shadowing (covering over) the old one.

```rust,playground
fn main() {
    let x = 5;
    let x = x + 1;
    let x = x * 2;
    println!("x is {}", x);
}
```

**Predict:** What number prints?

**What happens:** It prints `x is 12`. Each `let` made a new `x`: 5, then 6, then 12. The old values are covered, not changed.

### 2. `const` for fixed values

A `const` is a value set at compile time, before the program runs. It is always immutable and must have its type written out. Convention names them in SCREAMING_SNAKE_CASE.

```rust,playground
const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;

fn main() {
    let hours = 2;
    let seconds = hours * 60 * 60;
    println!("const = {}", THREE_HOURS_IN_SECONDS);
    println!("let   = {}", seconds);
}
```

**Predict:** What two numbers print?

**What happens:** It prints `const = 10800` (3 hours in seconds, computed at compile time) and `let = 7200` (2 hours in seconds, computed while the program runs).

### 3. Tuples group different types

A tuple holds a fixed number of values of different types in one name. You can pull the values out by position with `.0`, `.1`, `.2`, or all at once with `let (a, b, c) = tup;`.

```rust,playground
fn main() {
    let tup: (i32, f64, char) = (500, 6.4, 'z');
    let (a, b, c) = tup;
    println!("a={}, b={}, c={}", a, b, c);
    println!("first={}", tup.0);
}
```

**Predict:** What two lines print?

**What happens:** It prints `a=500, b=6.4, c=z` then `first=500`. The tuple packs an integer, a float, and a character together.

### 4. Arrays hold a fixed list

An array is a list of values of one type with a fixed length. The length is part of the type. You reach values with `[index]`, counting from 0.

```rust,playground
fn main() {
    let nums = [10, 20, 30, 40];
    println!("first  = {}", nums[0]);
    println!("second = {}", nums[1]);
    println!("length = {}", nums.len());
}
```

**Predict:** What three lines print?

**What happens:** It prints `first = 10`, `second = 20`, `length = 4`. `nums[0]` is the first value because counting starts at zero.

## Your turn

1. Finish the shadowing chain so the final value is `20`. Keep the pattern of one `let` per line, starting from `let x = 4;`.

```rust,playground
fn main() {
    let x = 4;
    // TODO: shadow x with x + 1, then shadow again with x * 4
    println!("x is {}", x);
}
```

**Check:** After your fix, the output is exactly:
```
x is 20
```

2. Pull the three values out of the tuple `point` and print them as `x=3, y=4, tag=a`.

```rust,playground
fn main() {
    let point: (i32, i32, char) = (3, 4, 'a');
    // TODO: destructure the tuple into x, y, tag
    let x = point.0;
    let y = 0;
    let tag = 'z';
    println!("x={}, y={}, tag={}", x, y, tag);
}
```

**Check:** After your fix, the output is exactly:
```
x=3, y=4, tag=a
```

## Take it to your machine

The boxes above ran in your browser with text typed in code. On your machine, the same shadowing, tuple, and array code runs in `src/main.rs`.

```sh
cargo run --manifest-path day-02-variables-types/Cargo.toml
cargo test --manifest-path day-02-variables-types/Cargo.toml
cargo fmt --check --manifest-path day-02-variables-types/Cargo.toml
cargo clippy --all-targets --manifest-path day-02-variables-types/Cargo.toml -- -D warnings
```

Now do these steps in `src/main.rs`:

1. Shadowing chain: add one more `let` line to `shadowing_chain` so the result becomes 24 (double 12). Done when `cargo test` says the shadowing test passes.
2. `const` vs `let`: change `THREE_HOURS_IN_SECONDS` to use `4` hours instead of `3`, keeping the name. Done when the `const_vs_let` test still passes with the new value.
3. Tuple destructure: in `describe_tuple`, use a single `let (x, y, z) = tup;` line instead of `.0`/`.1`/`.2` accesses. Done when the tuple test still prints the same summary.
4. Array bounds: in the array helper, return `None` for an out-of-range index instead of panicking. Done when `cargo test` passes the bounds tests.
5. Parse a number: write a helper that turns the text `"42"` into the number 42 using `.parse()`. Done when the parse test passes.

## Recap

- Now you can create a variable with `let` and reuse its name with shadowing.
- Now you can set a fixed value with `const`.
- Now you can group mixed values in a tuple and same-type values in an array.
- Now you can read single values back out by position.

## Definition of Done

- [ ] Every Try-it box runs; the last one shows a compile error, as expected
- [ ] Both Your turn exercises print their Check outputs
- [ ] `cargo run --manifest-path day-02-variables-types/Cargo.toml` prints the full demo
- [ ] `cargo fmt --check`, `cargo clippy`, and `cargo test` are green for this day
- [ ] Day 02 quiz in `quizzes.md` answered
- [ ] Day 02 checked off in your progress tracker

## Resources

- Book Ch 3.1 (Variables and Mutability): <https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html> — Read this section; the lesson follows the same order.
- Explanations and examples are written for this course and follow *The Rust Programming Language* (Steve Klabnik & Carol Nichols), freely available under CC BY-SA 4.0 — see the link above.
- Book Ch 3.2 (Data Types): <https://doc.rust-lang.org/book/ch03-02-data-types.html>

## Stretch (optional)

- Shadow a variable into a different type, like `let x = 5;` then `let x = "five";`, and print both kinds.
- Build a tuple holding a tuple, and print the inner value with `tup.0.1`.
