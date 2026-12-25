// Day 20 — Shared-State Concurrency
//
// The Book Ch. 16.3–16.4. `Arc<Mutex<T>>` counters, `RwLock` read-heavy
// workloads, atomics (`AtomicUsize`), `Send`/`Sync` bounds, and how to
// avoid deadlocks (lock ordering, short critical sections).
//
// Run: `cargo run --manifest-path day-20-shared-state/Cargo.toml`
//
// TASKS:
// 1. Share a counter across 10 threads with `Arc<Mutex<usize>>`.
// 2. Serve read-heavy data with `RwLock` (many readers, few writers).
// 3. Count lock-free with `AtomicUsize` (`Ordering::SeqCst` here for clarity).
// 4. Explain `Send` vs `Sync` in comments + a compile-time assertion helper.
// 5. Document deadlock-avoidance rules and demonstrate ordered locking.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::thread;
use std::time::Duration;

// ---------------------------------------------------------------------------
// Send / Sync refresher (TASK 4):
// - `Send`: safe to MOVE to another thread (e.g. `String`, `Mutex<T>`).
// - `Sync`: safe to SHARE (`&T`) across threads (e.g. `Mutex<T>` when T: Send).
// - `Rc<T>` / `RefCell<T>` / raw pointers are NOT `Send`/`Sync` — the
//   compiler rejects sharing them, which is why `Arc` (atomic refcount)
//   exists for threads.
// ---------------------------------------------------------------------------

/// Compile-time assertion that `T` is both `Send` and `Sync`.
/// If you try `assert_send_sync::<std::cell::RefCell<i32>>()` this file
/// will fail to compile — that is the borrow checker doing its job.
fn assert_send_sync<T: Send + Sync>() {}

/// Pure helper: expected total after `n_threads` each add `per_thread`.
#[must_use]
pub fn expected_total(n_threads: usize, per_thread: usize) -> usize {
    n_threads.saturating_mul(per_thread)
}

/// Pure helper: average of a gauge snapshot. `None` when no samples.
#[must_use]
pub fn average_reading(sum: u64, count: u64) -> Option<f64> {
    if count == 0 {
        None
    } else {
        Some(sum as f64 / count as f64)
    }
}

/// Pure helper: canonical lock order for two named locks.
/// Returns `(first, second)` sorted so every thread locks in the same
/// order — the single most effective deadlock-avoidance rule.
#[must_use]
pub fn canonical_order(a: &str, b: &str) -> (String, String) {
    if a <= b {
        (a.to_string(), b.to_string())
    } else {
        (b.to_string(), a.to_string())
    }
}

/// Pure helper: checks a proposed acquisition order is already sorted.
/// Use in code review / tests to catch lock-order inversions.
#[must_use]
pub fn is_lock_ordered(names: &[&str]) -> bool {
    names.windows(2).all(|w| w[0] <= w[1])
}

// ---------------------------------------------------------------------------
// TASK 1: Arc<Mutex<usize>> counter with 10 threads.
// Keep the critical section tiny: lock, `+= 1`, drop (via scope end).
// ---------------------------------------------------------------------------

/// Increment a shared counter `per_thread` times on each of `n_threads`.
#[must_use]
pub fn arc_mutex_counter(n_threads: usize, per_thread: usize) -> usize {
    let counter = Arc::new(Mutex::new(0_usize));
    let mut handles = Vec::with_capacity(n_threads);
    for _ in 0..n_threads {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..per_thread {
                // Short critical section: lock, mutate, immediately drop.
                match counter.lock() {
                    Ok(mut guard) => *guard += 1,
                    Err(poisoned) => {
                        // Another thread panicked while holding the lock;
                        // recover the inner value instead of losing progress.
                        *poisoned.into_inner() += 1;
                    }
                }
            }
        }));
    }
    for h in handles {
        if h.join().is_err() {
            eprintln!("a counter thread panicked");
        }
    }
    match counter.lock() {
        Ok(guard) => *guard,
        Err(poisoned) => *poisoned.into_inner(),
    }
}

// ---------------------------------------------------------------------------
// TASK 2: RwLock read-heavy demo. Many concurrent readers, one writer.
// ---------------------------------------------------------------------------

/// A tiny read-heavy store: config string + version.
/// `RwLock` lets readers proceed in parallel; writers exclude everyone.
#[derive(Debug)]
pub struct Config {
    inner: RwLock<(String, u64)>,
}

impl Config {
    #[must_use]
    pub fn new(name: &str) -> Self {
        Self {
            inner: RwLock::new((name.to_string(), 1)),
        }
    }

    /// Writer path: exclusive access, kept short.
    pub fn publish(&self, name: &str) {
        match self.inner.write() {
            Ok(mut guard) => {
                guard.0 = name.to_string();
                guard.1 += 1;
            }
            Err(poisoned) => {
                let mut guard = poisoned.into_inner();
                guard.0 = name.to_string();
                guard.1 += 1;
            }
        }
    }

    /// Reader path: shared access, many threads can hold this at once.
    #[must_use]
    pub fn snapshot(&self) -> (String, u64) {
        match self.inner.read() {
            Ok(guard) => guard.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        }
    }
}

/// Spawn `n_readers` readers racing one writer; returns reader snapshots.
#[must_use]
pub fn rwlock_read_heavy(n_readers: usize) -> Vec<(String, u64)> {
    let config = Arc::new(Config::new("v1"));
    let writer_config = Arc::clone(&config);
    let writer = thread::spawn(move || {
        thread::sleep(Duration::from_millis(5));
        writer_config.publish("v2");
    });
    let mut handles = Vec::with_capacity(n_readers);
    for _ in 0..n_readers {
        let config = Arc::clone(&config);
        handles.push(thread::spawn(move || config.snapshot()));
    }
    if writer.join().is_err() {
        eprintln!("writer thread panicked");
    }
    let mut out = Vec::with_capacity(n_readers);
    for h in handles {
        match h.join() {
            Ok(snapshot) => out.push(snapshot),
            Err(_) => eprintln!("a reader thread panicked"),
        }
    }
    out
}

// ---------------------------------------------------------------------------
// TASK 3: lock-free counting with AtomicUsize.
// ---------------------------------------------------------------------------

/// Increment an atomic `per_thread` times on each of `n_threads`.
/// No mutex, no blocking — the hardware guarantees atomicity.
/// `SeqCst` is the strictest (and slowest) ordering; fine for a demo.
/// Production hot paths often relax to `AcqRel`/`Relaxed` with care.
#[must_use]
pub fn atomic_counter(n_threads: usize, per_thread: usize) -> usize {
    let counter = Arc::new(AtomicUsize::new(0));
    let mut handles = Vec::with_capacity(n_threads);
    for _ in 0..n_threads {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..per_thread {
                counter.fetch_add(1, Ordering::SeqCst);
            }
        }));
    }
    for h in handles {
        if h.join().is_err() {
            eprintln!("an atomic worker panicked");
        }
    }
    counter.load(Ordering::SeqCst)
}

// ---------------------------------------------------------------------------
// TASK 5: ordered locking demo — always acquire A before B (by name).
// Deadlock-avoidance rules applied here:
// 1. Global lock order (canonical_order / is_lock_ordered).
// 2. Short critical sections (no sleep / I/O while holding a lock).
// 3. One lock at a time when possible; never call back out while holding.
// ---------------------------------------------------------------------------

/// Transfer `amount` between two locked balances in canonical order.
/// Returns the resulting `(a, b)` balances.
#[must_use]
pub fn ordered_transfer(a: &Mutex<i32>, b: &Mutex<i32>, amount: i32) -> (i32, i32) {
    // Decide order by pointer address so every thread agrees globally.
    let a_ptr = std::ptr::from_ref(a) as usize;
    let b_ptr = std::ptr::from_ref(b) as usize;
    if a_ptr <= b_ptr {
        let mut ga = a.lock().expect("mutex A poisoned");
        let mut gb = b.lock().expect("mutex B poisoned");
        *ga -= amount;
        *gb += amount;
        (*ga, *gb)
    } else {
        let mut gb = b.lock().expect("mutex B poisoned");
        let mut ga = a.lock().expect("mutex A poisoned");
        *ga -= amount;
        *gb += amount;
        (*ga, *gb)
    }
}

fn main() {
    println!("=== Day 20: Shared-State Concurrency ===\n");

    // Compile-time Send+Sync checks (TASK 4). These lines produce no
    // runtime output; they fail compilation if the bound is violated.
    assert_send_sync::<Mutex<usize>>();
    assert_send_sync::<AtomicUsize>();
    assert_send_sync::<Config>();
    println!("--- Task 4: Send/Sync ---");
    println!(" `Mutex<usize>`, `AtomicUsize`, and `Config` are Send + Sync.");
    println!(" `Rc<T>` / `RefCell<T>` are not — threads require `Arc`/`Mutex`.\n");

    // TASK 1.
    println!("--- Task 1: Arc<Mutex<usize>> counter (10 threads) ---");
    let total = arc_mutex_counter(10, 100);
    println!(
        " 10 threads x 100 increments = {total} (expected {})",
        expected_total(10, 100)
    );
    println!(" Critical section is one `+= 1`; lock is never held across sleep.\n");

    // TASK 2.
    println!("--- Task 2: RwLock read-heavy demo ---");
    let snapshots = rwlock_read_heavy(6);
    for (name, version) in &snapshots {
        println!(" reader saw {name} at version {version}");
    }
    let (sum, count) = (
        snapshots.iter().map(|(_, v)| *v).sum::<u64>(),
        snapshots.len() as u64,
    );
    match average_reading(sum, count) {
        Some(avg) => println!(" average observed version: {avg:.2}"),
        None => println!(" no readers ran"),
    }
    println!();

    // TASK 3.
    println!("--- Task 3: AtomicUsize demo ---");
    let atomic_total = atomic_counter(10, 100);
    println!(" 10 threads x 100 fetch_add = {atomic_total} (lock-free)\n");

    // TASK 5.
    println!("--- Task 5: deadlock avoidance (ordered locking) ---");
    println!(" Rules: (1) global lock order, (2) short critical sections,");
    println!("        (3) never sleep / do I/O while holding a lock.");
    let (first, second) = canonical_order("account-b", "account-a");
    println!(" canonical order of [account-b, account-a] = [{first}, {second}]");
    let a = Mutex::new(100);
    let b = Mutex::new(50);
    let (ra, rb) = ordered_transfer(&a, &b, 30);
    println!(" ordered transfer of 30: a = {ra}, b = {rb}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expected_total_multiplies() {
        assert_eq!(expected_total(10, 100), 1000);
        assert_eq!(expected_total(0, 100), 0);
    }

    #[test]
    fn average_reading_math() {
        assert_eq!(average_reading(10, 4), Some(2.5));
        assert_eq!(average_reading(0, 0), None);
    }

    #[test]
    fn canonical_order_sorts() {
        assert_eq!(
            canonical_order("b", "a"),
            ("a".to_string(), "b".to_string())
        );
        assert_eq!(
            canonical_order("a", "b"),
            ("a".to_string(), "b".to_string())
        );
    }

    #[test]
    fn lock_order_checker() {
        assert!(is_lock_ordered(&["a", "b", "c"]));
        assert!(!is_lock_ordered(&["b", "a"]));
        assert!(is_lock_ordered(&[]));
    }

    #[test]
    fn arc_mutex_small_count_is_exact() {
        assert_eq!(arc_mutex_counter(4, 25), 100);
        assert_eq!(arc_mutex_counter(0, 10), 0);
    }

    #[test]
    fn atomic_small_count_is_exact() {
        assert_eq!(atomic_counter(4, 25), 100);
    }

    #[test]
    fn rwlock_snapshot_and_publish() {
        let config = Config::new("v1");
        assert_eq!(config.snapshot(), ("v1".to_string(), 1));
        config.publish("v2");
        assert_eq!(config.snapshot(), ("v2".to_string(), 2));
        let snapshots = rwlock_read_heavy(4);
        assert_eq!(snapshots.len(), 4);
    }

    #[test]
    fn ordered_transfer_conserves_total() {
        let a = Mutex::new(100);
        let b = Mutex::new(50);
        let (ra, rb) = ordered_transfer(&a, &b, 30);
        assert_eq!((ra, rb), (70, 80));
    }
}
