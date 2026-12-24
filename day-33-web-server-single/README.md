# Day 33 — Single-Threaded Web Server

Phase: Capstone warm-up (Networking) · Book ref: The Rust Book Ch 20.1–20.2 · Time: ~1–2h

## Objectives

- Bind a `TcpListener` and serve HTTP/1.1 by hand with stdlib only.
- Parse the request line (`METHOD PATH VERSION`) without panicking.
- Route `/` and `/sleep`, serve 200/404, and feel the blocking problem.

## Pre-read

- Book Ch 20.1 (single-threaded server) + Ch 20.2 (slow request demo).
- `std::net::{TcpListener, TcpStream}`, `std::io::BufReader::read_line`.

## Demo

```sh
cargo run --manifest-path day-33-web-server-single/Cargo.toml
cargo run --manifest-path day-33-web-server-single/Cargo.toml -- --serve
curl http://127.0.0.1:7878/
curl http://127.0.0.1:7878/sleep
```

Plain `cargo run` prints parser demos and exits; `--serve` blocks on `127.0.0.1:7878`.

## Tasks

1. Request-line parser — implement `parse_request_line`.
   - Acceptance: `cargo test` parser cases pass; malformed input yields `None`, never panic.
2. Router — implement `route_status` (`/` and `/sleep` → 200, else 404).
   - Acceptance: unit tests assert all three mappings.
3. Response builder — implement `build_response` with `Content-Length`.
   - Acceptance: response starts with `HTTP/1.1 <code>`, ends with body.
4. Static files — `ensure_static_files` creates `./static/hello.html` + `404.html` if missing.
   - Acceptance: deleting `./static` then running recreates it.
5. Blocking demo — `/sleep` sleeps 2s on the single thread.
   - Acceptance: two concurrent `curl /sleep` calls serialize (≈4s total).

## Stretch

- Return 400 for malformed request lines (already scaffolded via `__bad_request__`).
- Add a `/json` route serving `application/json`.
- Log peer address + request line per connection.

## Definition of Done

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` all green.
- `cargo run` terminates; `cargo run -- --serve` serves `/` (200) and `/nope` (404).

## Resources

- The Rust Book Ch 20.1–20.2
- `std::net` docs
