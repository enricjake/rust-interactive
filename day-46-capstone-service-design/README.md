# Day 46 — Capstone 2, Part 1: Service Design & Data Layer

Part III — Capstone · Prerequisite: Days 41-43 (axum, sqlx, clap) · Time: ~100 min

> **Part III — Capstone.** You should already know: Days 41-43 (axum, sqlx, clap). New words are defined as they appear.
> Try-it boxes run in this page; the full project runs on your machine (commands below).

### Warm-up (runs in this page)

```rust,playground
fn validate(title: &str) -> Result<(), String> {
    if title.is_empty() {
        Err(String::from("title required"))
    } else {
        Ok(())
    }
}

fn main() {
    println!("{:?}", validate("ship"));
    println!("{:?}", validate(""));
}
```
**Predict:** What do the two lines print? **What happens:** `Ok(())` then `Err("title required")` — input validation is the data layer's first line of defense in the capstone design.


## Objectives

- Design a service in layers: **config → store → HTTP** (Day 47).
- Parse a typed `Config` with `clap`, environment fallbacks, and defaults.
- Model the domain (`Task`) and a typed `StoreError` once, so the HTTP layer can
  map errors instead of string-matching.
- Keep SQL in one place: a `Store` with `connect`, `migrate`, `create`, `list`,
  `get`, `complete`, `delete`, and `count`.
- Initialize `tracing` once, before any task or request runs.
- Test the data layer without a server, a port, or a fixture file.

## Pre-read

- The Twelve-Factor App — config: <https://12factor.net/config>
- clap derive tutorial: <https://docs.rs/clap/latest/clap/_derive/_tutorial/index.html>
- sqlx SQLite: <https://docs.rs/sqlx/latest/sqlx/sqlite/index.html>
- `thiserror`: <https://docs.rs/thiserror/latest/thiserror/>
- `tracing-subscriber` `EnvFilter`: <https://docs.rs/tracing-subscriber/latest/tracing_subscriber/filter/struct.EnvFilter.html>

## Why a separate design day?

The final service is small enough to write in one file, but that would hide the
important decisions. This day isolates them:

| Decision | Choice | Why |
|---|---|---|
| Config source | CLI flags + env vars | works locally, in CI, and in a container |
| Database | SQLite via `sqlx` | zero setup, real SQL, async |
| Error boundary | `StoreError` | HTTP maps it once (Day 47) |
| Test strategy | in-memory SQLite | fast, parallel-safe, no cleanup |
| Observability | `tracing` + `EnvFilter` | same filter works in dev and prod |

## Demo

```sh
cargo run --manifest-path day-46-capstone-service-design/Cargo.toml
```

prints the effective configuration, then exercises the store:

```text
--- Configuration ---
bind     = 127.0.0.1:3000
database = tasks.db
log      = info

--- Data layer ---
created  = Task { id: 1, title: "design the service", done: false }
created  = Task { id: 2, title: "build the service", done: false }
count    = 2
completed = Task { id: 1, title: "design the service", done: true }
...
```

The demo uses `Store::in_memory()`, so no file is created. Try the flags:

```sh
cargo run --manifest-path day-46-capstone-service-design/Cargo.toml -- --log debug
cargo run --manifest-path day-46-capstone-service-design/Cargo.toml -- --help
```

## Tasks

### 1. `rename`

Steps: add `pub async fn rename(&self, id: i64, title: &str) -> Result<Task, StoreError>`
that trims the title, rejects an empty one with `EmptyTitle`, updates the row,
and returns the updated task (or `NotFound`).

Acceptance: renaming an existing task changes `title`; renaming a missing id
returns `NotFound`; both tested.

### 2. `list_open`

Steps: add `pub async fn list_open(&self) -> Result<Vec<Task>, StoreError>` with
`WHERE done = 0 ORDER BY id`.

Acceptance: after completing one of two tasks, `list_open()` returns only the
unfinished one; a test covers the empty case.

### 3. Pagination

Steps: add `pub async fn page(&self, limit: i64, offset: i64) -> Result<Vec<Task>, StoreError>`
using `LIMIT ? OFFSET ?`; clamp `limit` to `1..=100` and `offset` to `>= 0`.

Acceptance: three tasks with `limit = 1, offset = 1` returns the second task;
negative values are clamped; both tested.

### 4. File-backed round trip

Steps: add a test that creates a unique temp path, calls `Store::connect`,
`migrate`, inserts a task, drops the store, reconnects, and reads the task back.
Remove the file at the end.

Acceptance: the task survives the reconnect; the test cleans up even on failure
(use a guard or remove at the end).

### 5. Validate the log filter

Steps: add `impl Config { pub fn validate(&self) -> Result<(), String> }` that
rejects an empty `log` and returns a message naming the field; call it in `main`
before `init_tracing`.

Acceptance: `Config { log: String::new(), .. }` fails validation; a test asserts
the message contains `log`.

## Stretch

- Replace `migrate()` with `sqlx::migrate!()` and a `migrations/` directory.
- Add a `Store::transaction` example that inserts a batch atomically.
- Add a `--seed` flag that inserts demo rows on startup.
- Move `Task` into a `domain` module and make `Store` generic over a repository trait.
- Add `tracing::instrument` to every store method and log `rows_affected`.

## Definition of Done checklist

- [ ] `cargo run --manifest-path day-46-capstone-service-design/Cargo.toml` shows config + data-layer output
- [ ] `cargo run --manifest-path day-46-capstone-service-design/Cargo.toml -- --help` works
- [ ] `cargo fmt --check --manifest-path day-46-capstone-service-design/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-46-capstone-service-design/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-46-capstone-service-design/Cargo.toml` all green (8 shipped; more after tasks)
- [ ] Quiz 46 in `quizzes.md` answered (config, store, errors, tracing)

## Resources

- clap: <https://docs.rs/clap/latest/clap/>
- sqlx: <https://github.com/launchbadge/sqlx>
- `thiserror`: <https://docs.rs/thiserror/latest/thiserror/>
- `tracing`: <https://docs.rs/tracing/latest/tracing/>
- The Twelve-Factor App: <https://12factor.net/>
