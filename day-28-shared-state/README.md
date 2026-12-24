# Day 28 — Shared-State Concurrency

Phase: Fearless Concurrency · Book Ch. 16.3–16.4 · ~60 min

## Objectives

- Share a counter across 10 threads with `Arc<Mutex<usize>>`.
- Serve read-heavy data with `RwLock` (parallel readers, exclusive writer).
- Count lock-free with `AtomicUsize`.
- Explain `Send` vs `Sync` with compile-time assertions.
- Apply deadlock-avoidance rules (lock ordering, short critical sections).

## Pre-read

- The Rust Book Ch. 16.3 (shared-state) and 16.4 (`Send`/`Sync`).
- `std::sync::{Arc, Mutex, RwLock}`, `std::sync::atomic` docs.

## Demo

```sh
cargo run --manifest-path day-28-shared-state/Cargo.toml
```

Runs the 10×100 mutex counter, the `RwLock` reader/writer race, the atomic
counter, and an ordered-lock transfer.

## Tasks

1. `Arc<Mutex>` counter
   - Steps: implement `arc_mutex_counter`; keep critical section to one `+= 1`; handle poisoning via `into_inner`.
   - Acceptance: `cargo test --manifest-path day-28-shared-state/Cargo.toml arc_mutex_small_count_is_exact` passes.
2. `RwLock` read-heavy store
   - Steps: implement `Config::publish` (write) and `snapshot` (read); race 6 readers against 1 writer.
   - Acceptance: `rwlock_snapshot_and_publish` passes.
3. Atomics
   - Steps: implement `atomic_counter` with `fetch_add` / `load` (`Ordering::SeqCst`).
   - Acceptance: `atomic_small_count_is_exact` passes.
4. `Send`/`Sync`
   - Steps: read the TASK 4 comments; verify `assert_send_sync` lines compile for `Mutex<usize>`, `AtomicUsize`, `Config`.
   - Acceptance: `cargo clippy --manifest-path day-28-shared-state/Cargo.toml --all-targets -- -D warnings` clean.
5. Deadlock avoidance
   - Steps: use `canonical_order` / `is_lock_ordered`; implement `ordered_transfer` locking by address order.
   - Acceptance: `ordered_transfer_conserves_total` passes (70, 80).

## Stretch

- Swap `SeqCst` for `Relaxed`/`AcqRel` and document why it is (un)sound here.
- Add a two-lock transfer test hammering both directions from 8 threads.
- Replace the `expect` paths in `ordered_transfer` with poisoning recovery.

## Definition of Done

- `cargo fmt --check --manifest-path day-28-shared-state/Cargo.toml` clean.
- `cargo clippy --manifest-path day-28-shared-state/Cargo.toml --all-targets -- -D warnings` zero warnings.
- `cargo test --manifest-path day-28-shared-state/Cargo.toml` all green (8 tests).
- `cargo run --manifest-path day-28-shared-state/Cargo.toml` prints counter = 1000 and atomic = 1000.

## Resources

- The Rust Book Ch. 16.3–16.4.
- `std::sync` and `std::sync::atomic` std docs.
