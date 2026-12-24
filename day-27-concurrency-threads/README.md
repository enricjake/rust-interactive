# Day 27 — Concurrency with Threads

Phase: Fearless Concurrency · Book Ch. 16.1–16.2 · ~60 min

## Objectives

- Spawn threads with `thread::spawn` and join them via `JoinHandle`.
- Move ownership into threads with `move` closures.
- Borrow stack data with scoped threads (`thread::scope`).
- Pass messages with `mpsc` channels (single and multiple producers).
- Build a channel-driven parallel-sum worker pool.

## Pre-read

- The Rust Book Ch. 16.1 (threads) and 16.2 (message passing).
- `std::thread`, `std::sync::mpsc` docs.

## Demo

```sh
cargo run --manifest-path day-27-concurrency-threads/Cargo.toml
```

Shows spawn/join squaring, scoped-thread tripling, single-producer messages,
multi-producer fan-in, and a 4-worker parallel sum of `1..=12`.

## Tasks

1. Spawn + join
   - Steps: implement `task_spawn_and_join` squaring via `thread::spawn`; collect `JoinHandle`s; `join()` and sort.
   - Acceptance: `cargo test --manifest-path day-27-concurrency-threads/Cargo.toml spawn_and_join_squares` passes.
2. `move` closures
   - Steps: move each value into its thread; confirm borrow checker requires `'static`.
   - Acceptance: `cargo clippy --manifest-path day-27-concurrency-threads/Cargo.toml --all-targets -- -D warnings` clean.
3. Scoped threads
   - Steps: implement `task_scoped_borrow` tripling two halves inside `thread::scope`.
   - Acceptance: `cargo test --manifest-path day-27-concurrency-threads/Cargo.toml` passes (no `Arc` needed).
4. Single-producer channel
   - Steps: send `transform_message` output over `mpsc::channel`; collect via `rx.iter()`.
   - Acceptance: demo prints `HELLO`, `FROM`, `THE THREAD`.
5. Multiple producers
   - Steps: clone `Sender` per producer; drop the original; sort collected output.
   - Acceptance: `cargo run --manifest-path day-27-concurrency-threads/Cargo.toml` shows 3 producers.
6. Channel-driven parallel sum
   - Steps: split work with `split_workload`; workers send partials; main merges with `merge_sums`.
   - Acceptance: `parallel_sum_matches_sequential` test passes; demo prints `78`.

## Stretch

- Bound the worker pool with a fixed thread count and chunk queue.
- Return `Result` from workers and propagate the first error.
- Benchmark 1 vs 4 vs 8 workers on 1M elements.

## Definition of Done

- `cargo fmt --check --manifest-path day-27-concurrency-threads/Cargo.toml` clean.
- `cargo clippy --manifest-path day-27-concurrency-threads/Cargo.toml --all-targets -- -D warnings` zero warnings.
- `cargo test --manifest-path day-27-concurrency-threads/Cargo.toml` all green (8 tests).
- `cargo run --manifest-path day-27-concurrency-threads/Cargo.toml` prints all six task demos.

## Resources

- The Rust Book Ch. 16.1–16.2.
- `std::thread`, `std::sync::mpsc` std docs.
