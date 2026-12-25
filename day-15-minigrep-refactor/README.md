# Day 15 — Refactoring minigrep (Book Ch 12.4–12.5)

By the end, you can split one big program into a library crate with `Config` and `search` modules, and drive everything from a thin `main`. Time: ~75 minutes. Try-it boxes run in this page — no install needed. The last section takes the same ideas to your own computer, where the code lives in real files.

## Words you'll learn

| Word | What it means | Tiny example |
| --- | --- | --- |
| refactor | reorganize code without changing what it does | split main into modules |
| struct | a named group of fields | `struct Config { query, path }` |
| constructor | a function that builds a struct | `Config::new(args)` |
| library | code meant to be used by others, tested directly | `search.rs` |
| binary | the runnable program | `main.rs` |
| TDD | write the test first, watch it fail, then make it pass | test → fail → code |

## Lesson

### 1. Bundle settings into a struct

Instead of passing many loose strings around, put related settings in one struct. A constructor function parses raw input and returns a `Result` when the input is bad.

```rust,playground
struct Config {
    query: String,
    ignore_case: bool,
}

impl Config {
    fn build(args: &[String]) -> Result<Config, String> {
        if args.len() < 2 {
            return Err(String::from("not enough arguments"));
        }
        Ok(Config { query: args[0].clone(), ignore_case: args[1] == "1" })
    }
}

fn main() {
    let args = vec![String::from("frog"), String::from("1")];
    match Config::build(&args) {
        Ok(config) => println!("query = {}", config.query),
        Err(msg) => println!("problem: {msg}"),
    }
}
```

**Predict:** What prints for the good and the bad case?

**What happens:** It prints `query = frog`. With an empty `args` list, the same `match` would print `problem: not enough arguments` instead.

### 2. Extract the search into a module

The search function is pure, so it can live in its own module. `pub` makes it visible to the rest of the program.

```rust,playground
pub mod search {
    pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
        contents
            .lines()
            .filter(|line| line.contains(query))
            .collect()
    }
}

fn main() {
    let poem = "Rust is fun.\nRust is fast.";
    let hits = search::search("Rust", poem);
    println!("{hits:?}");
}
```

**Predict:** What prints?

**What happens:** It prints `["Rust is fun.", "Rust is fast."]`. The module path `search::search` names the function.

### 3. A run function that owns the loop

A `run` function does the work — reading contents and printing results — and returns `Result` so `main` only handles errors.

```rust,playground
struct Config { query: String }

fn run(config: Config, contents: &str) -> Result<(), String> {
    let results: Vec<&str> = contents
        .lines()
        .filter(|line| line.contains(&config.query))
        .collect();
    for line in results {
        println!("{line}");
    }
    Ok(())
}

fn main() {
    let config = Config { query: String::from("frogs") };
    let contents = String::from("I love frogs.\nNo frogs here.\nfrogs rock");
    run(config, &contents).unwrap();
}
```

**Predict:** How many lines print?

**What happens:** Two lines print (`I love frogs.` and `frogs rock`). `run` did the searching; `main` just called it.

### 4. Error messages go to stderr

Real CLIs print normal output to stdout and error messages to stderr, so pipes and logs stay clean.

```rust,playground
fn main() {
    eprintln!("this is an error message, separate from stdout");
    println!("this is normal output");
}
```

**Predict:** Where do the two lines go?

**What happens:** Both appear on the terminal, but the first went to the error stream. If you piped stdout to a file, only the second line would land there.

## Your turn

1. Add case-insensitivity to the config: when `ignore_case` is true, match lines ignoring case.

```rust,playground
struct Config { query: String, ignore_case: bool }

fn run(config: &Config, contents: &str) -> Vec<String> {
    // TODO: when ignore_case, lowercase line and query before .contains()
    contents
        .lines()
        .filter(|line| line.contains(&config.query))
        .map(|l| l.to_string())
        .collect()
}

fn main() {
    let c = Config { query: String::from("frogs"), ignore_case: true };
    let hits = run(&c, "I love FROGS.");
    println!("{hits:?}");
}
```

**Check:** After your fix, the output is exactly:
```
["I love FROGS."]
```

2. Make `Config::build` reject a query that is empty, returning `Err(String::from("empty query"))`.

```rust,playground
struct Config { query: String }

impl Config {
    fn build(args: &[String]) -> Result<Config, String> {
        if args.is_empty() {
            return Err(String::from("not enough arguments"));
        }
        // TODO: also return Err("empty query") when args[0] is empty
        Ok(Config { query: args[0].clone() })
    }
}

fn main() {
    let bad = vec![String::new()];
    println!("{:?}", Config::build(&bad).map(|c| c.query));
}
```

**Check:** After your fix, the output is exactly `Err("empty query")`.

## Take it to your machine

The boxes above used one inline `pub mod` block. On your machine, `search` and `Config` live in real files — `src/config.rs` and `src/search.rs` — and `main.rs` declares them.

```sh
cargo run --manifest-path day-15-minigrep-refactor/Cargo.toml -- frog poem.txt
IGNORE_CASE=1 cargo run --manifest-path day-15-minigrep-refactor/Cargo.toml -- FROG poem.txt
cargo test --manifest-path day-15-minigrep-refactor/Cargo.toml
cargo fmt --check --manifest-path day-15-minigrep-refactor/Cargo.toml
cargo clippy --all-targets --manifest-path day-15-minigrep-refactor/Cargo.toml -- -D warnings
```

Now do these steps in the day-15 project (`src/main.rs`, `src/config.rs`, `src/search.rs`):

1. Move `Config` into `src/config.rs` and `search` into `src/search.rs`; declare both with `mod` in `main.rs`. Done when `cargo run` output is unchanged.
2. Add `Config::build` tests for too-few arguments. Done when `cargo test` passes.
3. Route errors: `main` prints to `eprintln!` and exits 1 on `Err`. Done when a bad run exits non-zero with a message on stderr.
4. `IGNORE_CASE`: read the env var with `std::env::var` and thread it into the search. Done when `IGNORE_CASE=1 cargo run -- FROG poem.txt` matches.

## Recap

- Now you can group settings in a struct built from raw input with a `Result` constructor.
- Now you can extract pure logic into a module with `pub`.
- Now you can put the work in a `run` function and keep `main` thin.
- Now you know errors belong on stderr.

## Definition of Done

- [ ] Every Try-it box runs; the last one shows a compile error, as expected
- [ ] Both Your turn exercises print their Check outputs
- [ ] `cargo run --manifest-path day-15-minigrep-refactor/Cargo.toml -- frog poem.txt` prints matches
- [ ] `cargo fmt --check`, `cargo clippy`, and `cargo test` are green for this day
- [ ] Day 15 quiz in `quizzes.md` answered
- [ ] Day 15 checked off in your progress tracker

## Resources

- Book Ch 12.4 (Refactoring to Improve Modularity and Error Handling): <https://doc.rust-lang.org/book/ch12-04-testing-the-library-s-functionality.html> — Read this section; the lesson follows the same order.
- Explanations and examples are written for this course and follow *The Rust Programming Language* (Steve Klabnik & Carol Nichols), freely available under CC BY-SA 4.0 — see the link above.
- Book Ch 12.6 (Writing to Stderr Instead of Stdout): <https://doc.rust-lang.org/book/ch12-06-writing-to-stderr-instead-of-stdout.html>

## Stretch (optional)

- Add a `line_numbers` option to Config and return `(usize, &str)` pairs from search.
- Write an integration test in `tests/cli.rs` that runs the whole `run` path.
