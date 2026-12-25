# Day 22 — Matching Shapes of Data (Book Ch 18)

This lesson shows how to sort values by shape: exact values, ranges, extra checks, and pieces of a larger value. It takes about 60 minutes. Try-it boxes run in this page — no install needed. The last section takes the same ideas to your own computer.

## Words you'll learn

| Word | What it means | Tiny example |
|---|---|---|
| pattern | A shape a value can be tested against, such as a number or a named part | `3..=9` |
| match arm | One pattern plus the code that runs when the pattern fits | `0 => "zero"` |
| literal pattern | A pattern that fits one exact value | `0` fits only zero |
| range pattern | A pattern that fits every value between two ends | `3..=9` fits 3 up to 9 |
| guard | An extra true-or-false check that must also pass | `n if n % 2 == 0` |
| binding | A name given to a matched value so later code can use it | `n` in `n if n % 2 == 0` |
| destructuring | Taking a value apart into named pieces in one step | `Point { x, y }` |
| refutable pattern | A pattern that can fail to fit, so it needs a safe fallback | `Some(value)` on an `Option` |
| irrefutable pattern | A pattern that always fits, so no fallback is needed | `let (a, b) = pair;` |
| `@` binding | A name that keeps the whole value while also testing its shape | `price @ 100..=500` |
| rest pattern | `..` or `_`, which skips pieces you do not need | `Point { y, .. }` keeps only `y` |

## Lesson

### 1. Match exact values, ranges, and guards

A pattern is a shape a value can be tested against. A `match` tries its arms from top to bottom and runs the first arm whose pattern fits. A literal pattern fits one exact value. A range pattern fits every value between its ends.

A guard adds an extra check. The arm fits only when the pattern fits and the guard is also true. In `n if n % 2 == 0`, the name `n` is a binding: it stores the matched value so the guard can look at it. Arm order matters, so exact values come first and the catch-all `_` comes last. `_` is a pattern that fits anything and binds nothing.

```rust,playground
fn classify(n: i32) -> &'static str {
    match n {
        0 => "zero",
        1 | 2 => "very small",
        3..=9 => "small",
        n if n < 0 && n % 2 == 0 => "negative even",
        n if n < 0 => "negative odd",
        n if n % 2 == 0 => "positive even",
        _ => "positive odd",
    }
}

fn main() {
    for n in [0, 2, 5, -4, -3, 12, 13] {
        println!("{n} -> {}", classify(n));
    }
}
```

**Predict:** Which single arm fits `-4`? Which arm fits `5`?
**What happens:** `-4` fits the guarded arm "negative even", because it is below zero and even. `5` fits the range arm and prints `5 -> small`.

### 2. Take values apart: destructuring

Destructuring takes a value apart into named pieces in one step. A struct pattern names the fields you want. A tuple pattern lists pieces in order. An enum pattern names the variant and any values stored inside it.

A variant is one named shape of an enum. `Message::Move` is a variant that carries an `x` and a `y`. When a pattern looks at a struct, the `..` rest pattern means "and ignore the rest of the fields".

```rust,playground
struct Point {
    x: i32,
    y: i32,
}

enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
}

fn describe(msg: &Message) -> String {
    match msg {
        Message::Quit => "quit".to_string(),
        Message::Move { x, y } => format!("move to ({x}, {y})"),
        Message::Write(text) => format!("write: {text}"),
    }
}

fn main() {
    let p = Point { x: 3, y: 4 };
    let Point { x, y } = p;
    println!("point parts: x={x}, y={y}");
    let (first, .., last) = (1, 2, 3);
    println!("first={first}, last={last}");
    println!("{}", describe(&Message::Move { x: 5, y: 6 }));
    println!("{}", describe(&Message::Write("hi".to_string())));
}
```

**Predict:** What does the `first` and `last` line print?
**What happens:** It prints `first=1, last=3`. The `..` in the middle skips the middle value, so only the first and last pieces get names.

### 3. Keep the whole value and skip pieces: `@`, `_`, and `..`

Sometimes you need both things at once: test a value's shape and keep the whole value. That is the `@` binding. In `price @ 100..=500`, the name `price` keeps the whole number, but the arm fits only when the number is between 100 and 500.

`_` fits anything and binds nothing, which is handy when a piece must be present but you do not need its name. `..` does the same skipping job inside structs and tuples. Both are called rest patterns because they say "the rest does not matter here".

```rust,playground
enum Ticket {
    Backstage(u32),
    Standard(u32),
    Free,
}

fn price(ticket: &Ticket) -> u32 {
    match ticket {
        Ticket::Backstage(price @ 100..=500) => price + 50,
        Ticket::Backstage(price) => *price,
        Ticket::Standard(price) => *price,
        Ticket::Free => 0,
    }
}

fn main() {
    println!("backstage 200 -> {}", price(&Ticket::Backstage(200)));
    println!("backstage 5 -> {}", price(&Ticket::Backstage(5)));
    println!("standard 30 -> {}", price(&Ticket::Standard(30)));
    println!("free -> {}", price(&Ticket::Free));
}
```

**Predict:** Why does a backstage ticket costing 200 pay 250, but one costing 5 pays 5?
**What happens:** The first arm fits only prices from 100 to 500, so 200 matches it and adds a 50 fee. The price 5 does not fit that range, so it falls to the next arm and stays 5.

### 4. Handle one case, or loop while a case fits

A refutable pattern can fail to fit, so the code needs a fallback for when it does not. `if let` runs its block only when the pattern fits and quietly does something else when it does not. `while let` keeps looping while the pattern fits, and stops the first time it does not.

`Option` is Rust's "maybe a value" type. `Some(value)` means a value is there; `None` means it is not. Popping the last value from a list gives `None`, which is what stops the `while let` loop below.

```rust,playground
enum Message {
    Quit,
    Write(String),
}

fn shout(msg: &Message) -> Option<String> {
    if let Message::Write(text) = msg {
        Some(text.to_uppercase())
    } else {
        None
    }
}

fn main() {
    match shout(&Message::Write("hey".to_string())) {
        Some(text) => println!("shout: {text}"),
        None => println!("nothing to shout"),
    }

    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        println!("popped {top}");
    }
    println!("stack empty: {}", stack.is_empty());
}
```

**Predict:** In what order do the popped numbers print?
**What happens:** They print 3, then 2, then 1, because `pop` takes from the end of the list. When the list is empty, `pop` gives `None`, the pattern no longer fits, and the loop stops.

### 5. Return early and ask yes-or-no questions

`let-else` pairs an always-fitting or sometimes-fitting pattern with a fallback that must leave the function, such as `return`. If the pattern does not fit, the `else` block runs and must return, break, or panic. If it fits, the names are ready on the next lines with no deep nesting.

`matches!` is a shortcut that answers a yes-or-no question: does this value fit this pattern, guard included? It returns `true` or `false`, which is perfect for a quick check inside other code.

```rust,playground
fn value_len(header: &str) -> usize {
    let Some((_, value)) = header.split_once(':') else {
        return 0;
    };
    let value = value.trim();
    if value.is_empty() {
        0
    } else {
        value.len()
    }
}

fn main() {
    println!("len of 'A: 1234' = {}", value_len("A: 1234"));
    println!("len of 'broken' = {}", value_len("broken"));
    println!("5 is small: {}", matches!(5, 3..=9));
    println!("20 is small: {}", matches!(20, 3..=9));
}
```

**Predict:** What number prints for the broken header?
**What happens:** It prints 0. `"broken"` has no colon, so the `let-else` pattern does not fit, and the function returns 0 right away.

## Your turn

1. Price a ticket with an `@` binding. In the starter, the free arm works, but the backstage arm returns a placeholder `0`. Change it so prices from 100 to 500 add a 50 fee, and any other backstage price stays as written.
   **Check:** After your change, the output is exactly:
   ```text
   price = 250
   price = 5
   ```
2. Measure a header value with `let-else`. In the starter, `value_len` always returns the placeholder `0`. Use `let-else` so a header with no colon returns 0, and a good header returns the length of its trimmed value.
   **Check:** After your change, the output is exactly:
   ```text
   4
   0
   0
   ```

```rust,playground
enum Ticket {
    Backstage(u32),
    Free,
}

fn price(ticket: &Ticket) -> u32 {
    match ticket {
        Ticket::Backstage(_price) => 0,
        Ticket::Free => 0,
    }
}

fn value_len(header: &str) -> usize {
    0
}

fn main() {
    println!("price = {}", price(&Ticket::Backstage(200)));
    println!("price = {}", price(&Ticket::Backstage(5)));
    println!("{}", value_len("A: 1234"));
    println!("{}", value_len("broken"));
    println!("{}", value_len("Empty:   "));
}
```

## Take it to your machine

The same patterns, at full size, live in this day's project in `src/main.rs`. Run it on your own computer:

```sh
cargo run --manifest-path day-22-patterns-matching/Cargo.toml
cargo test --manifest-path day-22-patterns-matching/Cargo.toml
```

The local tasks, condensed:

1. Classify numbers with literal, range, and guarded arms, covering zero, small, negative, and positive cases. Acceptance: `classify_covers_arms` passes.
2. Parse a `Key: Value` header with `let-else`, rejecting missing colons and empty parts. Acceptance: `parse_header_ok_and_malformed` and `header_value_len_uses_let_else` pass.
3. Destructure points, tuples, and message variants. Acceptance: `quadrant_and_tuple_destructure` and `describe_message_variants` pass.
4. Bind with `@` and ignore with `_` and `..` for ticket prices. Acceptance: `ticket_price_and_vip` passes.
5. Simplify with `if let`, `while let`, and `matches!`. Acceptance: `if_while_matches_helpers` passes.

Now open `src/main.rs` and find each pattern from this page at full size.

## Recap

- Now you can sort values with match arms using literals, ranges, and guards.
- Now you can take structs, tuples, and enums apart with destructuring.
- Now you can keep a whole value with `@` bindings and skip unneeded pieces with `_` and `..`.
- Now you can use `if let` and `while let` for patterns that may fail, `let-else` for early returns, and `matches!` for yes-or-no checks.

## Definition of Done

- [ ] I ran every try-it box on this page.
- [ ] I completed both "Your turn" exercises and matched the expected output.
- [ ] `cargo run --manifest-path day-22-patterns-matching/Cargo.toml` prints all five task sections.
- [ ] `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` are all green for this day.
- [ ] I answered the Day 22 quiz questions in `quizzes.md`.
- [ ] I filled in today's row of my progress tracker.

## Resources

- Book Ch 18: <https://doc.rust-lang.org/book/ch18-00-patterns.html>
- Explanations and examples are written for this course and follow *The Rust Programming Language* (Steve Klabnik & Carol Nichols), freely available under CC BY-SA 4.0 — see the link above.
- Rust Reference, Patterns: <https://doc.rust-lang.org/reference/patterns.html>

## Stretch (optional)

- Write a pattern that cannot compile, such as binding a sometimes-fitting pattern with a plain `let`, and note why the compiler stops you.
- Rewrite one `match` that only answers yes or no using `matches!` with a guard, and compare how it reads.
- Parse `Key=Value` lines, using an `@` range check on the value's length.
