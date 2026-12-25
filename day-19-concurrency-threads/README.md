# Day 19 — Threads (Book Ch 16.1–16.2)

By the end, you can run code on another thread, wait for it with `join`, and send values between threads through a channel. Time: ~70 minutes. Try-it boxes run in this page — no install needed. The last section takes the same ideas to your own computer.

## Words you'll learn

| Word | What it means | Tiny example |
| --- | --- | --- |
| thread | a separate line of work running at the same time as main | `thread::spawn(...)` |
| spawn | start a thread | `let h = thread::spawn(|| ...)` |
| join | wait until a thread finishes | `h.join().unwrap()` |
| move closure | a closure that takes ownership of captured values | `move || use(x)` |
| channel | a one-way pipe for sending values between threads | `mpsc::channel()` |
| sender / receiver | the two ends of a channel | `tx.send(v)`, `rx.recv()` |

## Lesson

### 1. Spawn a thread and wait for it

`thread::spawn` runs a closure on a new thread. Without `join`, main might finish first and the thread never runs. With `join`, main waits.

```rust,playground
use std::thread;

fn main() {
    let handle = thread::spawn(|| {
        "work done on another thread"
    });
    let result = handle.join().unwrap();
    println!("{result}");
}
```

**Predict:** What prints, and what would happen without `join`?

**What happens:** It prints `work done on another thread`. The closure ran on another thread; `join` collected its return value. Without `join`, main could exit before the thread finished.

### 2. Threads need ownership: `move`

A closure spawned on a thread may outlive the variables it reads, so the compiler asks you to take ownership with `move`.

```rust,playground
use std::thread;

fn main() {
    let numbers = vec![1, 2, 3];
    let handle = thread::spawn(move || {
        let total: i32 = numbers.iter().sum();
        total
    });
    println!("sum = {}", handle.join().unwrap());
}
```

**Predict:** What sum prints?

**What happens:** It prints `sum = 6`. The `move` closure took ownership of `numbers`, summed it, and returned the total.

### 3. Send values through a channel

A channel is a one-way pipe: a sender (`tx`) puts values in, a receiver (`rx`) takes them out. The main thread can keep receiving until the sender is dropped.

```rust,playground
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();
    let handle = thread::spawn(move || {
        tx.send(10).unwrap();
        tx.send(20).unwrap();
    });
    let mut sum = 0;
    for v in rx {
        sum += v;
    }
    handle.join().unwrap();
    println!("{sum}");
}
```

**Predict:** What number prints?

**What happens:** It prints `30`. The thread sent both values; the `for` loop over `rx` ended when the sender was dropped, and main joined the worker.

### 4. Two threads, results collected in order

Each thread returns its value through `join`, and main prints them in a known order — never straight from the threads, so output never interleaves.

```rust,playground
use std::thread;

fn main() {
    let handles: Vec<_> = (1..=3)
        .map(|i| thread::spawn(move || i * 10))
        .collect();
    let results: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    println!("{results:?}");
}
```

**Predict:** What list prints?

**What happens:** It prints `[10, 20, 30]`. Three threads each returned a value; main joined them in order and printed once.

## Your turn

1. Spawn a thread that reverses a word, and print the reversed word from main.

```rust,playground
use std::thread;

fn main() {
    let word = String::from("stressed");
    // TODO: spawn a thread with `move` that returns word.chars().rev().collect::<String>()
    let result = String::from("TODO");
    println!("{result}");
}
```

**Check:** After your fix, the output is exactly:
````text
desserts
````

2. Send the numbers 1, 2, 3 through a channel from one thread and print their product from main.

```rust,playground
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel::<i32>();
    // TODO: spawn a thread that sends 1, 2, 3 through tx
    let mut product = 1;
    for v in rx {
        product *= v;
    }
    println!("{product}");
}
```

**Check:** After your fix, the output is exactly `6`.

## Take it to your machine

The boxes above ran in your browser. On your machine, the same thread and channel code runs in `src/main.rs`.

```sh
cargo run --manifest-path day-19-concurrency-threads/Cargo.toml
cargo test --manifest-path day-19-concurrency-threads/Cargo.toml
cargo fmt --check --manifest-path day-19-concurrency-threads/Cargo.toml
cargo clippy --all-targets --manifest-path day-19-concurrency-threads/Cargo.toml -- -D warnings
```

Now do these steps in `src/main.rs`:

1. Spawn-and-join demo: run the two demos and predict their order before each run. Done when you can explain why join changes the order.
2. `move` closure: send a `String` into a thread and print it from the thread's return value. Done when the message appears.
3. Channel pipeline: send several words through a channel and print them joined. Done when the output is in send order.
4. Add a test that a spawned thread's returned value equals the expected sum. Done when `cargo test` is green.

## Recap

- Now you can run work on another thread with `thread::spawn`.
- Now you can wait for a result with `join` and get the thread's return value.
- Now you can move owned data into a thread with a `move` closure.
- Now you can pass values between threads with a channel and collect them in order.

## Definition of Done

- [ ] Every Try-it box runs; the last one shows a compile error, as expected
- [ ] Both Your turn exercises print their Check outputs
- [ ] `cargo run --manifest-path day-19-concurrency-threads/Cargo.toml` prints the full demo
- [ ] `cargo fmt --check`, `cargo clippy`, and `cargo test` are green for this day
- [ ] Day 19 quiz in `quizzes.md` answered
- [ ] Day 19 checked off in your progress tracker

## Resources

- Book Ch 16.1 (Using Threads to Run Code Simultaneously): <https://doc.rust-lang.org/book/ch16-01-threads.html> — Read this section; the lesson follows the same order.
- Explanations and examples are written for this course and follow *The Rust Programming Language* (Steve Klabnik & Carol Nichols), freely available under CC BY-SA 4.0 — see the link above.
- Book Ch 16.2 (Using Message Passing to Transfer Data Between Threads): <https://doc.rust-lang.org/book/ch16-02-message-passing.html>

## Stretch (optional)

- Spawn 10 threads that each return their index squared, then print the collected list.
- Use a channel to send a `String` and print it with its length in main.
