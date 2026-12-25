# Day 25 — Many Visitors at Once with a Thread Pool (Book Ch 20)

Yesterday's server handled one visitor at a time, so one slow page delayed everyone. Today you will hand each visitor to a worker thread from a reusable pool. It takes about 1 to 2 hours. Try-it boxes run in this page — no install needed. The last section takes the same ideas to your own computer.

## Words you'll learn

| Word | What it means | Tiny example |
|---|---|---|
| thread | One separate path of running code inside a program | Code running beside the main path |
| thread pool | A fixed team of worker threads waiting for jobs | Four workers ready in advance |
| worker | One thread in the pool, waiting for and running jobs | Worker 2 picks up the next job |
| job | One unit of work, handed to a worker as a packaged closure | "Handle this visitor" |
| closure | A small unnamed function that can capture values around it | A `move` closure carrying its values into a thread |
| channel | A pipe between threads: values go in one end and out the other | Sending jobs to workers |
| sender / receiver | The sending end and the receiving end of a channel | `tx` sends, `rx` receives |
| `Arc` (shared ownership) | A counted handle so several threads can share one value | `Arc::new(receiver)` |
| `Mutex` (lock) | A lock allowing only one thread to use a value at a time | Taking the lock to fetch one job |
| graceful shutdown | Finishing queued work, then stopping every worker cleanly | No job is lost or left half-running |
| join | Waiting for a thread to finish and collecting its result | `handle.join()` |

## Lesson

As yesterday, the try-it boxes use plain values and channels, not real network sockets. That is honest: on your own computer, the same pool hands real visitor connections to workers. Only where the jobs come from changes.

### 1. Run work on a second thread, then collect it

A thread is one separate path of running code. Spawning a thread starts a new path beside the main one. The word `move` before a closure says: carry the captured values into the new thread, because they must live as long as that thread runs.

`join` waits for the thread to finish and hands back whatever it returned. Joining in the order you spawned keeps the final printed order fixed, even though the threads themselves run in whatever order the machine chooses.

```rust,playground
use std::thread;

fn main() {
    let mut handles = Vec::new();
    for value in [10, 20, 30] {
        handles.push(thread::spawn(move || value * 2));
    }
    for handle in handles {
        println!("{}", handle.join().unwrap());
    }
}
```

**Predict:** What three numbers print, and in what order?
**What happens:** It prints 20, 40, 60. Each thread returns its value doubled, and `join` collects them in spawn order (10, then 20, then 30), so the lines are the same every run.

### 2. Send values through a channel

A channel is a pipe between threads. Values enter at the sending end and leave at the receiving end, in the order they were sent. Here the main thread sends numbers, and a worker thread receives them and prints each one multiplied by ten.

Sending channels are cheap to copy: each `tx.clone()` is another sending handle onto the same pipe. When every sender handle is gone, receiving reports that the pipe is closed, which is how the worker knows its work is finished.

```rust,playground
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel::<i32>();
    let worker = thread::spawn(move || {
        for value in rx {
            println!("worker got {}", value * 10);
        }
    });
    for value in [1, 2, 3] {
        tx.send(value).unwrap();
    }
    drop(tx);
    worker.join().unwrap();
}
```

**Predict:** Why does the worker stop after printing three lines, instead of waiting forever?
**What happens:** The original sender is dropped after the third send. With no senders left, the pipe reports itself closed, the worker's loop ends, and `join` returns.

### 3. A tiny pool: two workers, four jobs, fixed output

A thread pool is a fixed team of worker threads waiting for jobs. Each job is a closure (a small function) boxed up and sent through a channel. The receiver is shared using `Arc` (a counted handle several threads can share) and guarded by a `Mutex` (a lock that lets one thread at a time take the next job).

Crucially, workers hold the lock only while fetching a job, never while running it. Dropping the sender closes the job pipe; each worker finishes its current job, sees the closed pipe, and exits. Results come back over a second channel and are sorted before printing, so the output is the same on every run.

```rust,playground
use std::sync::{Arc, Mutex, mpsc};
use std::thread;

fn main() {
    let (job_tx, job_rx) = mpsc::channel::<Box<dyn FnOnce() + Send + 'static>>();
    let job_rx = Arc::new(Mutex::new(job_rx));
    let mut workers = Vec::new();
    for _ in 0..2 {
        let job_rx = Arc::clone(&job_rx);
        workers.push(thread::spawn(move || loop {
            let job = { job_rx.lock().unwrap().recv() };
            match job {
                Ok(job) => job(),
                Err(_) => break,
            }
        }));
    }

    let (result_tx, result_rx) = mpsc::channel::<i32>();
    for value in [1, 2, 3, 4] {
        let result_tx = result_tx.clone();
        job_tx
            .send(Box::new(move || {
                let _ = result_tx.send(value * 10);
            }))
            .unwrap();
    }
    drop(job_tx);
    drop(result_tx);
    for worker in workers {
        worker.join().unwrap();
    }

    let mut results: Vec<i32> = result_rx.iter().collect();
    results.sort();
    println!("{results:?}");
}
```

**Predict:** Which worker runs which job, and what prints?
**What happens:** Either worker may run any job — that part varies run to run. But the sorted results always print `[10, 20, 30, 40]`, and dropping the job sender is what shuts the workers down gracefully: queued jobs finish first, then every worker stops.

### 4. What changes for the web server

Yesterday, `/sleep` waited 2 seconds on the only thread, delaying everyone behind it. With a pool, the main thread only accepts connections and hands each one to a worker as a job. A `/sleep` visitor now occupies just one worker for 2 seconds, while the other workers keep answering.

This is called graceful shutdown when stopping: close the job channel, let workers finish what they are running, then join every thread. The try-it box above already shows that pattern at small size: drop the sender, run all queued jobs, join all workers.

## Your turn

1. Make the jobs do real arithmetic. In the starter, each job sends a placeholder `0`. Change the job body so it sends its value multiplied by ten.
   **Check:** After your change, the output is exactly:
   ```text
   [10, 20, 30, 40]
   ```
2. Bring back yesterday's parsing. In the starter, `parse_path` returns the placeholder `None`. Fill it in so it splits the first line of a request into method, path, and version, returns the path, and returns `None` for malformed lines.
   **Check:** After your change, the output is exactly:
   ```text
   Some("/sleep")
   None
   ```

```rust,playground
use std::sync::{Arc, Mutex, mpsc};
use std::thread;

fn parse_path(request: &str) -> Option<String> {
    let _ = request;
    None
}

fn main() {
    let (job_tx, job_rx) = mpsc::channel::<Box<dyn FnOnce() + Send + 'static>>();
    let job_rx = Arc::new(Mutex::new(job_rx));
    let mut workers = Vec::new();
    for _ in 0..2 {
        let job_rx = Arc::clone(&job_rx);
        workers.push(thread::spawn(move || loop {
            let job = { job_rx.lock().unwrap().recv() };
            match job {
                Ok(job) => job(),
                Err(_) => break,
            }
        }));
    }

    let (result_tx, result_rx) = mpsc::channel::<i32>();
    for value in [1, 2, 3, 4] {
        let result_tx = result_tx.clone();
        job_tx
            .send(Box::new(move || {
                let _ = result_tx.send(0);
            }))
            .unwrap();
    }
    drop(job_tx);
    drop(result_tx);
    for worker in workers {
        worker.join().unwrap();
    }

    let mut results: Vec<i32> = result_rx.iter().collect();
    results.sort();
    println!("{results:?}");
    println!("{:?}", parse_path("GET /sleep HTTP/1.1\r\nHost: localhost\r\n\r\n"));
    println!("{:?}", parse_path("GARBAGE"));
}
```

## Take it to your machine

The same pool, at full size, lives in this day's project in `src/main.rs`, wired to a real socket. Run it on your own computer:

```sh
cargo run --manifest-path day-25-web-server-multithread/Cargo.toml
cargo run --manifest-path day-25-web-server-multithread/Cargo.toml -- --serve
curl http://127.0.0.1:7879/ & curl http://127.0.0.1:7879/sleep & wait
```

Run the plain command first; it runs 8 jobs on 4 workers and exits. The `--serve` command starts the real server on port 7879 with a pool of 4 workers and keeps running until you stop it with Ctrl-C. The combined `curl` line asks for the home page and the slow page at the same time, so you can feel the difference from yesterday: the slow page now blocks only one worker.

The local tasks, condensed:

1. Define a job as a boxed closure that runs once, can move to another thread, and owns everything it uses. Acceptance: `execute` accepts any such closure.
2. Build a pool of a requested size, rejecting a size of zero. Acceptance: `worker_count()` matches the requested size and building with zero errors.
3. Run the worker loop: lock, receive one job, unlock, then run the job. Acceptance: the lock is never held while a job runs.
4. Shut down gracefully: drop the sender, then join every worker. Acceptance: queued jobs finish before the pool is dropped (checked by a test).
5. Serve connections by handing each one to the pool. Acceptance: two `/sleep` requests sent together now overlap instead of waiting in line.

Now open `src/main.rs` and find the pool from this page handing real connections to workers.

## Recap

- Now you can run work on a separate thread and collect its result with `join`.
- Now you can pass values between threads through a channel.
- Now you can build a small thread pool that shares one job receiver safely.
- Now you can shut a pool down gracefully by closing the channel and joining every worker.
- Now you can explain why a slow page blocks only one worker, not the whole server.

## Definition of Done

- [ ] I ran every try-it box on this page.
- [ ] I completed both "Your turn" exercises and matched the expected output.
- [ ] `cargo run --manifest-path day-25-web-server-multithread/Cargo.toml` finishes its 8 demo jobs and exits.
- [ ] `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` are all green for this day.
- [ ] With `--serve`, the server answers on port 7879 with a pool of 4 workers.
- [ ] I answered the Day 25 quiz questions in `quizzes.md`.
- [ ] I filled in today's row of my progress tracker.

## Resources

- Book Ch 20.3: <https://doc.rust-lang.org/book/ch20-03-graceful-shutdown-and-multithreading.html>
- Explanations and examples are written for this course and follow *The Rust Programming Language* (Steve Klabnik & Carol Nichols), freely available under CC BY-SA 4.0 — see the link above.
- `std::thread` docs: <https://doc.rust-lang.org/std/thread/index.html>

## Stretch (optional)

- Give the job queue a maximum length, so a flood of visitors waits instead of growing memory without bound.
- Name each worker thread, so terminal messages say which worker did what.
- Keep a live count of running jobs with an atomic counter, and print it when each job finishes.
