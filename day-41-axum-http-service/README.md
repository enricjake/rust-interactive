# Day 41 — HTTP Services with `axum`

Part II — Beyond the Book · Prerequisite: Day 37 (async with Tokio) and Day 36 (serde) · Time: ~100 min

> **Part II — Beyond the Book.** You should already know: Day 37 (async with Tokio) and Day 36 (serde). New words are defined as they appear.
> Try-it boxes run in this page; the full project runs on your machine (commands below).

### Warm-up (runs in this page)

```rust,playground
fn route(method: &str, path: &str) -> &'static str {
    match (method, path) {
        ("GET", "/health") => "200 OK",
        ("POST", "/tasks") => "201 Created",
        _ => "404 Not Found",
    }
}

fn main() {
    println!("{}", route("GET", "/health"));
    println!("{}", route("POST", "/tasks"));
    println!("{}", route("GET", "/nope"));
}
```
**Predict:** Which route 404s? **What happens:** `/nope` — a router is just a match on (method, path). The lesson wires this same table into axum on your machine.


## Objectives

- Build a `Router` with path params (`/items/{id}`) and per-method handlers.
- Share state with `State<AppState>` and `Arc<RwLock<..>>`.
- Extract typed input with `Path`, `Json`, and `Query`; reject bad input with 400.
- Map one `ApiError` enum to status codes and JSON bodies with `IntoResponse`.
- Add request logging with `middleware::from_fn`.
- Serve with graceful shutdown (`axum::serve(...).with_graceful_shutdown(...)`).
- Test handlers in-process with `tower::ServiceExt::oneshot` (no port, no sleep).

## Pre-read

- axum docs — routing, extractors, state, middleware: <https://docs.rs/axum/latest/axum/>
- axum examples: <https://github.com/tokio-rs/axum/tree/main/examples>
- `tower::ServiceExt`: <https://docs.rs/tower/latest/tower/trait.ServiceExt.html>
- HTTP status codes: <https://developer.mozilla.org/en-US/docs/Web/HTTP/Status>

## Demo

`cargo run --manifest-path day-41-axum-http-service/Cargo.toml` (no flags) runs the
store directly and prints the route table — no port is opened.

`cargo run --manifest-path day-41-axum-http-service/Cargo.toml -- --serve` listens
on `127.0.0.1:3000`:

```sh
curl -s localhost:3000/health
curl -s -X POST localhost:3000/items -H 'content-type: application/json' \
  -d '{"name":"bolt","quantity":10}'
curl -s localhost:3000/items
curl -s -X DELETE localhost:3000/items/1 -o /dev/null -w '%{http_code}\n'
```

Every request is logged as `METHOD /path -> status (N ms)`; Ctrl-C triggers
`shutdown signal received` and the server exits cleanly.

## Tasks

### 1. `PUT /items/{id}`

Steps: add `UpdateItem { name: Option<String>, quantity: Option<u32> }` and an
`update` handler that merges the fields, returns `200` with the updated item, or
`404` for an unknown id.

Acceptance: updating only `quantity` keeps the old name; updating an unknown id
returns `404`; both tested with `oneshot`.

### 2. Pagination with `Query`

Steps: add `#[derive(Deserialize)] struct Page { limit: Option<usize>, offset: Option<usize> }`
and apply it to `GET /items`; default `limit = 10`, `offset = 0`; clamp `limit` to 100.

Acceptance: `GET /items?limit=1&offset=1` returns the second item only; a test
covers the defaults and the clamp.

### 3. Request id middleware

Steps: extend `log_request` to read `x-request-id` or generate one (a counter is
fine); add it to the response headers and include it in the log line.

Acceptance: every response has `x-request-id`; a test asserts the header exists
and that two requests get different ids.

### 4. Validate quantity

Steps: reject `quantity > 1_000` with `400` and a message naming the field; add a
`BadRequest` path in the test.

Acceptance: `POST /items` with `quantity: 5000` returns `400`; the body contains
`quantity`; a valid request still returns `201`.

### 5. Graceful shutdown test

Steps: extract `serve(listener, router, shutdown_future)` into a function; in a
test, bind an ephemeral port (`127.0.0.1:0`), spawn the server with a oneshot
shutdown channel, send a request with `reqwest` (or `hyper` client), then trigger
shutdown and assert the task completes.

Acceptance: the test passes without a fixed port and without sleeping longer than
a `timeout`.

## Stretch

- Add `tower-http`'s `TraceLayer` and compare it with the hand-written middleware.
- Add CORS with `tower_http::cors::CorsLayer` and explain why `*` is unsafe with credentials.
- Move the store behind a `trait Repository` and inject an in-memory and a SQLite
  implementation (Day 42 does the SQLite half).
- Add OpenAPI with `utoipa` and serve `/docs`.

## Definition of Done checklist

- [ ] `cargo run --manifest-path day-41-axum-http-service/Cargo.toml` prints the demo and route table
- [ ] `cargo run --manifest-path day-41-axum-http-service/Cargo.toml -- --serve` answers the curl commands
- [ ] `cargo fmt --check --manifest-path day-41-axum-http-service/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-41-axum-http-service/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-41-axum-http-service/Cargo.toml` all green (≥ 8 tests after tasks)
- [ ] Quiz 43 in `quizzes.md` answered (extractors, state, `IntoResponse`, `oneshot`)

## Resources

- axum: <https://docs.rs/axum/latest/axum/>
- axum examples: <https://github.com/tokio-rs/axum/tree/main/examples>
- `tower::ServiceExt::oneshot`: <https://docs.rs/tower/latest/tower/trait.ServiceExt.html#method.oneshot>
- `http-body-util`: <https://docs.rs/http-body-util/latest/http_body_util/>
- `tower-http`: <https://docs.rs/tower-http/latest/tower_http/>
