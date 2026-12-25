# Day 31 — Files, Paths, I/O & Log Parsing

Part II — Beyond the Book · Prerequisite: Day 15 (minigrep refactor) · Time: ~90 min

> **Part II — Beyond the Book.** You should already know: Day 15 (minigrep refactor). New words are defined as they appear.
> Try-it boxes run in this page; the full project runs on your machine (commands below).

### Warm-up (runs in this page)
```rust,playground
use std::path::Path;
fn main() {
    let p = Path::new("/tmp/notes/today.txt");
    println!("{:?}", p.file_name());
    println!("{:?}", p.extension());
    println!("{:?}", p.parent());
}
```
**Predict:** What are the three lines? **What happens:** `"today.txt"`, `"txt"`, `"/tmp/notes"` — Path answers questions about a path without touching the filesystem.

## Objectives

- Build paths with `Path` / `PathBuf` and use `file_name`, `extension`, `with_extension`, `parent`.
- Create, read, list, and remove directories and files with `std::fs`.
- Stream a file with `BufReader` and write one with `BufWriter` + `flush`.
- Parse structured lines with `regex` named captures and timestamps with `chrono`.
- Return typed errors and expose the underlying cause through `Error::source`.
- Write a file **atomically** (`write .tmp` → `rename`) so readers never see a partial file.

## Pre-read

- `std::path`: <https://doc.rust-lang.org/std/path/index.html>
- `std::fs`: <https://doc.rust-lang.org/std/fs/index.html>
- `std::io::BufRead` / `BufWriter`: <https://doc.rust-lang.org/std/io/index.html>
- `regex` crate syntax: <https://docs.rs/regex/latest/regex/>
- `chrono` formatting/parsing: <https://docs.rs/chrono/latest/chrono/format/strftime/index.html>

## Demo

`cargo run --manifest-path day-31-files-paths-io/Cargo.toml` prints:

1. `--- Parsed 5 entries ---`: five `timestamp [Level] message` lines.
2. `--- Summary ---`: counts by level, ordered `Debug, Info, Warn, Error` (BTreeMap).
3. `--- Atomic write ---`: the report content read back from disk.
4. `--- Path operations ---`: `file_name`, `extension`, `with_extension`, `parent`.
5. `--- Directory listing ---`: `app.log` and `summary.txt`.

Everything happens in a unique directory under `std::env::temp_dir()` that is
removed at the end, so re-running never collides with stale state.

## Tasks

### 1. Filter by level

Steps: write `fn filter_by_level<'a>(entries: &'a [LogEntry], level: Level) -> Vec<&'a LogEntry>`
and call it for `Level::Error` in `main`.

Acceptance: the sample log yields exactly one `Error` entry; a test covers a level
with zero matches (empty vector, not a panic).

### 2. Graceful `NotFound`

Steps: add `fn read_log_or_empty(path: &Path, pattern: &Regex) -> Result<Vec<LogEntry>, Box<dyn Error>>`
that returns `Ok(Vec::new())` when `File::open` fails with `ErrorKind::NotFound`
and propagates every other error.

Acceptance: reading a missing path returns `Ok(vec![])`; reading a directory path
still returns `Err`; both tested.

### 3. Append mode

Steps: write `fn append_line(path: &Path, line: &str) -> io::Result<()>` using
`OpenOptions::new().create(true).append(true)`; append one line and re-read.

Acceptance: the file grows by exactly one line and the original lines are intact;
a test asserts the count before and after.

### 4. Recursive listing

Steps: write `fn walk(dir: &Path, max_depth: usize) -> io::Result<Vec<PathBuf>>`
that recurses into subdirectories up to `max_depth` and returns files sorted.

Acceptance: a tree `a.txt`, `sub/b.txt`, `sub/deep/c.txt` with `max_depth = 1`
returns only `a.txt` and `sub/b.txt`; `max_depth = 0` returns only top-level files.

### 5. Reject bad timestamps with a clear message

Steps: call `parse_line` on `2026-13-99T09:00:00 INFO nope` and print the full
error chain (`{error}` then `{source}`).

Acceptance: the demo prints `bad timestamp: ...` followed by chrono's message;
`cargo test` asserts `source().is_some()` for that variant.

## Stretch

- Replace the `Level` `FromStr` match with `serde` + `#[serde(rename_all = "UPPERCASE")]`
  (you will need `serde` as a dependency; compare the trade-off).
- Add a `--since <timestamp>` filter and parse it with the same `chrono` format.
- Make `write_report` fsync the file (`File::sync_all`) before the rename and explain
  the durability guarantee it adds.
- Read `std::fs::rename` docs and list the platforms where it is **not** atomic.

## Definition of Done checklist

- [ ] `cargo run --manifest-path day-31-files-paths-io/Cargo.toml` shows all five sections
- [ ] `cargo fmt --check --manifest-path day-31-files-paths-io/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-31-files-paths-io/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-31-files-paths-io/Cargo.toml` all green (≥ 9 tests after tasks)
- [ ] Quiz 21 in `quizzes.md` answered (`PathBuf`, buffered I/O, atomic rename)

## Resources

- `std::path::Path`: <https://doc.rust-lang.org/std/path/struct.Path.html>
- `std::fs::read_dir`: <https://doc.rust-lang.org/std/fs/fn.read_dir.html>
- `BufWriter` and `flush`: <https://doc.rust-lang.org/std/io/struct.BufWriter.html>
- `regex` crate: <https://docs.rs/regex/latest/regex/>
- `chrono` `NaiveDateTime`: <https://docs.rs/chrono/latest/chrono/naive/struct.NaiveDateTime.html>
