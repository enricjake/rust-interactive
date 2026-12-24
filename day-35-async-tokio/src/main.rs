// Day 35 — Async Rust with Tokio (Tokio docs tour)
// Concepts: #[tokio::main], spawn + JoinHandle, join!, JoinSet,
// mpsc channels, sleep timers, timeout, TCP echo server/client.
//
// Run demo: `cargo run --manifest-path day-35-async-tokio/Cargo.toml`
// Tests:    `cargo test --manifest-path day-35-async-tokio/Cargo.toml`
//
// TASKS:
// 1. Spawn concurrent tasks and await them (spawn, join!, JoinSet).
// 2. Pass messages over tokio::sync::mpsc.
// 3. Use sleep timers + timeout for deadlines.
// 4. Echo one message through a real TCP server/client pair on an
//    ephemeral (OS-assigned) port.

use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::mpsc;
use tokio::task::JoinSet;
use tokio::time::{sleep, timeout};

// ---------------------------------------------------------------------------
// Pure-ish async helpers — small, composable, testable.
// ---------------------------------------------------------------------------

/// Trivial async addition (shows async fn + .await without blocking).
pub async fn async_add(left: i32, right: i32) -> i32 {
    // Yield once so the executor actually schedules something.
    tokio::task::yield_now().await;
    left + right
}

/// Sum values concurrently, one spawned task per element.
/// Uses a JoinSet so the task count is dynamic.
pub async fn concurrent_sum(values: Vec<u32>) -> u32 {
    let mut set = JoinSet::new();
    for value in values {
        set.spawn(async move { value });
    }
    let mut total = 0_u32;
    while let Some(joined) = set.join_next().await {
        // A spawned task only fails if it panics or the runtime shuts
        // down; treat that as contributing zero and keep draining.
        match joined {
            Ok(value) => total = total.saturating_add(value),
            Err(err) => eprintln!("join error in concurrent_sum: {err}"),
        }
    }
    total
}

/// Send `count` numbered pings through an mpsc channel and collect them.
/// Demonstrates move-into-task + channel ownership handoff.
pub async fn channel_pings(count: u32) -> Vec<String> {
    let (tx, mut rx) = mpsc::channel::<String>(16);
    tokio::spawn(async move {
        for i in 0..count {
            let msg = format!("ping-{i}");
            if tx.send(msg).await.is_err() {
                break; // receiver gone; stop producing.
            }
        }
    });
    let mut out = Vec::new();
    while let Some(msg) = rx.recv().await {
        out.push(msg);
    }
    out
}

/// Return "fast" if quick work beats the deadline, else "timed-out".
/// `work_ms` and `deadline_ms` are parameters so tests stay fast (<=100ms).
pub async fn timeout_demo(work_ms: u64, deadline_ms: u64) -> &'static str {
    let work = async {
        sleep(Duration::from_millis(work_ms)).await;
        "done"
    };
    match timeout(Duration::from_millis(deadline_ms), work).await {
        Ok(_) => "fast",
        Err(_) => "timed-out",
    }
}

/// Bind a TCP echo server on an ephemeral port, send one message through a
/// client, and return what the client read back. Everything runs inside
/// this process so `cargo run` needs no external setup.
pub async fn run_echo_once(message: &str) -> std::io::Result<String> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let expected = message.to_string();

    // Server: accept exactly one connection, echo one read back.
    let server = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await?;
        let mut buf = vec![0_u8; 1024];
        let n = socket.read(&mut buf).await?;
        socket.write_all(&buf[..n]).await?;
        socket.flush().await?;
        Ok::<(), std::io::Error>(())
    });

    // Client: connect, write, read the echo.
    let mut client = tokio::net::TcpStream::connect(addr).await?;
    client.write_all(expected.as_bytes()).await?;
    client.flush().await?;
    // Signal EOF on the write side so the server's read can finish.
    client.shutdown().await?;
    let mut reply = Vec::new();
    client.read_to_end(&mut reply).await?;

    // Propagate a server-side I/O failure, if any.
    match server.await {
        Ok(Ok(())) => {}
        Ok(Err(err)) => return Err(err),
        Err(err) => {
            return Err(std::io::Error::other(err.to_string()));
        }
    }

    match String::from_utf8(reply) {
        Ok(text) => Ok(text),
        Err(err) => Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            err.to_string(),
        )),
    }
}

// ---------------------------------------------------------------------------
// Demo entry point.
// ---------------------------------------------------------------------------

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Day 35: async Tokio demo ===\n");

    // 1. spawn + await a single task.
    let handle = tokio::spawn(async_add(20, 22));
    let sum = match handle.await {
        Ok(value) => value,
        Err(err) => {
            eprintln!("spawned task failed: {err}");
            0
        }
    };
    println!("spawned async_add(20, 22) = {sum}");

    // 2. join! two futures concurrently (both sleep, total ~60ms not ~110ms).
    let (a, b) = tokio::join!(async_add(1, 2), async_add(10, 20));
    println!("join!(1+2, 10+20) = ({a}, {b})");

    // 3. JoinSet-based concurrent sum.
    let total = concurrent_sum(vec![1, 2, 3, 4, 5]).await;
    println!("concurrent_sum(1..=5) = {total}");

    // 4. mpsc channel demo.
    let pings = channel_pings(3).await;
    println!("channel pings: {}", pings.join(", "));

    // 5. timers + timeout demo.
    let fast = timeout_demo(10, 100).await;
    let slow = timeout_demo(100, 10).await;
    println!("timeout_demo(fast work) = {fast}, timeout_demo(slow work) = {slow}");

    // 6. TCP echo demo on an ephemeral port.
    match run_echo_once("hello-tokio").await {
        Ok(echo) => println!("tcp echo roundtrip: {echo:?}"),
        Err(err) => eprintln!("tcp echo failed: {err}"),
    }

    println!("\nDemo done. Try `cargo test --manifest-path day-35-async-tokio/Cargo.toml`.");
    Ok(())
}

// ---------------------------------------------------------------------------
// Tests (>=4 tokio tests, each fast with <=100ms sleeps).
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn adds_async() {
        assert_eq!(async_add(2, 3).await, 5);
    }

    #[tokio::test]
    async fn sums_concurrently() {
        assert_eq!(concurrent_sum(vec![1, 2, 3, 4]).await, 10);
        assert_eq!(concurrent_sum(Vec::new()).await, 0);
    }

    #[tokio::test]
    async fn channels_deliver_ordered_pings() {
        assert_eq!(channel_pings(3).await, vec!["ping-0", "ping-1", "ping-2"]);
    }

    #[tokio::test]
    async fn timeouts_behave() {
        assert_eq!(timeout_demo(5, 100).await, "fast");
        assert_eq!(timeout_demo(100, 5).await, "timed-out");
    }

    #[tokio::test]
    async fn echo_roundtrips_one_message() {
        let back = run_echo_once("ping").await.unwrap();
        assert_eq!(back, "ping");
    }

    #[tokio::test]
    async fn join_macro_runs_concurrently() {
        let (a, b) = tokio::join!(async_add(1, 1), async_add(2, 2));
        assert_eq!((a, b), (2, 4));
    }
}
