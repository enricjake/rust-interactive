# Day 20 — Shared state: Mutex and Arc (Book Ch 16.3)

By the end, you can share one counter across several threads safely with `Mutex` and `Arc`, and explain why `Send` and `Sync` matter. Time: ~70 minutes. Try-it boxes run in this page — no install needed. The last section takes the same ideas to your own computer.

## Words you'll learn

| Word | What it means | Tiny example |
| --- | --- | --- |
| Mutex | a lock: one thread at a time may hold the data | `Mutex::new(0)` |
| lock | gain access to a Mutex's data | `.lock().unwrap()` |
| Arc | shared ownership across threads (Atomically Reference Counted) | `Arc::new(Mutex::new(0))` |
| clone | add one more owner to an Arc | `Arc::clone(&counter)` |
| Send | a type may be moved to another thread | most types are Send |
| Sync | a type may be shared between threads by reference | `&T` is Sync if T is |
| race | two threads changing data at once, with wrong results | what Mutex prevents |

## Lesson

### 1. A Mutex allows one thread at a time

A `Mutex` wraps data with a lock. Calling `.lock()` waits until the lock is free, then hands you access. When the lock guard goes out of scope, the lock releases.

```rust,playground
use std::sync::Mutex;

fn main() {
    let m = Mutex::new(5);
    {
        let mut num = m.lock().unwrap();
        *num = 6;
    }
    println!("m = {:?}", m);
}
```

**Predict:** What prints?

**What happens:** It prints `m = 6`. The lock guard let one block change the value; when the block ended, the lock released.

### 2. Share a Mutex across threads with Arc

Several threads each need access to the same `Mutex`. `Arc` gives the data many owners; each thread holds a clone and locks when it needs to touch the counter.

```rust,playground
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let handles: Vec<_> = (0..5)
        .map(|_| {
            let counter = Arc::clone(&counter);
            thread::spawn(move || {
                let mut num = counter.lock().unwrap();
                *num += 1;
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    println!("count = {}", *counter.lock().unwrap());
}
```

**Predict:** What does the final count print?

**What happens:** It prints `count = 5`. Five threads each added 1; the Mutex made sure no two threads changed it at the same moment.

### 3. Results collected with channels, printed in order

Combining what you learned: worker threads do the work, a channel carries results home, and main prints them in order.

```rust,playground
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel::<i32>();
    let handles: Vec<_> = (1..=4)
        .map(|i| {
            let tx = tx.clone();
            thread::spawn(move || tx.send(i * i).unwrap())
        })
        .collect();
    drop(tx); // end the channel when all workers finish sending
    let mut results: Vec<i32> = rx.into_iter().collect();
    results.sort();
    for h in handles {
        h.join().unwrap();
    }
    println!("{results:?}");
}
```

**Predict:** Why sort the results?

**What happens:** It prints `[1, 4, 9, 16]`. Threads finished in any order, so main sorted before printing — output is deterministic.

### 4. Rust refuses unsafe sharing

Without `Mutex`, two threads could change the same value at once. The compiler refuses plain sharing of non-`Sync` data across threads — a safety net, not a suggestion.

```rust,playground,compile_fail
use std::thread;

fn main() {
    let data = vec![1, 2, 3];
    let handle = thread::spawn(|| {
        println!("{:?}", data);
    });
    handle.join().unwrap();
}
```

**Predict:** Will this compile?

**What happens:** No output — the compiler stops: closure may outlive the current function, it should take ownership with `move`. Fix it with `move || println!("{:?}", data)`.

## Your turn

1. Make the counter go up by 10 per thread, so the final count is 50.

```rust,playground
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let handles: Vec<_> = (0..5)
        .map(|_| {
            let counter = Arc::clone(&counter);
            thread::spawn(move || {
                // TODO: add 10 instead of 1
                let mut num = counter.lock().unwrap();
                *num += 1;
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    println!("count = {}", *counter.lock().unwrap());
}
```

**Check:** After your fix, the output is exactly `count = 50`.

2. This is the fixed version of the compile-fail example — it takes ownership with `move`. Change the vector contents to `[4, 5, 6]` and predict the output before running.

```rust,playground
use std::thread;

fn main() {
    let data = vec![1, 2, 3];
    let handle = thread::spawn(move || {
        println!("{:?}", data);
    });
    handle.join().unwrap();
}
```

**Check:** The output is exactly `[1, 2, 3]`; after your edit, `[4, 5, 6]`.

## Take it to your machine

The boxes above ran in your browser. On your machine, the same Mutex, Arc, and channel code runs in `src/main.rs`.

```sh
cargo run --manifest-path day-20-shared-state/Cargo.toml
cargo test --manifest-path day-20-shared-state/Cargo.toml
cargo fmt --check --manifest-path day-20-shared-state/Cargo.toml
cargo clippy --all-targets --manifest-path day-20-shared-state/Cargo.toml -- -D warnings
```

Now do these steps in `src/main.rs`:

1. Run the demos and predict each output before running. Done when you can say what Mutex guarantees.
2. Break the rule on purpose: share a plain `Vec` between two threads without Arc/Mutex and read the compiler error. Done when you can name the trait the error mentions.
3. Collect results through a channel and sort before printing. Done when the output is deterministic across runs.
4. Add a test that 8 threads each add 1 to an Arc<Mutex<i32>> and the total is 8. Done when `cargo test` is green.

## Recap

- Now you can protect data with `Mutex` and lock it briefly.
- Now you can share that Mutex across threads with `Arc::clone`.
- Now you can collect results through a channel and print them in order.
- Now you know the compiler enforces `Send`/`Sync` rules instead of letting races happen.

## Definition of Done

- [ ] Every Try-it box runs; the compile-fail box shows the closure error as expected
- [ ] Both Your turn exercises print their Check outputs
- [ ] `cargo run --manifest-path day-20-shared-state/Cargo.toml` prints the full demo
- [ ] `cargo fmt --check`, `cargo clippy`, and `cargo test` are green for this day
- [ ] Day 20 quiz in `quizzes.md` answered
- [ ] Day 20 checked off in your progress tracker

## Resources

- Book Ch 16.3 (Shared-State Concurrency): <https://doc.rust-lang.org/book/ch16-03-shared-state.html> — Read this section; the lesson follows the same order.
- Explanations and examples are written for this course and follow *The Rust Programming Language* (Steve Klabnik & Carol Nichols), freely available under CC BY-SA 4.0 — see the link above.
- Book Ch 16.4 (Extensible Concurrency with the Sync and Send Traits): <https://doc.rust-lang.org/book/ch16-04-extensible-concurrency-with-the-sync-and-send-traits.html>

## Stretch (optional)

- Time 8 threads incrementing a non-Mutex `Cell`-free counter vs a Mutex one, and print both totals.
- Use `Arc<Mutex<HashMap<String, i32>>>` shared across two threads, each inserting a key.
