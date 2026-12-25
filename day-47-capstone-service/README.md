# Day 47 — Capstone 2, Part 2: Production Service

Part III — Capstone · Prerequisite: Day 46 (data layer) and Days 41-43 · Time: ~120 min

> **Part III — Capstone.** You should already know: Day 46 (data layer) and Days 41-43. New words are defined as they appear.
> Try-it boxes run in this page; the full project runs on your machine (commands below).

### Warm-up (runs in this page)

```rust,playground
fn create(tasks: &mut Vec<String>, title: &str) {
    tasks.push(String::from(title));
}

fn main() {
    let mut tasks = Vec::new();
    create(&mut tasks, "first task");
    create(&mut tasks, "second task");
    println!("{} tasks", tasks.len());
}
```
**Predict:** What prints? **What happens:** `2 tasks` — the same create-then-count flow the finished capstone service serves over HTTP, built day by day in this final project.


## Objectives

- Compose the whole ecosystem block in one service: `axum` + `sqlx` + `tracing`
  + `clap`.
- Keep `main.rs` thin: parse config, init tracing, connect the database, serve.
- Expose a small REST API with typed extractors and one error boundary.
- Map domain errors to HTTP status codes and JSON bodies with `IntoResponse`.
- Log every request with method, path, status, and elapsed time.
- Shut down gracefully on Ctrl-C.
- Test the router in-process with `tower::ServiceExt::oneshot` (no port, no sleep).

## Pre-read

- axum routing/extractors/state: <https://docs.rs/axum/latest/axum/>
- axum graceful shutdown: <https://docs.rs/axum/latest/axum/serve/struct.Serve.html>
- sqlx `SqlitePool`: <https://docs.rs/sqlx/latest/sqlx/struct.Pool.html>
- `tower::ServiceExt::oneshot`: <https://docs.rs/tower/latest/tower/trait.ServiceExt.html#method.oneshot>
- HTTP status codes: <https://developer.mozilla.org/en-US/docs/Web/HTTP/Status>

## Architecture

```text
main.rs        parse Config -> init tracing -> Store::connect -> axum::serve
lib.rs         app(state) -> Router; handlers; request-log middleware
config.rs      clap flags + env fallbacks
store.rs       SQLite pool, schema, CRUD, StoreError
error.rs       ApiError: StoreError -> status + JSON body
tests/api.rs   in-process router tests with oneshot
```

The layering is the point: the store has no HTTP types, and the HTTP layer has no
SQL. You can replace either side without rewriting the other.

## Demo

Start the service with a temporary database:

```sh
cargo run --manifest-path day-47-capstone-service/Cargo.toml -- \
  --database /tmp/day47-tasks.db --bind 127.0.0.1:3000 --log info
```

Then in another terminal:

```sh
curl -s localhost:3000/health
# ok

curl -s -X POST localhost:3000/tasks \
  -H 'content-type: application/json' \
  -d '{"title":"ship the capstone"}'
# {"id":1,"title":"ship the capstone","done":false}

curl -s localhost:3000/tasks
# [{"id":1,"title":"ship the capstone","done":false}]

curl -s -X POST localhost:3000/tasks/1/complete
# {"id":1,"title":"ship the capstone","done":true}

curl -s -X DELETE localhost:3000/tasks/1 -o /dev/null -w '%{http_code}\n'
# 204
```

Every request logs a line such as:

```text
INFO request method=GET path=/tasks status=200 elapsed_ms=0
```

Ctrl-C prints `shutdown signal received` and exits cleanly.

## Endpoints

| Method | Path | Success | Errors |
|---|---|---|---|
| GET | `/health` | `200 ok` | — |
| GET | `/tasks` | `200 [Task]` | `500` |
| POST | `/tasks` | `201 Task` | `400` empty title, `500` duplicate |
| GET | `/tasks/{id}` | `200 Task` | `404` |
| POST | `/tasks/{id}/complete` | `200 Task` | `404` |
| DELETE | `/tasks/{id}` | `204` | `404` |

## Tasks

### 1. `PUT /tasks/{id}`

Steps: add `UpdateTask { title: String }` and a handler that calls `Store::rename`
(from Day 46, task 1). Return `200` with the updated task.

Acceptance: updating an existing task returns the new title; updating a missing id
returns `404`; both tested with `oneshot`.

### 2. Pagination

Steps: add `#[derive(Deserialize)] struct Page { limit: Option<i64>, offset: Option<i64> }`
to `GET /tasks`; default `limit = 10`, `offset = 0`; clamp `limit` to `1..=100`
and `offset` to `>= 0`.

Acceptance: `GET /tasks?limit=1&offset=1` returns the second task; a test covers
the defaults and the clamp.

### 3. Request id

Steps: extend `log_request` to read `x-request-id` or generate one with an
`AtomicU64`; add it to the response headers and include it in the log line.

Acceptance: every response has `x-request-id`; two requests get different ids;
both tested.

### 4. Database-backed health check

Steps: add `Store::ping()` (`SELECT 1`) and make `/health` return
`200 {"status":"ok","database":"ok"}` or `503` when the ping fails.

Acceptance: the healthy case returns `200`; a test asserts the JSON body. (The
failure path is hard to force with an in-memory pool; document how you would test
it with a closed pool.)

### 5. Graceful shutdown test

Steps: extract `serve(listener, router, shutdown_future)` into `lib.rs`; in a test,
bind `127.0.0.1:0`, spawn the server with a `tokio::sync::oneshot` shutdown
channel, send one request with a client, trigger shutdown, and assert the task
finishes within a timeout.

Acceptance: the test passes without a fixed port and without an unconditional
sleep; the timeout is the only bound.

## Stretch

- Add `tower-http`'s `TraceLayer` and compare it with the hand-written middleware.
- Add CORS with an explicit allow-list and explain why `*` is unsafe with credentials.
- Add a `PUT /tasks/{id}/reopen` endpoint and a `done = 0` update.
- Add `sqlx::migrate!()` and a `migrations/` directory; run the service twice.
- Add a `Dockerfile` (multi-stage build) and a `docker-compose.yml` with a volume.
- Add `cargo llvm-cov` and record the coverage of `store.rs` and `error.rs`.
- Replace the `Store` with a `trait Repository` and inject an in-memory fake in tests.

## Definition of Done checklist

- [ ] `cargo run --manifest-path day-47-capstone-service/Cargo.toml -- --database /tmp/day47.db` serves the API
- [ ] the `curl` sequence above works, including `204` on delete
- [ ] Ctrl-C triggers `shutdown signal received`
- [ ] `cargo fmt --check --manifest-path day-47-capstone-service/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-47-capstone-service/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-47-capstone-service/Cargo.toml` all green (11 shipped; more after tasks)
- [ ] Quiz 47 in `quizzes.md` answered (layering, error mapping, oneshot, shutdown)

## Resources

- axum: <https://docs.rs/axum/latest/axum/>
- axum examples: <https://github.com/tokio-rs/axum/tree/main/examples>
- sqlx: <https://github.com/launchbadge/sqlx>
- `tracing`: <https://docs.rs/tracing/latest/tracing/>
- clap: <https://docs.rs/clap/latest/clap/>
- `tower::ServiceExt`: <https://docs.rs/tower/latest/tower/trait.ServiceExt.html>
