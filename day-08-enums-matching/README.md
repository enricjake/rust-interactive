# Day 08 — Enums and matching (Book Ch 6)

By the end, you can define custom types with `enum`, use `match` to handle each case, and understand that `match` forces you to handle every variant. Time: ~70 minutes. Try-it boxes run in this page — no install needed. The last section takes the same ideas to your own computer.

## Words you'll learn

| Word | What it means | Tiny example |
| --- | --- | --- |
| enum | a type that can be one of several named variants | `enum Color { Red, Green, Blue }` |
| variant | one of the named kinds an enum can take | `Info`, `Warning` |
| match | choose a branch based on the value's variant | `match x { ... }` |
| pattern | the part of a match that captures a value | `LogSeverity::Critical(s)` |
| discard | ignore a value with `_` | `_` |
| exhaust | handle every variant so the compiler is happy | `match severity { Info => ..., Warning => ..., Critical => ... }` |

## Lesson

### 1. Define an enum with variants

An enum lists the possible kinds a value can have. Each kind is a variant.

```rust,playground
enum LogSeverity {
    Info,
    Warning,
    Critical(String), // Carries a specific subsystem message
}

fn main() {
    println!("variants: Info, Warning, Critical");
}
```

**Predict:** What three kinds of log messages exist?

**What happens:** It prints `variants: Info, Warning, Critical`. The enum lists three variants.

### 2. Use `match` to handle each variant

`match` checks the value's variant and runs the corresponding block. It ensures you handle every variant, which is why it's safe.

```rust,playground
enum LogSeverity {
    Info,
    Warning,
    Critical(String),
}

fn handle_log(severity: LogSeverity) {
    match severity {
        LogSeverity::Info => {
            println!("💡 INFO: System operating normally.");
        }
        LogSeverity::Warning => {
            println!("⚠️ WARNING: High resource usage detected.");
        }
        LogSeverity::Critical(subsystem) => {
            println!("🚨 CRITICAL ERROR: Component '{}' has crashed!", subsystem);
        }
    }
}

fn main() {
    handle_log(LogSeverity::Critical(String::from("Database")));
}
```

**Predict:** What happens when you pass `Critical(String::from("Database"))`?

**What happens:** It prints `🚨 CRITICAL ERROR: Component 'Database' has crashed!`.

### 3. Match on an enum in a function

You can match on an enum inside any function, not just `main`. The compiler checks that all variants are handled.

```rust,playground
enum LogSeverity {
    Info,
    Warning,
    Critical(String),
}

fn severity_label(severity: &LogSeverity) -> &'static str {
    match severity {
        LogSeverity::Info => "INFO",
        LogSeverity::Warning => "WARNING",
        LogSeverity::Critical(_) => "CRITICAL",
    }
}

fn main() {
    println!("{}", severity_label(&LogSeverity::Critical(String::from("Network"))));
}
```

**Predict:** What string prints for `Critical`?

**What happens:** It prints `CRITICAL`. The `_` means "any value" for the `String` field.

### 4. A compile error if you forget a variant

If you forget to handle a variant in `match`, the compiler refuses to compile. That's how `match` keeps you safe.

```rust,playground,compile_fail
```rust,playground
enum LogSeverity {
    Info,
    Warning,
    Critical(String),
}

fn handle_log2(severity: LogSeverity) {
fn main() {
    // compile_fail: this will fail because Critical is missing
}}
    match severity {
        LogSeverity::Info => {}
        LogSeverity::Warning => {}
        // Critical is missing
    }
}
```

**Predict:** Will this compile?

**What happens:** No output — the compiler stops with error E0004: non-exhaustive patterns. `Critical(String)` is missing, so the program never runs.

## Your turn

1. Write a function `severity_emoji(severity: LogSeverity) -> &'static str` that returns `"💡"` for Info, `"⚠️"` for Warning, and `"🚨"` for Critical. Define the enum yourself in the starter.

```rust,playground
enum LogSeverity {
    Info,
    Warning,
    Critical(String),
}

fn severity_emoji(severity: LogSeverity) -> &'static str {
    match severity {
        LogSeverity::Info => "💡",
        LogSeverity::Warning => "⚠️",
        LogSeverity::Critical(_) => "🚨",
    }
}

fn main() {
    println!("{}", severity_emoji(LogSeverity::Info));
}
```

**Check:** After your fix, `main` prints `💡`.

2. Add tests for `severity_label` checking all three variants produce the correct label. Define the enum in the starter.

```rust,playground,tests
enum LogSeverity {
    Info,
    Warning,
    Critical(String),
}

fn severity_label(severity: &LogSeverity) -> &'static str {
    match severity {
        LogSeverity::Info => "INFO",
        LogSeverity::Warning => "WARNING",
        LogSeverity::Critical(_) => "CRITICAL",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn labels_are_correct() {
        assert_eq!(severity_label(&LogSeverity::Info), "INFO");
        assert_eq!(severity_label(&LogSeverity::Warning), "WARNING");
        assert_eq!(severity_label(&LogSeverity::Critical(String::from("x"))), "CRITICAL");
    }
}
```

**Check:** After your fix, `cargo test` passes the test.

## Take it to your machine

Run the full project locally:

```sh
cargo run --manifest-path day-08-enums-matching/Cargo.toml
cargo test --manifest-path day-08-enums-matching/Cargo.toml
cargo fmt --check --manifest-path day-08-enums-matching/Cargo.toml
cargo clippy --all-targets --manifest-path day-08-enums-matching/Cargo.toml -- -D warnings
```

Now do these steps in `src/main.rs`:

1. Add an enum `LogSeverity` with variants `Info`, `Warning`, `Critical(String)`. Done when `cargo test` passes.
2. Write a `match` that handles all variants and prints a message for each. Done when `cargo run` prints messages.
3. Write a `severity_label` function that returns the string label for each variant. Done when `cargo test` passes.
4. Intentionally remove one variant from a `match` to see the compiler error E0004. Done when you read the error text.

## Recap

- Now you can define an enum with several named variants.
- Now you can use `match` to run different code per variant.
- Now you can capture extra data from variants like `Critical(String)`.
- Now you know `match` requires every variant to be handled.

## Definition of Done

- [ ] Every Try-it box runs; the compile-fail box shows E0004 as expected
- [ ] Both Your turn exercises print their Check outputs
- [ ] `cargo run --manifest-path day-08-enums-matching/Cargo.toml` prints the full demo
- [ ] `cargo fmt --check`, `cargo clippy`, and `cargo test` are green for this day
- [ ] Day 08 quiz in `quizzes.md` answered
- [ ] Day 08 checked off in your progress tracker

## Resources

- Book Ch 6 (Enums and Pattern Matching): <https://doc.rust-lang.org/book/ch06-00-enums.html> — Read this section; the lesson follows the same order.
- Explanations and examples are written for this course and follow *The Rust Programming Language* (Steve Klabnik & Carol Nichols), freely available under CC BY-SA 4.0 — see the link above.
- Book Ch 6.2 (The match Control Flow Operator): <https://doc.rust-lang.org/book/ch06-02-match.html>

## Stretch (optional)

- Add a `None` variant to `LogSeverity` and handle it in `match`.
- Write a function that converts a `LogSeverity` to its emoji and prints it.