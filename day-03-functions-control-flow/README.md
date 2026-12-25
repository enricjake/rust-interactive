# Day 03 — Functions and control flow (Book Ch 3.3)

By the end, you can write functions that take inputs and return values, and use `if`, `loop`, `while`, and `for` to decide what runs and how many times. Time: ~75 minutes. Try-it boxes run in this page — no install needed. The last section takes the same ideas to your own computer.

## Words you'll learn

| Word | What it means | Tiny example |
| --- | --- | --- |
| function | a named block of code you can call again and again | `fn add(a: i32, b: i32)` |
| parameter | a named input a function receives | `n` in `fn f(n: u32)` |
| return value | the value a function hands back | `-> u32` |
| call | run a function by writing its name and inputs | `fibonacci(6)` |
| condition | a true-or-false test | `n > 0` |
| branch | one path of an if/else choice | `if ... { this } else { that }` |
| loop | repeat code until told to stop | `loop { break; }` |
| while | repeat while a condition holds | `while n > 0 { ... }` |
| for | go through each value of a list or range | `for i in 0..5 { ... }` |
| break | leave a loop early | `break;` |

## Lesson

### 1. A function takes inputs and returns an output

A function is a named block of code. The inputs are called parameters, written inside `( )`. The output type is written after `->`. When the function finishes, its last expression is what the caller gets back.

```rust,playground
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    println!("{}", add(2, 3));
    println!("{}", add(10, 20));
}
```

**Predict:** What two numbers print?

**What happens:** It prints `5`, then `30`. Each call passes its own two numbers to the same function body.

### 2. Fahrenheit to Celsius

A pure function always gives the same answer for the same input. Here, the formula is (F − 32) × 5 / 9.

```rust,playground
fn fahrenheit_to_celsius(f: f64) -> f64 {
    (f - 32.0) * 5.0 / 9.0
}

fn main() {
    println!("{:.1}", fahrenheit_to_celsius(100.0));
    println!("{:.1}", fahrenheit_to_celsius(32.0));
}
```

**Predict:** Which familiar numbers appear?

**What happens:** It prints `37.8` (body temperature) and `0.0` (freezing point). 32°F is 0°C and 100°F is about 37.8°C.

### 3. Counting down with `while`

A `while` loop repeats while its condition is true. Each pass, `n` gets smaller until the condition fails and the loop stops.

```rust,playground
fn main() {
    let mut n = 3;
    while n > 0 {
        println!("{n}");
        n -= 1;
    }
    println!("liftoff!");
}
```

**Predict:** What four lines print?

**What happens:** It prints `3`, `2`, `1`, then `liftoff!`. The loop body ran three times; once `n` reached 0, `n > 0` was false.

### 4. `for` loops walk through each value

A `for` loop visits each value in a range. `1..=n` means "from 1 up to and including n".

```rust,playground
fn main() {
    let mut total = 0;
    for i in 1..=10 {
        total += i;
    }
    println!("sum 1 to 10 = {total}");
}
```

**Predict:** What number prints?

**What happens:** It prints `55`. `for` added 1 through 10 one at a time to `total`.

## Your turn

1. Complete the `fibonacci` function. Start with `a = 0, b = 1`, and for `n` steps swap them so `b` becomes the sum.

```rust,playground
fn fibonacci(n: u32) -> u64 {
    let mut a: u64 = 0;
    let mut b: u64 = 1;
    // TODO: repeat n times: (a, b) = (b, a + b)
    a
}

fn main() {
    println!("{}", fibonacci(0));
    println!("{}", fibonacci(1));
    println!("{}", fibonacci(7));
}
```

**Check:** After your fix, the output is exactly:
```
0
1
13
```

2. Count down from 5 to 1 with a `while` loop, then print `done`.

```rust,playground
fn main() {
    let mut n = 5;
    // TODO: while n > 0, print n, then subtract 1
    println!("done");
}
```

**Check:** After your fix, the output is exactly:
```
5
4
3
2
1
done
```

## Take it to your machine

The boxes above ran in your browser with text typed in code. On your machine, the same function, loop, and branch code runs in `src/main.rs`.

```sh
cargo run --manifest-path day-03-functions-control-flow/Cargo.toml
cargo test --manifest-path day-03-functions-control-flow/Cargo.toml
cargo fmt --check --manifest-path day-03-functions-control-flow/Cargo.toml
cargo clippy --all-targets --manifest-path day-03-functions-control-flow/Cargo.toml -- -D warnings
```

Now do these steps in `src/main.rs`:

1. Fibonacci: fill in the iterative body so `fibonacci(7)` gives `13`. Done when the `fibonacci` tests pass.
2. Temperature: run `fahrenheit_to_celsius` on a few values and compare with a known chart. Done when the conversion test passes.
3. First word: make `first_word` return up to the first space, or the whole string when there is no space. Done when the first-word tests pass.
4. `loop` with a value: make `loop_with_break_value` double a counter until it passes `limit`, then `break` with the value. Done when the loop tests pass.
5. Add two tests: one for `while` counting down from 3, one for `for` summing 1..=10. Done when `cargo test` shows all green.

## Recap

- Now you can write a function with parameters and a return value.
- Now you can convert temperatures with a pure function.
- Now you can repeat work with `while`, `for`, and `loop`.
- Now you can stop early with `break` and choose paths with `if/else`.

## Definition of Done

- [ ] Every Try-it box runs; the last one shows a compile error, as expected
- [ ] Both Your turn exercises print their Check outputs
- [ ] `cargo run --manifest-path day-03-functions-control-flow/Cargo.toml` prints the full demo
- [ ] `cargo fmt --check`, `cargo clippy`, and `cargo test` are green for this day
- [ ] Day 03 quiz in `quizzes.md` answered
- [ ] Day 03 checked off in your progress tracker

## Resources

- Book Ch 3.3 (Functions): <https://doc.rust-lang.org/book/ch03-03-how-functions-work.html> — Read this section; the lesson follows the same order.
- Explanations and examples are written for this course and follow *The Rust Programming Language* (Steve Klabnik & Carol Nichols), freely available under CC BY-SA 4.0 — see the link above.
- Book Ch 3.5 (Control Flow): <https://doc.rust-lang.org/book/ch03-05-control-flow.html>

## Stretch (optional)

- Write a recursive Fibonacci that still works, but compare its speed to the iterative version.
- Print the first word of every line in a multi-line string using a loop.
