# Day 06 — Slices and evaluation (Book Ch 5)

By the end, you can write a loop that breaks, extract the first word from text, and evaluate simple expressions. Time: ~75 minutes. Try-it boxes run in this page — no install needed. The last section takes the same ideas to your own computer.

## Words you'll learn

| Word | What it means | Tiny example |
| --- | --- | --- |
| slice | a view into a sequence without copying | `&s[0..5]` |
| loop | repeat code until a condition stops it | `loop { break; }` |
| break | exit a loop early | `break;` |
| evaluate | compute a result from inputs | `5 + 3` |
| threshold | a boundary value for comparison | `if score > 90 { ... }` |

## Lesson

### 1. A loop stops with `break`

A `loop` repeats until you tell it to stop. `break` leaves the loop early.

```rust,playground
fn main() {
    let mut counter = 0;
    loop {
        counter += 1;
        println!("{counter}");
        if counter == 3 {
            break;
        }
    }
    println!("stopped!");
}
```

**Predict:** What three numbers print?

**What happens:** It prints `1`, `2`, `3`, then `stopped!`. The loop stops after printing `3` because `counter == 3`.

### 2. Fahrenheit to Celsius

A pure function converts Fahrenheit to Celsius using `(F − 32) × 5 / 9`. It always returns the same answer for the same input.

```rust,playground
fn fahrenheit_to_celsius(f: f64) -> f64 {
    (f - 32.0) * 5.0 / 9.0
}

fn main() {
    println!("{}", fahrenheit_to_celsius(100.0));
    println!("{}", fahrenheit_to_celsius(32.0));
}
```

**Predict:** Which familiar numbers appear?

**What happens:** It prints `37.8` (body temperature) and `0.0` (freezing point). 32°F is 0°C and 100°F is about 37.8°C.

### 3. Extract the first word from text

The helper `first_word` reads a string up to the first ASCII space, or returns the whole string if there is none.

```rust,playground
fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}

fn main() {
    println!("{}", first_word("hello world"));
    println!("{}", first_word("lonely"));
}
```

**Predict:** What two words print?

**What happens:** It prints `hello` then `lonely`. `split_whitespace()` splits at spaces, and `.next()` grabs the first piece; when there is no space, the whole string is one piece.

### 4. Loop with a break value

A `loop` can send a value back out when it stops. The caller receives it in the same place where the loop ended.

```rust,playground
fn main() {
    let mut i = 0;
    loop {
        i += 1;
        println!("{i}");
        if i == 4 {
            break;
        }
    }
    println!("done!");
}
```

**Predict:** How many lines print?

**What happens:** It prints `1`, `2`, `3`, `4`, then `done!`. The loop stops after printing `4`.

## Your turn

1. Complete the `fibonacci` function. Start with `let mut a = 0; let mut b = 1;` and loop adding them, printing each step.

```rust,playground
pub fn fibonacci(n: u32) -> u64 {
    let mut a: u64 = 0;
    let mut b: u64 = 1;
    // TODO: loop n times: (a, b) = (b, a + b)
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

2. Write tests for `fibonacci` that check `fibonacci(0)` and `fibonacci(1)`.

```rust,playground,tests
pub fn fibonacci(n: u32) -> u64 {
    let mut a: u64 = 0;
    let mut b: u64 = 1;
    for _ in 0..n {
        let next = a + b;
        a = b;
        b = next;
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fib_zero() { assert_eq!(fibonacci(0), 0); }
    #[test]
    fn fib_one() { assert_eq!(fibonacci(1), 1); }
}
```

**Check:** After your fix, `cargo test` shows both tests passing.

## Take it to your machine

Run the full project locally:

```sh
cargo run --manifest-path day-06-slices-evaluation/Cargo.toml
cargo test --manifest-path day-06-slices-evaluation/Cargo.toml
cargo fmt --check --manifest-path day-06-slices-evaluation/Cargo.toml
cargo clippy --all-targets --manifest-path day-06-slices-evaluation/Cargo.toml -- -D warnings
```

Now do these steps in `src/main.rs`:

1. Write the iterative `fibonacci` so `fibonacci(7)` gives `13`. Done when the `fibonacci` tests pass.
2. Add two `#[cfg(test)]` tests checking `fibonacci(0)`, `fibonacci(1)`, etc.
3. Run `fahrenheit_to_celsius` on a few values and compare with a known chart. Done when the conversion test passes.
4. Make `first_word` return up to the first space, or the whole string when there is none. Done when the first-word tests pass.
5. Add two tests: one for `loop_with_break_value` counting down from 3, one for `sum_for` summing 1..=10. Done when `cargo test` shows all green.

## Recap

- Now you can loop with `break` and stop early.
- Now you can convert temperatures between Fahrenheit and Celsius.
- Now you can grab the first word before the first space in a sentence.
- Now you can write tests that check exact function outputs.

## Definition of Done

- [ ] Every Try-it box runs; the last one shows a compile error, as expected
- [ ] Both Your turn exercises print their Check outputs
- [ ] `cargo run --manifest-path day-06-slices-evaluation/Cargo.toml` prints the full demo
- [ ] `cargo fmt --check`, `cargo clippy`, and `cargo test` are green for this day
- [ ] Day 06 quiz in `quizzes.md` answered
- [ ] Day 06 checked off in your progress tracker

## Resources

- Book Ch 5: <https://doc.rust-lang.org/book/ch05-00-functional-features.html> — Read this section; the lesson follows the same order.
- Explanations and examples are written for this course and follow *The Rust Programming Language* (Steve Klabnik & Carol Nichols), freely available under CC BY-SA 4.0 — see the link above.
- Book Ch 5.1 (First word): <https://doc.rust-lang.org/book/ch05-01-first-word.html>

## Stretch (optional)

- Write a recursive Fibonacci that still works, but compare its speed to the iterative version.
- Print the first word of every line in a multi-line string using a loop.