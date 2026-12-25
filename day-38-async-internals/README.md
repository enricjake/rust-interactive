# Day 38 — Async Internals: `Future`, `Pin`, `Stream`

Part II — Beyond the Book · Prerequisite: Day 37 (async with Tokio) · Time: ~90 min

> **Part II — Beyond the Book.** You should already know: Day 37 (async with Tokio). New words are defined as they appear.
> Try-it boxes run in this page; the full project runs on your machine (commands below).

### Warm-up (runs in this page)

```rust,playground
enum Poll {
    Ready(u32),
    Pending,
}

fn poll(counter: &mut u32) -> Poll {
    *counter += 1;
    if *counter >= 3 {
        Poll::Ready(42)
    } else {
        Poll::Pending
    }
}

fn main() {
    let mut polls = 0;
    loop {
        match poll(&mut polls) {
            Poll::Ready(v) => {
                println!("got {v} after {polls} polls");
                break;
            }
            Poll::Pending => {}
        }
    }
}
```
**Predict:** How many polls happen? **What happens:** `got 42 after 3 polls` — this is the exact shape of async: poll until Ready. The lesson goes inside Tokio's real executor.


## Objectives

- Implement `Future` by hand (`poll(self: Pin<&mut Self>, cx) -> Poll<T>`).
- Explain why `Pin` exists and when a type is `Unpin`.
- Wake a task with `cx.waker()` and describe what a real reactor does instead.
- Implement and consume a `Stream` (`poll_next` / `StreamExt`).
- Use `tokio::join!`, `tokio::spawn`, and `tokio::select!` correctly.
- State why `async fn` in traits is not dyn-compatible and what to do instead.

## Pre-read

- Rust Async Book — `Future` and `Pin`: <https://rust-lang.github.io/async-book/02_execution/02_future.html>
- Rust Async Book — `Stream`: <https://rust-lang.github.io/async-book/05_streams/01_chapter.html>
- `std::future::Future`: <https://doc.rust-lang.org/std/future/trait.Future.html>
- `std::pin::Pin`: <https://doc.rust-lang.org/std/pin/struct.Pin.html>
- Tokio tutorial — select: <https://tokio.rs/tokio/tutorial/select>

## Demo

`cargo run --manifest-path day-38-async-internals/Cargo.toml` prints:

1. `--- Hand-written Future ---`: `Countdown { remaining: 3 }` polls three times, then `liftoff`.
2. `--- YieldNow ---`: one cooperative yield.
3. `--- async fn in a trait ---`: `item-7` after a 5 ms sleep.
4. `--- join / spawn ---`: `join = (1, 2)`, `spawn = 42`.
5. `--- select ---`: the 10 ms timer beats the 50 ms timer.
6. `--- Stream ---`: `[2,4,6,8,10]` from a lazy iterator.
7. `--- Pin ---`: a `Pin<Box<dyn Future>>` awaited to `42`.

## Tasks

### 1. A `Ready<T>` future

Steps: implement `struct Ready<T>(Option<T>)` with `Future<Output = T>` that takes
the value on the first poll and returns `Poll::Ready`; document that polling again
is a logic error.

Acceptance: `Ready::new(5).await == 5`; a test builds a `Context` with
`futures::task::noop_waker()` and asserts the first `poll` is `Poll::Ready(5)`.

### 2. Manual `Stream`

Steps: implement `struct CountdownStream { next: u32 }` with
`impl Stream for CountdownStream { type Item = u32; fn poll_next(...) }`
that yields `next`, `next-1`, …, `1`, then `None`. Consume it with `StreamExt::collect`.

Acceptance: `CountdownStream { next: 3 }.collect::<Vec<_>>().await == vec![3,2,1]`;
a test covers the empty case (`next: 0`).

### 3. Biased `select!`

Steps: add `biased;` as the first line inside a `select!` with two ready branches
and explain which one wins and why.

Acceptance: the first branch always wins; the comment states that `select!` is
random by default to avoid starvation.

### 4. `JoinSet`

Steps: spawn five tasks into a `tokio::task::JoinSet<u32>`, each returning
`id * 10`; collect results into a sorted `Vec` and assert it.

Acceptance: the sorted output is `[10, 20, 30, 40, 50]`; a test passes.

### 5. Cancellation safety

Steps: wrap a `tokio::time::sleep` in a `select!` that also has a short timeout;
drop the sleep branch. Explain in a comment why `sleep` is cancel-safe and why
`File::read` (or a partially consumed `Stream`) is not.

Acceptance: the demo prints `timeout` and the comment names one non-cancel-safe
operation and the state it can lose.

## Stretch

- Write a future that wraps `tokio::time::Sleep` and logs each poll.
- Implement `Stream` for `CountdownStream` using `futures::stream::unfold` instead.
- Read the `Pin` projection docs (`pin-project-lite`) and project a struct with two fields.
- Build a 20-line executor on top of `futures::executor::block_on` and run `Countdown` on it.

## Definition of Done checklist

- [ ] `cargo run --manifest-path day-38-async-internals/Cargo.toml` shows all seven sections
- [ ] `cargo fmt --check --manifest-path day-38-async-internals/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-38-async-internals/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-38-async-internals/Cargo.toml` all green (≥ 9 tests after tasks)
- [ ] Quiz 36 in `quizzes.md` answered (`Future`, `Pin`, `Waker`, `Stream`, `select!`)

## Resources

- Async Book: <https://rust-lang.github.io/async-book/>
- `Future`: <https://doc.rust-lang.org/std/future/trait.Future.html>
- `Pin`: <https://doc.rust-lang.org/std/pin/index.html>
- Tokio tutorial: <https://tokio.rs/tokio/tutorial>
- `futures` crate: <https://docs.rs/futures/latest/futures/>
- `pin-project-lite`: <https://docs.rs/pin-project-lite/latest/pin_project_lite/>
