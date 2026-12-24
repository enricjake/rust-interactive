# Day 34 — Multithreaded Web Server (ThreadPool)

Phase: Capstone warm-up (Concurrency) · Book ref: The Rust Book Ch 20.3 + graceful shutdown survey · Time: ~1–2h

## Objectives

- Build a fixed-size `ThreadPool` over `mpsc` + `Box<dyn FnOnce + Send>`.
- Share the `Receiver` via `Arc<Mutex<..>>` and join workers in `Drop`.
- Serve TCP with the pool so `/sleep` blocks one worker, not the server.

## Pre-read

- Book Ch 20.3 (multithreaded server, graceful shutdown).
- `std::sync::{mpsc, Arc, Mutex}`, `Drop` semantics.

## Demo

```sh
cargo run --manifest-path day-34-web-server-multithread/Cargo.toml
cargo run --manifest-path day-34-web-server-multithread/Cargo.toml -- --serve
curl http://127.0.0.1:7879/ & curl http://127.0.0.1:7879/sleep & wait
```

Demo runs 8 jobs on 4 workers and exits; `--serve` binds `127.0.0.1:7879`.

## Tasks

1. Job type — `type Job = Box<dyn FnOnce() + Send + 'static>`.
   - Acceptance: `execute` accepts any `FnOnce() + Send + 'static` closure.
2. Pool construction — `ThreadPool::new/build(size)` spawns `size` workers sharing one receiver.
   - Acceptance: `worker_count()` matches; `build(0)` errors.
3. Worker loop — lock → `recv()` → run job; break on disconnect.
   - Acceptance: mutex is held only for `recv`, never while running jobs.
4. Graceful `Drop` — drop sender, then join every thread.
   - Acceptance: queued jobs finish before `drop` returns (see test).
5. Pool-backed server — accept loop + `pool.execute(|| handle_connection(..))`.
   - Acceptance: concurrent `/sleep` curls overlap instead of serializing.

## Stretch

- Add a bounded queue (e.g. `sync_channel`) with backpressure.
- Name threads via `thread::Builder` for easier debugging.
- Track in-flight jobs with an `AtomicUsize` gauge.

## Definition of Done

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` green (≥5 tests).
- `cargo run` terminates after 8 jobs; `--serve` serves on 7879.

## Resources

- The Rust Book Ch 20.3
- `std::thread`, `std::sync::mpsc` docs
