# Day 39 — Async Patterns: Channels, Shutdown, Supervision

Part II — Beyond the Book · Prerequisite: Day 37 (async with Tokio) · Time: ~90 min

> **Part II — Beyond the Book.** You should already know: Day 37 (async with Tokio). New words are defined as they appear.
> Try-it boxes run in this page; the full project runs on your machine (commands below).

### Warm-up (runs in this page)
```rust,playground
use std::sync::mpsc;
fn main() {
    let (tx, rx) = mpsc::channel();
    let handle = std::thread::spawn(move || {
        tx.send(10).unwrap();
        tx.send(20).unwrap();
    });
    let mut sum = 0;
    for v in rx { sum += v; }
    handle.join().unwrap();
    println!("{sum}");
}
```
**Predict:** What number prints? **What happens:** `30` — the main thread receives both values, then joins the worker so nothing is left running.

## Objectives

- Apply backpressure with a bounded `tokio::sync::mpsc` channel.
- Fan out events with `broadcast` and stop workers with `watch`.
- Bound concurrency with `Semaphore` instead of spawning unbounded tasks.
- Supervise a task group with `JoinSet` and propagate panics.
- Keep CPU-bound work off the runtime with `spawn_blocking`.
- Retry transient failures with a bounded attempt count.

## Pre-read

- Tokio tutorial — channels: <https://tokio.rs/tokio/tutorial/channels>
- Tokio tutorial — select: <https://tokio.rs/tokio/tutorial/select>
- `tokio::sync`: <https://docs.rs/tokio/latest/tokio/sync/index.html>
- `JoinSet`: <https://docs.rs/tokio/latest/tokio/task/struct.JoinSet.html>
- `spawn_blocking`: <https://docs.rs/tokio/latest/tokio/task/fn.spawn_blocking.html>

## Demo

`cargo run --manifest-path day-39-async-patterns/Cargo.toml` prints:

1. `--- mpsc + backpressure ---`: `sent 0..4` interleaved with a bounded channel,
   then `received = [0,1,2,3,4]`.
2. `--- broadcast ---`: two subscribers both receive `deploy`.
3. `--- watch shutdown ---`: two workers tick, receive `true`, and stop.
4. `--- Semaphore ---`: six tasks complete with `peak concurrency = 2`.
5. `--- JoinSet ---`: `values = [10,20,30,40,50]`.
6. `--- spawn_blocking ---`: `sum = 4999950000`.
7. `--- retry ---`: `Ok(3) after 3 attempts`.

## Tasks

### 1. Measure backpressure

Steps: change the channel capacity from `2` to `1` and then to `100`; add an
`Instant` around the producer and print the elapsed time for each.

Acceptance: capacity `1` is slower than `100` on this workload; the demo prints
both timings and a one-line explanation of why.

### 2. `watch` with a counter

Steps: change the shutdown channel to `watch::channel(0_u32)`; a supervisor sends
`1`, `2`, `3`; workers print each value and stop at `3`.

Acceptance: workers print `1`, `2`, `3` in order and then exit; a test asserts the
final value is `3`.

### 3. `acquire_many`

Steps: use `Semaphore::new(4)` and `acquire_many(2)` per task; run four tasks and
assert the peak is `2` (two tasks at a time).

Acceptance: the test asserts `peak == 2`; the demo prints the permit count.

### 4. Fail-fast `JoinSet`

Steps: spawn three tasks; one returns `Err("boom")`; on the first `Err`, call
`set.abort_all()` and drain the set.

Acceptance: the function returns `Err("boom")` and no task keeps running; a test
asserts the error and that `join_next` eventually returns `None`.

### 5. Exponential backoff

Steps: replace the fixed 5 ms retry sleep with `5 * 2^(attempt-1)` ms, capped at
100 ms; print each delay.

Acceptance: the demo prints `5 ms`, `10 ms`, `20 ms` for three failures; a test
asserts the sequence using a collected `Vec<Duration>`.

## Stretch

- Replace `retry` with the `backoff` or `tokio-retry` crate and compare the API.
- Add a `CancellationToken` (`tokio-util`) and cancel a tree of tasks.
- Implement a worker pool with `mpsc` + `Semaphore` and compare it with `JoinSet`.
- Read `tokio::sync::Mutex` vs `std::sync::Mutex` and explain when each is correct.

## Definition of Done checklist

- [ ] `cargo run --manifest-path day-39-async-patterns/Cargo.toml` shows all seven sections
- [ ] `cargo fmt --check --manifest-path day-39-async-patterns/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-39-async-patterns/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-39-async-patterns/Cargo.toml` all green (≥ 10 tests after tasks)
- [ ] Quiz 37 in `quizzes.md` answered (mpsc/broadcast/watch, Semaphore, JoinSet)

## Resources

- Tokio tutorial: <https://tokio.rs/tokio/tutorial>
- `tokio::sync::mpsc`: <https://docs.rs/tokio/latest/tokio/sync/mpsc/index.html>
- `tokio::sync::broadcast`: <https://docs.rs/tokio/latest/tokio/sync/broadcast/index.html>
- `tokio::sync::watch`: <https://docs.rs/tokio/latest/tokio/sync/watch/index.html>
- `Semaphore`: <https://docs.rs/tokio/latest/tokio/sync/struct.Semaphore.html>
- `JoinSet`: <https://docs.rs/tokio/latest/tokio/task/struct.JoinSet.html>
