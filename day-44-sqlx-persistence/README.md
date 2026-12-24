# Day 44 — Persistence with `sqlx` + SQLite

Phase: Production ecosystem · Time: ~100 min

## Objectives

- Connect an async SQLite pool with `SqlitePoolOptions` / `SqliteConnectOptions`.
- Map rows to structs with `#[derive(FromRow)]` and `query_as`.
- Insert with `RETURNING`, update/delete with `rows_affected()`.
- Wrap multi-row writes in a transaction (`pool.begin()` → `commit` / rollback on `?`).
- Use `query_scalar` for counts and explain why `sqlite::memory:` needs `max_connections(1)`.
- Know when to reach for compile-time checked queries (`query!` + `DATABASE_URL`).

## Pre-read

- sqlx README: <https://github.com/launchbadge/sqlx>
- sqlx SQLite: <https://docs.rs/sqlx/latest/sqlx/sqlite/index.html>
- SQLite `RETURNING`: <https://www.sqlite.org/lang_returning.html>
- SQLite transactions: <https://www.sqlite.org/lang_transaction.html>
- `FromRow`: <https://docs.rs/sqlx/latest/sqlx/trait.FromRow.html>

## Demo

`cargo run --manifest-path day-44-sqlx-persistence/Cargo.toml` creates a temporary
database file, then prints:

1. `--- Insert ---`: two `Task` rows with `done: false`.
2. `--- Transaction (all or nothing) ---`: two rows committed, then a duplicate
   title fails with `UNIQUE constraint failed` and the whole batch rolls back.
3. `--- Update ---`: `complete 1 = true`, `complete 99 = false`, `done count = 1`.
4. `--- List ---`: four rows in id order.
5. `--- Delete ---`: one row removed, one miss reported, three rows remain.

The temp database is deleted at the end, so the demo is repeatable.

## Tasks

### 1. `get_task`

Steps: add `async fn get_task(pool: &SqlitePool, id: i64) -> Result<Option<Task>, sqlx::Error>`
using `query_as(...).fetch_optional(pool)`.

Acceptance: an existing id returns `Some(task)`, a missing id returns `None`;
both tested.

### 2. Filter by status

Steps: add `async fn list_by_status(pool: &SqlitePool, done: bool) -> Result<Vec<Task>, sqlx::Error>`
with `WHERE done = ?`; bind a `bool`.

Acceptance: after completing one of two tasks, `list_by_status(true)` has one row
and `list_by_status(false)` has one row; a test asserts both.

### 3. A real migration

Steps: enable the `migrate` feature, create `migrations/0001_create_tasks.sql`
with the `CREATE TABLE`, and replace `init()` with `sqlx::migrate!().run(pool)`.

Acceptance: a fresh database is created by the migration; running it twice is a
no-op; `cargo test` still passes.

### 4. `updated_at`

Steps: add `updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP` to the schema and
`Task`; update it in `complete_task`; add a test that the value changes.

Acceptance: the column is populated on insert and changes after `complete_task`;
the test compares the two strings (they may be equal within the same second —
sleep 1 s or use `strftime('%Y-%m-%dT%H:%M:%fZ','now')`).

### 5. Compile-time checked query

Steps: set `DATABASE_URL=sqlite:///tmp/day43-checked.db`, create the table, and
rewrite one query with `sqlx::query_as!(Task, "SELECT ...")`. Run `cargo check`
with the env var set.

Acceptance: the macro compiles only when `DATABASE_URL` points at the schema;
without it, the build fails with a clear message. Document the `.sqlx` offline
mode (`cargo sqlx prepare`) in a comment.

## Stretch

- Swap SQLite for Postgres (`features = ["postgres"]`, a `DATABASE_URL`) and list
  the three code changes required.
- Add a `deleted_at` soft-delete column and filter every query.
- Add an index on `(done, id)` and run `EXPLAIN QUERY PLAN` before/after.
- Add `sqlx::query!` to CI with `SQLX_OFFLINE=true` and a checked-in `.sqlx/` dir.

## Definition of Done checklist

- [ ] `cargo run --manifest-path day-44-sqlx-persistence/Cargo.toml` shows all five sections
- [ ] `cargo fmt --check --manifest-path day-44-sqlx-persistence/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-44-sqlx-persistence/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-44-sqlx-persistence/Cargo.toml` all green (≥ 9 tests after tasks)
- [ ] Quiz 44 in `quizzes.md` answered (pools, `FromRow`, transactions, `rows_affected`)

## Resources

- sqlx GitHub: <https://github.com/launchbadge/sqlx>
- sqlx SQLite docs: <https://docs.rs/sqlx/latest/sqlx/sqlite/index.html>
- SQLite docs: <https://www.sqlite.org/docs.html>
- `cargo sqlx` CLI: <https://crates.io/crates/sqlx-cli>
- Offline mode: <https://docs.rs/sqlx/latest/sqlx/macro.query.html#offline-mode-requires-the-offline-feature>
