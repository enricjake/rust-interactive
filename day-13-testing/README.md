# Day 13 — Writing tests (Book Ch 11)

By the end, you can write automated tests with `#[test]` and `assert_eq!`, run them all with one command, and read a failing test's message. Time: ~70 minutes. Try-it boxes run in this page — no install needed. The last section takes the same ideas to your own computer.

## Words you'll learn

| Word | What it means | Tiny example |
| --- | --- | --- |
| test | code that checks other code automatically | `#[test] fn t() { ... }` |
| assertion | a check that stops the test with a message if false | `assert_eq!(2 + 2, 4);` |
| attribute | an instruction for the compiler written `#[...]` | `#[test]`, `#[cfg(test)]` |
| panic | stop the program with an error message | `assert!` fails |
| unit test | a small test of one function | `mod tests` |
| coverage | how much of your code the tests exercise | one test per function at least |

## Lesson

### 1. Your first test

A test is a normal function marked with `#[test]`. Inside, `assert_eq!` checks that two values are equal; if not, the test fails with both values printed.

```rust,playground,tests
fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_two_numbers() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn adds_zero() {
        assert_eq!(add(7, 0), 7);
    }
}

fn main() {
    println!("{}", add(1, 1));
}
```

**Predict:** Will both tests pass?

**What happens:** The run prints `test result: ok` with 2 tests passed. `add(2, 3)` really is `5`, and `add(7, 0)` is `7`.

### 2. A failing test tells you what went wrong

Tests are most useful when they fail. `assert_eq!` prints both sides of a mismatch, so you see the expected and actual values.

```rust,playground,tests
fn greeting(name: &str) -> String {
    format!("Hello, {}!", name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greets_by_name() {
        assert_eq!(greeting("Carol"), "Hello, Carol!");
    }
}

fn main() {
    println!("{}", greeting("Carol"));
}
```

**Predict:** What does the test check?

**What happens:** The run prints `test result: ok`. If you changed the greeting to `"Hi, Carol!"`, the failure message would show both strings side by side.

### 3. Testing a Result-returning function

Functions that return `Option` or `Result` are easy to test: `assert_eq!` compares the whole value, including the `Some` or `None` wrapper.

```rust,playground,tests
fn stock_lookup(item: &str) -> Option<u32> {
    match item {
        "bolt" => Some(10),
        "nut" => Some(25),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_bolts() {
        assert_eq!(stock_lookup("bolt"), Some(10));
    }

    #[test]
    fn unknown_item_is_none() {
        assert_eq!(stock_lookup("washer"), None);
    }
}

fn main() {
    println!("{:?}", stock_lookup("bolt"));
}
```

**Predict:** What do the two tests check?

**What happens:** The run prints `test result: ok` with 2 passed. `Some(10)` equals `Some(10)`, and an unknown item is exactly `None`.

### 4. `assert!` for true-or-false checks

`assert_eq!` needs two equal values. `assert!` just needs a true-or-false expression — good for checks like "the list is sorted".

```rust,playground,tests
fn is_sorted(nums: &[i32]) -> bool {
    nums.windows(2).all(|w| w[0] <= w[1])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorted_list_passes() {
        assert!(is_sorted(&[1, 2, 3]));
    }

    #[test]
    fn unsorted_list_fails_check() {
        assert!(!is_sorted(&[3, 1, 2]));
    }
}

fn main() {
    println!("{}", is_sorted(&[1, 2, 3]));
}
```

**Predict:** Why does the second test use `!`?

**What happens:** The run prints `test result: ok`. `is_sorted(&[3, 1, 2])` is false, so the test asserts it is *not* sorted.

## Your turn

1. Write a test for `shipping_cost` that checks a 2.0 kg package costs `5.0` when not expedited.

```rust,playground,tests
fn shipping_cost(weight_kg: f64, expedited: bool) -> f64 {
    let base = weight_kg * 2.5;
    if expedited { base + 15.0 } else { base }
}

#[cfg(test)]
mod tests {
    use super::*;

    // TODO: add a test named light_package_costs_5 that checks
    // shipping_cost(2.0, false) == 5.0
}

fn main() {
    println!("{}", shipping_cost(2.0, false));
}
```

**Check:** After your fix, the test run prints `test result: ok` with 1 test passed.

2. Break a test on purpose to see the message: change `4` to `5`, run it, read the mismatch output, then change it back.

```rust,playground,tests
#[cfg(test)]
mod tests {
    #[test]
    fn arithmetic() {
        // Experiment: change 4 to 5, run, read the failure, then change back.
        assert_eq!(2 + 2, 4);
    }
}

fn main() {
    println!("ready");
}
```

**Check:** The run passes as-is; with `5` it prints `left: 4`, `right: 5` and `test result: FAILED`.

## Take it to your machine

The boxes above ran in your browser. On your machine, tests live in `src/main.rs` under `#[cfg(test)]` and run with one command.

```sh
cargo test --manifest-path day-13-testing/Cargo.toml
cargo run --manifest-path day-13-testing/Cargo.toml
cargo fmt --check --manifest-path day-13-testing/Cargo.toml
cargo clippy --all-targets --manifest-path day-13-testing/Cargo.toml -- -D warnings
```

Now do these steps in `src/main.rs`:

1. Run the existing suite: `cargo test` and read the summary line. Done when you can name how many tests passed.
2. Add a failing test on purpose, read the mismatch message, then fix it. Done when you can describe what the message showed.
3. Test `search` from minigrep: `search("the", "the quick brown fox\nthe end")` should return both lines. Done when the test passes.
4. Test the `Result` path: write a test for a function that returns `Err` for bad input. Done when `cargo test` is green.

## Recap

- Now you can mark a function as a test with `#[test]`.
- Now you can check exact values with `assert_eq!` and true/false with `assert!`.
- Now you can test functions that return `Option` and `Result`.
- Now you can read a failing test's message to find the bug.

## Definition of Done

- [ ] Every Try-it test run passes; the exercise with a deliberate failure showed the message
- [ ] Both Your turn exercises end with a passing run
- [ ] `cargo test --manifest-path day-13-testing/Cargo.toml` is green
- [ ] `cargo fmt --check`, `cargo clippy`, and `cargo run` are green for this day
- [ ] Day 13 quiz in `quizzes.md` answered
- [ ] Day 13 checked off in your progress tracker

## Resources

- Book Ch 11 (Writing Automated Tests): <https://doc.rust-lang.org/book/ch11-00-testing.html> — Read this section; the lesson follows the same order.
- Explanations and examples are written for this course and follow *The Rust Programming Language* (Steve Klabnik & Carol Nichols), freely available under CC BY-SA 4.0 — see the link above.
- Book Ch 11.1 (How to Write Tests): <https://doc.rust-lang.org/book/ch11-01-writing-tests.html>

## Stretch (optional)

- Add a test that only runs with `#[ignore]`, then run it with `cargo test -- --ignored`.
- Write a test that asserts a function panics, using `#[should_panic]`.
