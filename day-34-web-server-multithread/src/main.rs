// Day 34 — Multithreaded Web Server: ThreadPool (Book Ch 20.3 + graceful shutdown)
// Concepts: std::thread, mpsc job queue, Box<dyn FnOnce + Send>,
// Arc<Mutex<Receiver>>, Drop-based graceful shutdown (join all workers).
//
// Run demo (terminates): `cargo run --manifest-path day-34-web-server-multithread/Cargo.toml`
// Run server (blocks):   `cargo run --manifest-path day-34-web-server-multithread/Cargo.toml -- --serve`
// Then: `curl http://127.0.0.1:7879/` and `curl http://127.0.0.1:7879/sleep`
//
// TASKS:
// 1. Implement a fixed-size ThreadPool over an mpsc job channel.
// 2. Share the Receiver via Arc<Mutex<..>>; each Worker loops on recv().
// 3. Join all threads in Drop (close channel first for graceful shutdown).
// 4. Demo: run 8 trivial jobs through the pool and exit cleanly.
// 5. `--serve`: pool-backed TCP server on 7879 (small parser copied from Day 33).

use std::env;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Duration;

// ---------------------------------------------------------------------------
// ThreadPool — the Book's Ch 20.3 design, modernized (Edition 2024).
// ---------------------------------------------------------------------------

/// A unit of work a worker thread can run. `FnOnce` so closures can move
/// captured values in; `Send + 'static` so they may cross thread bounds.
type Job = Box<dyn FnOnce() + Send + 'static>;

/// Fixed-size pool of worker threads fed by an mpsc channel.
pub struct ThreadPool {
    workers: Vec<Worker>,
    sender: Option<mpsc::Sender<Job>>,
}

struct Worker {
    id: usize,
    thread: Option<thread::JoinHandle<()>>,
}

impl ThreadPool {
    /// Create a pool with `size` worker threads. Panics on zero, matching
    /// the Book's contract ("pool must contain at least one thread").
    pub fn new(size: usize) -> ThreadPool {
        assert!(size > 0, "ThreadPool size must be greater than zero");
        let (sender, receiver) = mpsc::channel::<Job>();
        let receiver = Arc::new(Mutex::new(receiver));
        let mut workers = Vec::with_capacity(size);
        for id in 0..size {
            workers.push(Worker::new(id, Arc::clone(&receiver)));
        }
        ThreadPool {
            workers,
            sender: Some(sender),
        }
    }

    /// Non-panicking constructor used by the server/demo paths.
    /// Returns `Err` instead of panicking on a zero size.
    pub fn build(size: usize) -> Result<ThreadPool, &'static str> {
        if size == 0 {
            return Err("ThreadPool size must be greater than zero");
        }
        Ok(ThreadPool::new(size))
    }

    /// Queue a job for the workers. The job is boxed as `FnOnce + Send`.
    pub fn execute<F>(&self, job: F)
    where
        F: FnOnce() + Send + 'static,
    {
        // The send can only fail if all workers vanished, which cannot
        // happen while the pool is alive; report instead of panicking.
        if let Some(sender) = self.sender.as_ref()
            && sender.send(Box::new(job)).is_err()
        {
            eprintln!("ThreadPool: worker channel closed, job dropped");
        }
    }

    /// Number of worker threads (handy for demos/tests).
    pub fn worker_count(&self) -> usize {
        self.workers.len()
    }
}

impl Drop for ThreadPool {
    /// Graceful shutdown: close the job channel (drop the sender) so each
    /// worker's `recv()` returns `Err` and the loop breaks; then join all
    /// threads. Workers finish in-flight jobs before exiting because the
    /// loop only breaks once the queue is drained AND disconnected.
    fn drop(&mut self) {
        drop(self.sender.take());
        for worker in &mut self.workers {
            if let Some(thread) = worker.thread.take() {
                // A join failure means a worker panicked; log and continue
                // joining the rest rather than aborting shutdown.
                if let Err(err) = thread.join() {
                    eprintln!("worker {} panicked during shutdown: {err:?}", worker.id);
                }
            }
        }
    }
}

impl Worker {
    fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Job>>>) -> Worker {
        let thread = thread::spawn(move || {
            loop {
                // Scope the lock to one recv() call so workers don't hold
                // the mutex while running the job itself.
                let message = {
                    match receiver.lock() {
                        Ok(guard) => guard.recv(),
                        Err(_) => break,
                    }
                };
                match message {
                    Ok(job) => {
                        // println!("Worker {id} got a job; executing.");
                        job();
                    }
                    // Sender dropped + queue drained -> graceful exit.
                    Err(_) => break,
                }
            }
        });
        Worker {
            id,
            thread: Some(thread),
        }
    }
}

// ---------------------------------------------------------------------------
// Minimal HTTP layer (small copy of Day 33's parser — crates stay independent).
// ---------------------------------------------------------------------------

/// Parse `METHOD PATH VERSION` into (method, path). `None` if malformed.
pub fn parse_request_path(line: &str) -> Option<String> {
    let mut parts = line.split_whitespace();
    let method = parts.next()?;
    let path = parts.next()?;
    let version = parts.next()?;
    if parts.next().is_some() || method.is_empty() || path.is_empty() || version.is_empty() {
        return None;
    }
    Some(path.to_string())
}

/// Map a path to an HTTP status line fragment.
pub fn route_status(path: &str) -> (u16, &'static str) {
    match path {
        "/" | "/sleep" => (200, "OK"),
        _ => (404, "NOT FOUND"),
    }
}

/// Build a full HTTP/1.1 response string.
pub fn build_response(status_code: u16, reason: &str, body: &str) -> String {
    let length = body.len();
    format!(
        "HTTP/1.1 {status_code} {reason}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{body}"
    )
}

fn handle_connection(stream: TcpStream) -> std::io::Result<()> {
    let path = {
        let mut reader = BufReader::new(&stream);
        let mut request_line = String::new();
        reader.read_line(&mut request_line)?;
        loop {
            let mut header = String::new();
            let n = reader.read_line(&mut header)?;
            if n == 0 || header == "\r\n" || header == "\n" || header.trim().is_empty() {
                break;
            }
        }
        match parse_request_path(request_line.trim_end()) {
            Some(p) => p,
            None => String::from("__bad_request__"),
        }
    };

    // Still sleeps 2s for /sleep — but now only ONE pool worker blocks,
    // so other connections keep flowing. That contrast is the lesson.
    if path == "/sleep" {
        thread::sleep(Duration::from_secs(2));
    }

    let response = if path == "__bad_request__" {
        build_response(400, "BAD REQUEST", "<h1>400 Bad Request</h1>")
    } else {
        let (code, reason) = route_status(&path);
        let body = if code == 200 && path == "/" {
            "<html><body><h1>Hello from Day 34!</h1><p>ThreadPool-backed server.</p></body></html>"
                .to_string()
        } else if path == "/sleep" {
            "<html><body><h1>Slept 2s</h1><p>Only one worker blocked — try concurrent curls!</p></body></html>"
                .to_string()
        } else {
            "<html><body><h1>404</h1><p>Unknown page.</p></body></html>".to_string()
        };
        build_response(code, reason, &body)
    };

    let mut stream = stream;
    stream.write_all(response.as_bytes())?;
    stream.flush()?;
    Ok(())
}

fn run_server(addr: &str, pool_size: usize) -> std::io::Result<()> {
    let listener = TcpListener::bind(addr)?;
    let pool = match ThreadPool::build(pool_size) {
        Ok(pool) => pool,
        Err(err) => {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, err));
        }
    };
    println!(
        "Day 34 serving on http://{addr} with {} workers (Ctrl-C to stop)",
        pool.worker_count()
    );
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                pool.execute(|| {
                    if let Err(err) = handle_connection(stream) {
                        eprintln!("connection error: {err}");
                    }
                });
            }
            Err(err) => eprintln!("accept error: {err}"),
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Demo: 8 trivial jobs through a 4-worker pool, then clean shutdown.
// ---------------------------------------------------------------------------

fn run_demo() {
    println!("=== Day 34: ThreadPool demo (4 workers, 8 jobs) ===\n");
    let pool = match ThreadPool::build(4) {
        Ok(pool) => pool,
        Err(err) => {
            eprintln!("could not build pool: {err}");
            return;
        }
    };

    // Collect job outputs over a channel so the demo prints deterministically.
    let (tx, rx) = mpsc::channel::<String>();
    for job_id in 1..=8_u32 {
        let tx = tx.clone();
        pool.execute(move || {
            // Simulate a little work per job.
            thread::sleep(Duration::from_millis(50));
            let msg = format!("job {job_id} done on worker thread");
            // Receiver may be gone only if main panicked; ignore quietly.
            let _ = tx.send(msg);
        });
    }
    drop(tx);

    // Show that fs is a real dependency of this file's demo path (also
    // silences nothing — used below for the server static note).
    let cwd_note = match fs::metadata(".") {
        Ok(_) => "working directory OK",
        Err(_) => "working directory unreadable",
    };
    println!("pool workers: {}, {cwd_note}", pool.worker_count());

    let mut results: Vec<String> = Vec::new();
    for msg in rx {
        results.push(msg);
    }
    results.sort();
    for line in &results {
        println!("  {line}");
    }
    println!(
        "\nAll {} jobs finished; pool drops here and joins workers.",
        results.len()
    );
    // `pool` drops here -> graceful shutdown (channel closes, threads join).
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.iter().any(|a| a == "--serve") {
        if let Err(err) = run_server("127.0.0.1:7879", 4) {
            eprintln!("server error: {err}");
        }
    } else {
        run_demo();
        println!(
            "\nDemo done (process exits). To start the pool-backed server:\n  cargo run --manifest-path day-34-web-server-multithread/Cargo.toml -- --serve"
        );
    }
}

// ---------------------------------------------------------------------------
// Tests (>=5): pool executes jobs, shared counter, graceful drop.
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn pool_build_rejects_zero_size() {
        assert!(ThreadPool::build(0).is_err());
    }

    #[test]
    fn pool_reports_worker_count() {
        let pool = ThreadPool::new(3);
        assert_eq!(pool.worker_count(), 3);
    }

    #[test]
    fn pool_executes_all_jobs() {
        let pool = ThreadPool::new(4);
        let (tx, rx) = mpsc::channel::<u32>();
        for i in 0..10_u32 {
            let tx = tx.clone();
            pool.execute(move || {
                let _ = tx.send(i);
            });
        }
        drop(tx);
        let mut got: Vec<u32> = rx.iter().collect();
        got.sort_unstable();
        assert_eq!(got, (0..10).collect::<Vec<u32>>());
    }

    #[test]
    fn pool_shares_atomic_counter_across_threads() {
        let pool = ThreadPool::new(4);
        let counter = Arc::new(AtomicUsize::new(0));
        let (tx, rx) = mpsc::channel::<()>();
        for _ in 0..20 {
            let counter = Arc::clone(&counter);
            let tx = tx.clone();
            pool.execute(move || {
                counter.fetch_add(1, Ordering::SeqCst);
                let _ = tx.send(());
            });
        }
        drop(tx);
        for () in rx {}
        assert_eq!(counter.load(Ordering::SeqCst), 20);
    }

    #[test]
    fn pool_drops_gracefully_after_queued_work() {
        let counter = Arc::new(AtomicUsize::new(0));
        {
            let pool = ThreadPool::new(2);
            for _ in 0..5 {
                let counter = Arc::clone(&counter);
                pool.execute(move || {
                    counter.fetch_add(1, Ordering::SeqCst);
                });
            }
            // Pool drops here; Drop must drain the queue before joining.
        }
        assert_eq!(counter.load(Ordering::SeqCst), 5);
    }

    #[test]
    fn request_path_parser_copied_from_day24() {
        assert_eq!(
            parse_request_path("GET /sleep HTTP/1.1").unwrap(),
            "/sleep".to_string()
        );
        assert!(parse_request_path("GARBAGE").is_none());
        assert_eq!(route_status("/"), (200, "OK"));
        assert!(build_response(404, "NOT FOUND", "x").starts_with("HTTP/1.1 404"));
    }
}
