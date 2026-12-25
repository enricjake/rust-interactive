# Day 44 — Capstone Part 1: Task-Tracker Design + Scaffold

Part III — Capstone · Prerequisite: Part I finished (through Day 25) · Time: ~2h

> **Part III — Capstone.** You should already know: Part I finished (through Day 25). New words are defined as they appear.
> Try-it boxes run in this page; the full project runs on your machine (commands below).

### Warm-up (runs in this page)

```rust,playground
fn main() {
    let routes = [("GET /tasks", "list all"), ("POST /tasks", "create one")];
    for (route, handler) in routes {
        println!("{route} -> {handler}");
    }
}
```
**Predict:** What shape is this data? **What happens:** A table of route-to-handler pairs — designing your capstone starts as a table like this, then becomes code.


## Objectives

- Freeze the capstone domain: `Task` + `TaskStore` (B-tree backed, pure ops).
- Parse CLI args by hand (`Command` enum, no clap yet).
- Leave persistence + polish explicitly for Day 45.

## Pre-read

- Day 14/15 minigrep `Config::build` pattern (testable arg parsing).
- `BTreeMap` vs `HashMap` ordering guarantees.

## Demo

```sh
cargo run --manifest-path day-44-capstone-design/Cargo.toml
cargo run --manifest-path day-44-capstone-design/Cargo.toml -- add "Buy milk"
cargo test --manifest-path day-44-capstone-design/Cargo.toml
```

Demo seeds 3 tasks, completes #1, prints all/open views, and shows the parse of your real argv.

## Tasks

1. Domain — `Task { id, title, done, priority }` + `Task::new`.
   - Acceptance: constructor sets `done=false`, priority default.
2. Store ops — `add/get/complete/remove/list/filter/count_open/is_empty/len`.
   - Acceptance: `list()` is id-ordered; `complete` distinguishes flipped vs already-done vs unknown.
3. Validation — `add` rejects blank titles.
   - Acceptance: test asserts `is_empty()` after rejected add.
4. Arg parser — `parse_args` handles `add/complete/remove/list/open/help` + errors.
   - Acceptance: ≥4 parser tests (happy + error paths).

## Stretch

- Add priorities (`add --priority 3`) and sort open tasks by priority.
- Add due dates as validated `String`s (`YYYY-MM-DD`).
- Split into modules (`domain.rs`, `cli.rs`) ahead of Day 45.

## Definition of Done

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` green (≥7 tests).
- README contains the ADR + Day-45 plan below.

## Resources

- The Rust Book Ch 8 (collections), Ch 12 (CLI patterns)

## Architecture Decision Record (ADR)

- Status: accepted (Day 44) · Scope: capstone task tracker.
- Modules: single `main.rs` now (`Task`, `TaskStore`, `Command`, `parse_args`,
  `format_task`); Day 45 keeps the same shape + persistence fns to minimize churn.
  A multi-file split (`domain`/`store`/`cli`) is deferred until the CLI grows flags.
- Data model: `Task { id: u32, title: String, done: bool, priority: u8 }`;
  `TaskStore { tasks: BTreeMap<u32, Task>, next_id: u32 }`. BTreeMap chosen for
  deterministic id-ordered listing (tests + UX) at negligible perf cost for this scale.
- Persistence format (decided for Day 45): pretty-printed JSON via serde
  (`TaskStore` derives Serialize/Deserialize, missing-field defaults for
  forward-compat). Chosen over CSV (weak nesting), TOML (weaker tooling for maps),
  and sqlite (dependency + migration overhead for a learning capstone).
- Error strategy: domain fns return `Result<T, String>` / `Option`; only `main`
  touches the terminal (`println`/`eprintln`) and process exit codes. No `unwrap`
  in non-test code; I/O errors gain file-path context at the boundary.
- CLI parsing: hand-rolled `parse_args` on Day 44 to practice iterators/error
  paths; Day 45 extends it with a global `--db PATH` flag. clap is deliberately
  deferred (possible stretch) to keep the dependency story: Day 44 std-only,
  Day 45 +serde/serde_json only.

## Day-45 Build Plan

1. Derive `Serialize/Deserialize` on `Task`/`TaskStore` (+ defaults for old files).
2. Add `TaskStore::load` (missing file → empty) and `save` (copy prev to `.bak`, write pretty JSON).
3. Extend CLI: global `--db PATH` (default `/tmp/day30_tasks.json`), subcommands
   `add/complete/remove/list/open/demo/help`; no-args → seed demo mode.
4. Wire `main() -> ExitCode`: 0 success, 1 I/O/parse-of-file errors, 2 usage/domain errors; all errors via `eprintln`.
5. Tests ≥7: domain flow, blank-title rejection, ordering, missing-file load,
   save/load roundtrip in `/tmp`, `.bak` creation, corrupt-JSON error, CLI `--db` parsing.
6. Verify: `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`,
   `cargo run` matrix (no-args, add, list, complete, bad input exit code).
