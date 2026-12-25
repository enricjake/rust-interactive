# Day 14 — Building minigrep: search in memory (Book Ch 12.1–12.3)

By the end, you can build a pure search function and test it, before wiring it to files and the command line. Time: ~75 minutes. Try-it boxes run in this page — no install needed (they read text from a variable). The last section takes the same ideas to your own computer, where the same code reads a real file.

## Words you'll learn

| Word | What it means | Tiny example |
| --- | --- | --- |
| CLI | a program you run from the terminal with arguments | `minigrep frog poem.txt` |
| argument | a value typed after the program name | `frog` |
| query | the text you are searching for | `"frog"` |
| contents | the text you are searching inside | the file's text |
| split | cut text into pieces at a separator | `.lines()` |
| collect | gather results into a list | `.collect::<Vec<_>>()` |

## Lesson

### 1. Search one string for a query

The heart of minigrep is a pure function: given a query and some text, return the lines that contain the query. In the page, the text is a variable; on your machine it comes from a file.

```rust,playground
fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    contents
        .lines()
        .filter(|line| line.contains(query))
        .collect()
}

fn main() {
    let poem = "Rust is fun.\nI love frogs.\nRust is fast.";
    let matches = search("frogs", poem);
    println!("{matches:?}");
}
```

**Predict:** How many lines match the query?

**What happens:** It prints `["I love frogs."]`. `.lines()` cut the text at newlines, `.filter` kept only lines containing `frogs`, and `.collect` gathered them into a list.

### 2. Empty results are normal

When nothing matches, the function returns an empty list — that is not an error, just an answer.

```rust,playground
fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    contents
        .lines()
        .filter(|line| line.contains(query))
        .collect()
}

fn main() {
    let poem = "Rust is fun.\nI love frogs.";
    println!("{:?}", search("zebra", poem));
    println!("{:?}", search("Rust", poem));
}
```

**Predict:** Which call returns `[]`?

**What happens:** It prints `[]` then `["Rust is fun.", "Rust is fast."]`. The empty result means "no line contained the query".

### 3. Testing the search function

Because `search` is pure, tests are simple: run it, compare the result.

```rust,playground,tests
fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    contents
        .lines()
        .filter(|line| line.contains(query))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_result() {
        assert_eq!(search("duct", "safe, fast, productive.\nPick three.\nDuct tape."), vec!["safe, fast, productive."]);
    }

    #[test]
    fn no_result() {
        assert!(search("zzz", "safe, fast").is_empty());
    }
}

fn main() {
    println!("ready");
}
```

**Predict:** Why does `Duct tape.` not match?

**What happens:** The run prints `test result: ok`. Search is case-sensitive: `duct` does not equal `Duct`.

## Your turn

1. Make the search case-insensitive: lowercase both the line and the query before comparing.

```rust,playground
fn search_insensitive<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    // TODO: like search(), but lowercase query and line before .contains()
    contents.lines().filter(|line| line.contains(query)).collect()
}

fn main() {
    let poem = "Rust is fun.\nI love FROGS.";
    println!("{:?}", search_insensitive("frogs", poem));
}
```

**Check:** After your fix, the output is exactly:
```
["I love FROGS."]
```

2. Count the matches instead of returning them.

```rust,playground
fn count_matches(query: &str, contents: &str) -> usize {
    // TODO: return how many lines contain query
    0
}

fn main() {
    let poem = "Rust is fun.\nRust is fast.";
    println!("{}", count_matches("Rust", poem));
}
```

**Check:** After your fix, the output is exactly `2`.

## Take it to your machine

The boxes above read text from a variable. On your machine, the same `search` function reads a real file, chosen by command-line arguments.

```sh
cargo run --manifest-path day-14-minigrep/Cargo.toml -- frog poem.txt
cargo test --manifest-path day-14-minigrep/Cargo.toml
cargo fmt --check --manifest-path day-14-minigrep/Cargo.toml
cargo clippy --all-targets --manifest-path day-14-minigrep/Cargo.toml -- -D warnings
```

Now do these steps in `src/main.rs`:

1. Arguments: read `query` and `file_path` from `std::env::args()`. Done when running with two arguments prints both.
2. Read the file: load `poem.txt` with `std::fs::read_to_string` and pass it to `search`. Done when matches print.
3. Return `Result`: wrap config building in `Result<Config, &str>` so bad arguments give `Err("not enough arguments")`. Done when `cargo test` covers both cases.
4. Print errors to stderr and exit code 1 on failure. Done when `cargo run` with no args exits non-zero.

## Recap

- Now you can write a pure search function over text in memory.
- Now you can chain `.lines()`, `.filter()`, and `.collect()` to build results.
- Now you can test the search function with exact expected lines.
- Now you know the page version reads a variable; the local version reads a file.

## Definition of Done

- [ ] Every Try-it box runs; the tests run passes
- [ ] Both Your turn exercises print their Check outputs
- [ ] `cargo run --manifest-path day-14-minigrep/Cargo.toml -- frog poem.txt` prints matches
- [ ] `cargo fmt --check`, `cargo clippy`, and `cargo test` are green for this day
- [ ] Day 14 quiz in `quizzes.md` answered
- [ ] Day 14 checked off in your progress tracker

## Resources

- Book Ch 12.1 (Accepting Command Line Arguments): <https://doc.rust-lang.org/book/ch12-01-accepting-command-line-arguments.html> — Read this section; the lesson follows the same order.
- Explanations and examples are written for this course and follow *The Rust Programming Language* (Steve Klabnik & Carol Nichols), freely available under CC BY-SA 4.0 — see the link above.
- Book Ch 12.6 (Working with Environment Variables): <https://doc.rust-lang.org/book/ch12-06-writing-to-stderr-instead-of-stdout.html>

## Stretch (optional)

- Add `IGNORE_CASE=1` support: read the env var with `std::env::var`.
- Return line numbers along with each matching line.
