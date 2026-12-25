# Day 43 — Production CLIs with `clap`

Part II — Beyond the Book · Prerequisite: Day 15 (minigrep CLI) · Time: ~80 min

> **Part II — Beyond the Book.** You should already know: Day 15 (minigrep CLI). New words are defined as they appear.
> Try-it boxes run in this page; the full project runs on your machine (commands below).

### Warm-up (runs in this page)

```rust,playground
struct Args {
    name: String,
    count: u32,
}

fn parse(args: &[String]) -> Args {
    Args {
        name: args[0].clone(),
        count: args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1),
    }
}

fn main() {
    let a = parse(&[String::from("hello"), String::from("3")]);
    println!("{} x{}", a.name, a.count);
}
```
**Predict:** What prints? **What happens:** `hello x3` — hand-parsing arguments is exactly what the `clap` crate automates in the lesson.


## Objectives

- Describe a whole CLI with `#[derive(Parser)]`, `#[command]`, and `#[derive(Subcommand)]`.
- Validate values at parse time with `value_parser` ranges and `ValueEnum`.
- Support env fallbacks (`env = "DAY45_DB"`) and a TOML config file.
- Add global flags (`-v/-vv`, `--config`) that work before or after the subcommand.
- Test the parser with `Cli::try_parse_from` — no process spawning, no env mutation.
- Understand exit codes: `0` success, `2` usage error, `1` runtime error.

## Pre-read

- clap derive tutorial: <https://docs.rs/clap/latest/clap/_derive/_tutorial/index.html>
- clap derive reference: <https://docs.rs/clap/latest/clap/_derive/index.html>
- clap `ValueEnum`: <https://docs.rs/clap/latest/clap/trait.ValueEnum.html>
- `toml` crate: <https://docs.rs/toml/latest/toml/>

## Demo

```sh
cargo run --manifest-path day-43-clap-cli/Cargo.toml -- add "write docs" --priority 5
# verbose = 0
# config  = Config { database: "tasks.toml", verbose: false }
# add: "write docs" (priority 5) -> tasks.toml

cargo run --manifest-path day-43-clap-cli/Cargo.toml -- -vv list --status done
cargo run --manifest-path day-43-clap-cli/Cargo.toml -- --help
cargo run --manifest-path day-43-clap-cli/Cargo.toml -- add "x" --priority 9   # exit 2
```

`--help` is generated from the doc comments; `--priority 9` is rejected by the
range parser before `main` runs.

## Tasks

### 1. Add a `done` subcommand

Steps: add `Done { id: u64 }` with the same `range(1..)` parser as `remove` and
handle it in `main` (print `done: id = N`).

Acceptance: `done 3` parses; `done 0` exits with code `2`; both tested with
`try_parse_from`.

### 2. Output format enum

Steps: add a global `--output <text|json>` `ValueEnum` with `text` as default;
print the selected format in `main` and use `serde_json` to emit a JSON object
for `show-config` when `json` is selected.

Acceptance: `show-config --output json` prints valid JSON; the default prints the
`Debug` form; both tested.

### 3. `conflicts_with` and `requires`

Steps: add `--dry-run` to `remove` and make `--force` conflict with `--dry-run`;
add `--yes` to `add` and make `--force` require it. Read the generated error.

Acceptance: `remove 1 --force --dry-run` fails with a clap conflict error;
`remove 1 --force` fails with "required"; both tested.

### 4. Shell completions

Steps: add `clap_complete` as a dependency and a `completions <shell>` subcommand
that writes to stdout with `generate(shell, &mut Cli::command(), "taskctl", &mut stdout)`.

Acceptance: `completions bash` prints a script; `completions zsh` prints a different
one; a test asserts the output contains `taskctl`.

### 5. Friendly usage errors

Steps: replace `Cli::parse()` with `Cli::try_parse()` and on `Err(error)` print
`error.render()` to stderr and `std::process::exit(2)` for usage errors, `0` for
`--help`/`--version`.

Acceptance: `add` with no title prints the usage to stderr and exits `2`;
`--help` exits `0`; both verified in a shell.

## Stretch

- Add `#[arg(value_parser = parse_date)]` with a custom parser returning a `chrono::NaiveDate`.
- Add a `--color <auto|always|never>` flag and wire it to `anstream`.
- Generate a man page with `clap_mangen`.
- Replace the hand-written config loader with `figment` or `config` and merge
  CLI > env > file > defaults in that order.

## Definition of Done checklist

- [ ] `cargo run --manifest-path day-43-clap-cli/Cargo.toml -- add "write docs" --priority 5` works
- [ ] `cargo run --manifest-path day-43-clap-cli/Cargo.toml -- --help` shows subcommands and global flags
- [ ] `cargo fmt --check --manifest-path day-43-clap-cli/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-43-clap-cli/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-43-clap-cli/Cargo.toml` all green (≥ 12 tests after tasks)
- [ ] Quiz 45 in `quizzes.md` answered (derive API, `ValueEnum`, env fallback, exit codes)

## Resources

- clap: <https://docs.rs/clap/latest/clap/>
- clap derive tutorial: <https://docs.rs/clap/latest/clap/_derive/_tutorial/index.html>
- clap examples: <https://github.com/clap-rs/clap/tree/master/examples>
- `clap_complete`: <https://docs.rs/clap_complete/latest/clap_complete/>
- `toml`: <https://docs.rs/toml/latest/toml/>
