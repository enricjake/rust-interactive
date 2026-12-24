# Day 35 — Async Rust with Tokio

Phase: Async ecosystem · Book ref: Tokio docs (tutorials: hello-tokio, shared-state, channels) · Time: ~1–2h

## Objectives

- Drive async code with `#[tokio::main]`, `spawn`, `join!`, and `JoinSet`.
- Pass messages with `tokio::sync::mpsc` and enforce deadlines with `timeout`.
- Run a real TCP echo server/client pair on an ephemeral port.

## Pre-read

- Tokio tutorial (async main, spawning, channels, I/O).
- `async`/`await` vs threads: when async wins (many idle connections).

## Demo

```sh
cargo run --manifest-path day-35-async-tokio/Cargo.toml
cargo test --manifest-path day-35-async-tokio/Cargo.toml
```

Predicted output (predict each line *before* running — order is the lesson):

```text
=== Day 35: async Tokio demo ===

spawned async_add(20, 22) = 42
join!(1+2, 10+20) = (3, 30)
concurrent_sum(1..=5) = 15
channel pings: ping-0, ping-1, ping-2
timeout_demo(fast work) = fast, timeout_demo(slow work) = timed-out
tcp echo roundtrip: "hello-tokio"

Demo done. Try `cargo test --manifest-path day-35-async-tokio/Cargo.toml`.
```

Note what is *not* guaranteed: `join!`'s tuple order is positional (first
future first), while spawned tasks may finish in any order — `JoinSet`
results must be collected, not assumed sequential.

## Tasks

1. Concurrent counter — `concurrent_sum` via `JoinSet`.
   - Acceptance: `vec![1,2,3,4]` sums to 10; empty vec sums to 0.
2. Channel pings — `channel_pings(n)` produces `ping-0..ping-{n-1}` in order.
   - Acceptance: test asserts exact vector.
3. Timeout demo — `timeout_demo(work_ms, deadline_ms)` returns `"fast"` / `"timed-out"`.
   - Acceptance: fast/slow cases covered with ≤100ms sleeps.
4. Echo roundtrip — `run_echo_once` binds `127.0.0.1:0`, echoes one message.
   - Acceptance: client reads back exactly what it sent.
5. Predict the interleaving — before running, write (in a comment) which
   of two spawned `async_add` tasks finishes first when the first sleeps
   50 ms and the second 0 ms; then check with `JoinSet` collection order.
   - Acceptance: comment states the prediction and why (sleep ≠ CPU work);
     a test asserts the collected sum regardless of completion order.

## Stretch

- Replace the echo server with a line-based chat relay (broadcast channel).
- Add `tokio::select!` racing two timers.
- Benchmark threads-vs-tasks for 10k sleeps.

## Definition of Done

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` green (≥4 `#[tokio::test]`).
- No test sleeps longer than 100ms.

## Resources

- <https://tokio.rs/tokio/tutorial>
- <https://docs.rs/tokio>
