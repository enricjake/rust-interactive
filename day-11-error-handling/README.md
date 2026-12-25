# Day 11 — When things go wrong: panic and Result (Book Ch 9)

By the end, you can tell a crash you cannot recover from apart from a problem you can handle, and pass problems back to the caller instead of stopping. Time: ~75 minutes. Try-it boxes run in this page — no install needed. The last section takes the same ideas to your own computer.

## Words you'll learn

| Word | What it means | Tiny example |
| --- | --- | --- |
| error | something did not work as expected | `Err("bad number")` |
| panic | stop the program at once with a message | `panic!("oops")` |
| enum | a type that can be one of a few named kinds | `enum Choice { Yes, No }` |
| Result | an enum that is either Ok (worked) or Err (failed) | `Result<i32, String>` |
| Ok | the success kind of Result, holding the value | `Ok(7)` |
| Err | the failure kind of Result, holding what went wrong | `Err("nope")` |
| parse | turn text into a value, like text into a number | `"42".parse::<i32>()` |
| `?` operator | if Err, return it at once; if Ok, give the inner value | `let n = parse()?;` |
| unwrap() | take the inner Ok value, or panic if instead it is Err | `result.unwrap()` |
| unwrap_or(backup) | take the Ok value, or use the given backup value if Err | `result.unwrap_or(0)` |

## Lesson

### 1. Two kinds of failure: panic! and Result

A function is a named block of code. It can take inputs and return (hand back) a value. Sometimes an input is bad. For example, the text `"abc"` cannot become a number.

`panic!` stops the whole program at once and prints a message. That is for bugs that should never happen. A `Result` is gentler: the function returns Ok with a good value, or Err describing the problem, and the caller decides what to do next.

In the code below, `text: &str` is borrowed text passed in, so the function can read it. The helper `parse_age` turns text into a number. On success it returns `Ok(age)`. On failure it returns `Err("not a number")`. A `match` runs exactly one branch, chosen by whether the result is Ok or Err.

```rust,playground
fn parse_age(text: &str) -> Result<i32, String> {
    match text.parse::<i32>() {
        Ok(n) => Ok(n),
        Err(_) => Err(String::from("not a number")),
    }
}

fn main() {
    match parse_age("42") {
        Ok(n) => println!("age is {n}"),
        Err(msg) => println!("problem: {msg}"),
    }
    match parse_age("abc") {
        Ok(n) => println!("age is {n}"),
        Err(msg) => println!("problem: {msg}"),
    }
}
```

**Predict:** Will the program stop at `"abc"`, or will it print two lines?

**What happens:** Line 1 prints `age is 42`, because `"42"` parses fine and the Ok branch runs. Line 2 prints `problem: not a number`, because the Err branch runs instead of crashing. The program ends normally, and both outcomes were handled by the caller.

### 2. A backup value with unwrap_or

A `match` works well, but sometimes you want a shorter way. Calling `unwrap()` on an Err panics. Only use `unwrap()` when success is certain, such as in tests.

`unwrap_or(backup)` is a short way to say: use the Ok value if there is one, otherwise use this backup value. The program keeps running either way. Another name for the backup idea is a fallback value.

```rust,playground
fn main() {
    let good: Result<i32, String> = Ok(7);
    let bad: Result<i32, String> = Err(String::from("no number"));
    println!("good = {}", good.unwrap_or(0));
    println!("bad = {}", bad.unwrap_or(0));
}
```

**Predict:** What two lines print?

**What happens:** Line 1 prints `good = 7`, the real value inside Ok. Line 2 prints `bad = 0`, the backup value, because that result is Err. The error text `"no number"` is never printed here.

### 3. Pass the problem upward with ?

When one function calls another, writing a `match` at every layer gets tiring. The `?` operator is a shortcut for passing a problem upward. It only works inside a function that returns a `Result`.

If the value after `?` is Ok, `?` gives you the inner value and the function keeps going. If it is Err, the function returns that Err at once, and the rest of the function does not run. In `println!`, the `{:?}` form prints a Result in debug form, which shows the Ok or Err label.

```rust,playground
fn parse_number(text: &str) -> Result<i32, String> {
    match text.parse::<i32>() {
        Ok(n) => Ok(n),
        Err(_) => Err(String::from("not a number")),
    }
}

fn double_number(text: &str) -> Result<i32, String> {
    let n = parse_number(text)?;
    Ok(n * 2)
}

fn main() {
    println!("{:?}", double_number("21"));
    println!("{:?}", double_number("abc"));
}
```

**Predict:** What does each line print?

**What happens:** Line 1 prints `Ok(42)`: `?` unwraps Ok(21) into `n`, then the function returns Ok with `21 * 2`. Line 2 prints `Err("not a number")`: `?` sees Err and returns it at once, so `Ok(n * 2)` never runs.

### 4. A mistake the compiler catches

The compiler is the program that turns your code into a runnable program. It checks kinds of values before anything runs. Calling `parse()` gives a Result, not a bare number.

The code below stores a parse result directly in a variable declared as `i32` (a plain integer). The compiler refuses, because a Result is not a plain integer. You must first open the Result with a `match`, `unwrap()`, `unwrap_or(...)`, or `?`.

```rust,playground,compile_fail
fn main() {
    let text = "42";
    let n: i32 = text.parse();
    println!("{n}");
}
```

**Predict:** Will it print 42?

**What happens:** No output appears, because the program never runs. The compiler stops with a type mismatch error: `text.parse()` is a `Result<i32, ParseIntError>` (a Result holding either an integer or a parse error), but the variable was declared as plain `i32`.

## Your turn

Change only the TODO parts. Each starter already runs, so you can run it first and see the placeholder output.

1. Finish `double_it`: parse `text` into an integer. If parsing works, return `Ok` with the number doubled. If it fails, return `Err(String::from("not a number"))`. The `parse_number` helper in Lesson 3 shows the pattern.

```rust,playground
fn double_it(text: &str) -> Result<i32, String> {
    // TODO: parse text; on failure return Err(String::from("not a number"))
    let _ = text; // placeholder so the starter compiles — replace me
    Ok(0)
}

fn main() {
    println!("{:?}", double_it("8"));
    println!("{:?}", double_it("oops"));
}
```

**Check:** After your fix, the output is exactly:

```
Ok(16)
Err("not a number")
```

2. Print a backup value: replace the placeholder `println!` line with one that prints `maybe.unwrap_or(99)`, labelled `score = ...`.

```rust,playground
fn main() {
    let maybe: Result<i32, String> = Err(String::from("no score"));
    // TODO: println!("score = {}", maybe.unwrap_or(99));
    println!("score = {:?}", maybe);
}
```

**Check:** After your fix, the output is exactly `score = 99`.

## Take it to your machine

The boxes above ran in your browser with text typed in code. On your machine, the same `match`, `?`, and backup-value code runs in `src/main.rs`, including reading a real file there.

```sh
cargo run --manifest-path day-11-error-handling/Cargo.toml
cargo test --manifest-path day-11-error-handling/Cargo.toml
cargo fmt --check --manifest-path day-11-error-handling/Cargo.toml
cargo clippy --all-targets --manifest-path day-11-error-handling/Cargo.toml -- -D warnings
```

Now do these steps in `src/main.rs`:

1. Panics, safely: uncomment (remove the leading `//`) ONE panic line at a time in `demo_panic`, predict the message, run, then comment it again. Done when a run with `v[99]` stops with an "index out of bounds" message, and the normal run is green again.
2. Loud vs quiet: in `demo_result_basics`, replace the `unwrap_or(0)` fallback for `"not_a_number"` with `expect("quantity parse")` (`expect` is like `unwrap()` but panics with your message). Predict, run, then revert. Done when the `expect` run stops with your message, and you can say when `expect` (a loud bug) beats a backup value (a routine fallback).
3. `?` by hand: rewrite `read_username` so opening the file uses an explicit `match` that returns `Err(e)` early, instead of `?`. Done when the manual and `?` versions print identical `Ok("dork")` and Err lines for the present and missing files.
4. Test the custom errors: add tests in `src/main.rs` checking `ship("widget", 3)` gives `Ok(7)`, `ship("unknown", 1)` is Err, `ship("gadget", -2)` is Err, and ordering more than the stock is Err. Done when `cargo test` passes all four checks.
5. `main` returns a Result: change `main` to return `Result<(), Box<dyn std::error::Error>>` (a boxed error type that can hold different errors), use `?` for one demo call, and end with `Ok(())`. Done when the full demo still prints and the exit code is 0.

## Recap

- Now you can choose `panic!` only for bugs that should never happen, and `Result` for expected problems.
- Now you can read Ok and Err with `match` and give a backup value with `unwrap_or`.
- Now you can pass an error upward with `?` inside a function that returns `Result`.
- Now you can fix code that uses a `Result` as if it were a plain number.

## Definition of Done

- [ ] Every Lesson Try-it box runs; the last one shows a compile error, as expected
- [ ] Both Your turn exercises print their Check outputs
- [ ] `cargo run --manifest-path day-11-error-handling/Cargo.toml` prints the full demo
- [ ] `cargo fmt --check`, `cargo clippy`, and `cargo test` are green for this day (including your `ship` tests)
- [ ] Day 11 quiz in `quizzes.md` answered
- [ ] Day 11 checked off in your progress tracker

## Resources

- Book Ch 9: <https://doc.rust-lang.org/book/ch09-00-error-handling.html> — Read this section; the lesson follows the same order.
- Explanations and examples are written for this course and follow *The Rust Programming Language* (Steve Klabnik & Carol Nichols), freely available under CC BY-SA 4.0 — see the link above.
- Book Ch 9.2 (Result): <https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html>
- `std::result::Result`: <https://doc.rust-lang.org/std/result/enum.Result.html>

## Stretch (optional)

- Teach Rust how to turn a parse error into your custom `StockError`, then chain reading a file and parsing a number with a single `?`.
- Make `ship` stop with a clear message when the quantity is `i32::MIN` (the smallest `i32`), because flipping its sign would go past the range of `i32` values.
