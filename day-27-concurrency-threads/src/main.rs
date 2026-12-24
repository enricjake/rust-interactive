// Day 27 — Concurrency with Threads & Message Passing
//
// The Book Ch. 16.1–16.2. Threads (`thread::spawn`, `JoinHandle`), `move`
// closures, scoped threads (`thread::scope`), and `mpsc` channels
// (single + multiple producers) with a channel-driven worker demo.
//
// Run: `cargo run --manifest-path day-27-concurrency-threads/Cargo.toml`
//
// TASKS:
// 1. Spawn threads with `thread::spawn` and join via `JoinHandle`.
// 2. Use `move` closures to transfer ownership into threads.
// 3. Borrow safely with scoped threads (`thread::scope`, no `'static` needed).
// 4. Send values over an `mpsc` channel (single producer).
// 5. Fan in with multiple producers (`Sender::clone`).
// 6. Drive a parallel-sum worker pool through channels.

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

// ---------------------------------------------------------------------------
// Pure helpers — easy to unit test, no threads needed for most of them.
// ---------------------------------------------------------------------------

/// Normalise an incoming worker message: trim + uppercase.
///
/// Pure function so the message protocol can be tested without threads.
#[must_use]
pub fn transform_message(msg: &str) -> String {
    msg.trim().to_uppercase()
}

/// Sum a slice. Workers use this on their chunk; tests use it directly.
#[must_use]
pub fn sum_slice(nums: &[i32]) -> i32 {
    nums.iter().sum()
}

/// Merge per-worker partial sums into a total.
#[must_use]
pub fn merge_sums(partials: &[i32]) -> i32 {
    partials.iter().sum()
}

/// Split `total` items into at most `n_chunks` contiguous `(start, end)`
/// ranges. Pure so chunking logic is testable without spawning threads.
#[must_use]
pub fn split_workload(total: usize, n_chunks: usize) -> Vec<(usize, usize)> {
    if total == 0 || n_chunks == 0 {
        return Vec::new();
    }
    let n_chunks = n_chunks.min(total);
    let base = total / n_chunks;
    let rem = total % n_chunks;
    let mut ranges = Vec::with_capacity(n_chunks);
    let mut start = 0;
    for i in 0..n_chunks {
        let len = base + usize::from(i < rem);
        let end = start + len;
        ranges.push((start, end));
        start = end;
    }
    ranges
}

/// Format a worker's result line for the demo output.
#[must_use]
pub fn format_thread_result(id: usize, value: i32) -> String {
    format!("worker {id} computed {value}")
}

// ---------------------------------------------------------------------------
// TASK 6 helper: parallel sum driven by an mpsc channel.
// Spawns `n_threads` workers, each sums a chunk and sends it back.
// The main thread collects exactly `chunks.len()` messages and merges them.
// ---------------------------------------------------------------------------

/// Sum `nums` using `n_threads` workers communicating over a channel.
///
/// Falls back to a single-threaded sum for empty input or `n_threads == 0`.
#[must_use]
pub fn parallel_sum_channel(nums: &[i32], n_threads: usize) -> i32 {
    if nums.is_empty() || n_threads == 0 {
        return sum_slice(nums);
    }
    let chunks = split_workload(nums.len(), n_threads);
    let (tx, rx) = mpsc::channel::<i32>();
    // Scope lets workers borrow `nums` directly — no `Arc` needed.
    thread::scope(|s| {
        for (start, end) in &chunks {
            let tx = tx.clone();
            let slice = &nums[*start..*end];
            s.spawn(move || {
                let partial = sum_slice(slice);
                // Receiver lives until all partials arrive, so send cannot
                // fail in this scoped join; report instead of panicking.
                if tx.send(partial).is_err() {
                    eprintln!("worker failed to send partial sum");
                }
            });
        }
        // Drop the original sender so `rx` closes once clones are dropped.
        drop(tx);
        let mut partials = Vec::with_capacity(chunks.len());
        for partial in rx {
            partials.push(partial);
        }
        merge_sums(&partials)
    })
}

// ---------------------------------------------------------------------------
// TASK 1 + 2: spawn / join with `move` closures.
// ---------------------------------------------------------------------------

/// Spawn one thread per value, square it on the worker, join all handles.
fn task_spawn_and_join(values: &[i32]) -> Vec<i32> {
    let mut handles = Vec::with_capacity(values.len());
    for (i, &v) in values.iter().enumerate() {
        // `move` copies `v` and `i` into the closure; the borrow checker
        // requires `'static` here because the thread may outlive the caller.
        handles.push(thread::spawn(move || {
            thread::sleep(Duration::from_millis(5));
            (i, v * v)
        }));
    }
    let mut indexed: Vec<(usize, i32)> = handles
        .into_iter()
        .map(|h| match h.join() {
            Ok(pair) => pair,
            Err(_) => {
                eprintln!("a squaring thread panicked; substituting 0");
                (0, 0)
            }
        })
        .collect();
    indexed.sort_by_key(|(i, _)| *i);
    indexed.into_iter().map(|(_, sq)| sq).collect()
}

// ---------------------------------------------------------------------------
// TASK 3: scoped threads can borrow the caller's stack data.
// ---------------------------------------------------------------------------

/// Triple every element in place using scoped threads (two halves).
fn task_scoped_borrow(nums: &mut [i32]) {
    if nums.is_empty() {
        return;
    }
    let mid = nums.len() / 2;
    let (left, right) = nums.split_at_mut(mid);
    // `thread::scope` guarantees all children join before it returns,
    // so borrowing `left`/`right` is sound — no `'static` bound needed.
    thread::scope(|s| {
        s.spawn(|| {
            for x in left.iter_mut() {
                *x *= 3;
            }
        });
        s.spawn(|| {
            for x in right.iter_mut() {
                *x *= 3;
            }
        });
    });
}

// ---------------------------------------------------------------------------
// TASK 4: single-producer mpsc channel.
// ---------------------------------------------------------------------------

fn task_single_producer() -> Vec<String> {
    let (tx, rx) = mpsc::channel::<String>();
    thread::spawn(move || {
        for raw in [" hello ", "from", " the thread "] {
            thread::sleep(Duration::from_millis(5));
            let msg = transform_message(raw);
            if tx.send(msg).is_err() {
                break; // receiver hung up; nothing left to do
            }
        }
    });
    // `rx` iterator ends when the sender is dropped at thread exit.
    rx.iter().collect()
}

// ---------------------------------------------------------------------------
// TASK 5: multiple producers clone the `Sender` and fan in to one receiver.
// ---------------------------------------------------------------------------

fn task_multiple_producers(n_producers: usize) -> Vec<String> {
    let (tx, rx) = mpsc::channel::<String>();
    for id in 0..n_producers {
        let tx = tx.clone();
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(5));
            let msg = format_thread_result(id, i32::try_from(id).unwrap_or(0) * 10);
            if tx.send(transform_message(&msg)).is_err() {
                eprintln!("receiver gone; producer {id} stopping");
            }
        });
    }
    // Drop our copy so the loop terminates after all producers finish.
    drop(tx);
    let mut out: Vec<String> = rx.iter().collect();
    out.sort();
    out
}

// ---------------------------------------------------------------------------
// main — printed demo of every task.
// ---------------------------------------------------------------------------

fn main() {
    println!("=== Day 27: Concurrency — Threads & Channels ===\n");

    // TASK 1 + 2: spawn + JoinHandle + move closures.
    println!("--- Task 1+2: spawn, move closures, JoinHandle ---");
    let values = vec![1, 2, 3, 4, 5];
    let squares = task_spawn_and_join(&values);
    println!(" squares of {values:?} = {squares:?}");
    println!(" `move` moved each `v` into its thread; `join()` returned it.\n");

    // TASK 3: scoped threads.
    println!("--- Task 3: scoped threads borrow stack data ---");
    let mut nums = vec![1, 2, 3, 4, 5, 6];
    println!(" before: {nums:?}");
    task_scoped_borrow(&mut nums);
    println!(" after tripling via two scoped threads: {nums:?}\n");

    // TASK 4: single producer.
    println!("--- Task 4: mpsc single producer ---");
    for msg in task_single_producer() {
        println!(" got: {msg}");
    }
    println!();

    // TASK 5: multiple producers.
    println!("--- Task 5: mpsc multiple producers ---");
    for msg in task_multiple_producers(3) {
        println!(" got: {msg}");
    }
    println!();

    // TASK 6: channel-driven parallel sum.
    println!("--- Task 6: channel-driven parallel sum ---");
    let big: Vec<i32> = (1..=12).collect();
    let total = parallel_sum_channel(&big, 4);
    println!(" parallel_sum_channel(1..=12, 4 workers) = {total}");
    println!(" each worker summed a chunk, sent it over the channel,");
    println!(
        " main collected {} partials and merged them.",
        split_workload(big.len(), 4).len()
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::time::Duration;

    #[test]
    fn transform_uppercases_and_trims() {
        assert_eq!(transform_message("  hello "), "HELLO");
        assert_eq!(transform_message("Rust"), "RUST");
        assert_eq!(transform_message("  "), "");
    }

    #[test]
    fn sum_slice_handles_values() {
        assert_eq!(sum_slice(&[]), 0);
        assert_eq!(sum_slice(&[1, 2, 3]), 6);
        assert_eq!(sum_slice(&[-1, 1]), 0);
    }

    #[test]
    fn merge_sums_adds_partials() {
        assert_eq!(merge_sums(&[]), 0);
        assert_eq!(merge_sums(&[10, 20, 30]), 60);
    }

    #[test]
    fn split_workload_covers_everything_once() {
        let ranges = split_workload(10, 3);
        assert_eq!(ranges.len(), 3);
        // Contiguous and covering 0..10.
        assert_eq!(ranges[0].0, 0);
        assert_eq!(ranges[2].1, 10);
        for w in ranges.windows(2) {
            assert_eq!(w[0].1, w[1].0);
        }
        assert!(split_workload(0, 4).is_empty());
        assert!(split_workload(5, 0).is_empty());
        // More chunks than items clamps to one item per chunk.
        assert_eq!(split_workload(2, 8).len(), 2);
    }

    #[test]
    fn format_thread_result_shape() {
        assert_eq!(format_thread_result(2, 42), "worker 2 computed 42");
    }

    #[test]
    fn parallel_sum_matches_sequential() {
        let nums: Vec<i32> = (1..=20).collect();
        assert_eq!(parallel_sum_channel(&nums, 4), 210);
        assert_eq!(parallel_sum_channel(&[], 4), 0);
        assert_eq!(parallel_sum_channel(&[7], 4), 7);
        assert_eq!(parallel_sum_channel(&[1, 2, 3], 0), 6);
    }

    #[test]
    fn channel_roundtrip_preserves_messages() {
        let (tx, rx) = mpsc::channel::<String>();
        tx.send(transform_message(" hi ")).expect("send works");
        let got = rx
            .recv_timeout(Duration::from_millis(50))
            .expect("recv works");
        assert_eq!(got, "HI");
    }

    #[test]
    fn spawn_and_join_squares() {
        assert_eq!(task_spawn_and_join(&[2, 3, 4]), vec![4, 9, 16]);
        assert!(task_spawn_and_join(&[]).is_empty());
    }
}
