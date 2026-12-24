// Day 37 — Async Patterns: Channels, Shutdown, Supervision
//
// Day 36 explained the machinery. This day uses it to build the patterns every
// async service needs:
//
//   mpsc         -> work queue with backpressure
//   broadcast    -> fan-out to many subscribers
//   watch        -> graceful shutdown signal
//   Semaphore    -> bounded concurrency
//   JoinSet      -> supervised task group
//   spawn_blocking -> keep CPU work off the async runtime
//   retry        -> transient-failure handling

use std::future::Future;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use tokio::sync::{Semaphore, broadcast, mpsc, watch};
use tokio::task::JoinSet;

// ---------------------------------------------------------------------------
// 1. Worker that exits on a watch signal
// ---------------------------------------------------------------------------

async fn worker(id: u32, mut shutdown: watch::Receiver<bool>) {
    loop {
        tokio::select! {
            result = shutdown.changed() => {
                // `changed()` errors when the sender is dropped: also a stop.
                if result.is_err() || *shutdown.borrow() {
                    break;
                }
            }
            _ = tokio::time::sleep(Duration::from_millis(10)) => {
                println!("  worker {id} tick");
            }
        }
    }
    println!("  worker {id} stopped");
}

// ---------------------------------------------------------------------------
// 2. Retry with a bounded number of attempts
// ---------------------------------------------------------------------------

async fn retry<F, Fut, T, E>(mut operation: F, max_attempts: u32) -> Result<T, E>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<T, E>>,
{
    assert!(max_attempts > 0, "max_attempts must be positive");

    let mut attempt = 0;
    loop {
        attempt += 1;
        match operation().await {
            Ok(value) => return Ok(value),
            Err(error) if attempt >= max_attempts => return Err(error),
            Err(_) => tokio::time::sleep(Duration::from_millis(5)).await,
        }
    }
}

// ---------------------------------------------------------------------------
// Demo
// ---------------------------------------------------------------------------

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("--- mpsc + backpressure ---");
    let (producer, mut consumer) = mpsc::channel::<u32>(2);
    let sender = tokio::spawn(async move {
        for id in 0..5 {
            // With capacity 2 this `.await` blocks when the consumer is slow.
            producer.send(id).await.expect("receiver alive");
            println!("  sent {id}");
        }
    });
    let mut received = Vec::new();
    while let Some(id) = consumer.recv().await {
        received.push(id);
    }
    sender.await?;
    println!("received = {received:?}");

    println!("\n--- broadcast ---");
    let (events, _keep_alive) = broadcast::channel::<&str>(8);
    let mut first = events.subscribe();
    let mut second = events.subscribe();
    events.send("deploy")?;
    println!("first  = {}", first.recv().await?);
    println!("second = {}", second.recv().await?);

    println!("\n--- watch shutdown ---");
    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let mut workers = JoinSet::new();
    for id in 0..2 {
        workers.spawn(worker(id, shutdown_rx.clone()));
    }
    tokio::time::sleep(Duration::from_millis(35)).await;
    shutdown_tx.send(true)?;
    while let Some(result) = workers.join_next().await {
        result?;
    }

    println!("\n--- Semaphore ---");
    let permits = Arc::new(Semaphore::new(2));
    let current = Arc::new(AtomicUsize::new(0));
    let peak = Arc::new(AtomicUsize::new(0));
    let mut tasks = JoinSet::new();
    for id in 0..6 {
        let permits = Arc::clone(&permits);
        let current = Arc::clone(&current);
        let peak = Arc::clone(&peak);
        tasks.spawn(async move {
            let _permit = permits.acquire().await.expect("semaphore open");
            let now = current.fetch_add(1, Ordering::SeqCst) + 1;
            peak.fetch_max(now, Ordering::SeqCst);
            tokio::time::sleep(Duration::from_millis(10)).await;
            current.fetch_sub(1, Ordering::SeqCst);
            id
        });
    }
    let mut ids = Vec::new();
    while let Some(result) = tasks.join_next().await {
        ids.push(result?);
    }
    ids.sort_unstable();
    println!(
        "completed = {ids:?}, peak concurrency = {}",
        peak.load(Ordering::SeqCst)
    );

    println!("\n--- JoinSet ---");
    let mut set = JoinSet::new();
    for id in 1..=5 {
        set.spawn(async move { id * 10 });
    }
    let mut values = Vec::new();
    while let Some(result) = set.join_next().await {
        values.push(result?);
    }
    values.sort_unstable();
    println!("values = {values:?}");

    println!("\n--- spawn_blocking ---");
    let sum = tokio::task::spawn_blocking(|| (0..100_000_u64).sum::<u64>()).await?;
    println!("sum = {sum}");

    println!("\n--- retry ---");
    let mut attempts = 0;
    let result = retry(
        || {
            attempts += 1;
            let current = attempts;
            async move {
                if current < 3 {
                    Err(format!("transient failure {current}"))
                } else {
                    Ok(current)
                }
            }
        },
        5,
    )
    .await;
    println!("retry result = {result:?} after {attempts} attempts");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn mpsc_preserves_order() {
        let (tx, mut rx) = mpsc::channel(2);
        tokio::spawn(async move {
            for id in 0..5 {
                tx.send(id).await.expect("receiver alive");
            }
        });

        let mut received = Vec::new();
        while let Some(id) = rx.recv().await {
            received.push(id);
        }
        assert_eq!(received, vec![0, 1, 2, 3, 4]);
    }

    #[tokio::test]
    async fn broadcast_reaches_every_subscriber() {
        let (tx, _keep_alive) = broadcast::channel(8);
        let mut first = tx.subscribe();
        let mut second = tx.subscribe();
        tx.send(7).expect("subscribers alive");
        assert_eq!(first.recv().await.expect("first"), 7);
        assert_eq!(second.recv().await.expect("second"), 7);
    }

    #[tokio::test]
    async fn watch_shutdown_stops_workers() {
        let (tx, rx) = watch::channel(false);
        let mut set = JoinSet::new();
        for id in 0..2 {
            set.spawn(worker(id, rx.clone()));
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
        tx.send(true).expect("workers alive");

        let finished = tokio::time::timeout(Duration::from_secs(1), async {
            while let Some(result) = set.join_next().await {
                result.expect("worker did not panic");
            }
        })
        .await;
        assert!(finished.is_ok());
    }

    #[tokio::test]
    async fn semaphore_bounds_concurrency() {
        let permits = Arc::new(Semaphore::new(2));
        let current = Arc::new(AtomicUsize::new(0));
        let peak = Arc::new(AtomicUsize::new(0));
        let mut set = JoinSet::new();

        for _ in 0..6 {
            let permits = Arc::clone(&permits);
            let current = Arc::clone(&current);
            let peak = Arc::clone(&peak);
            set.spawn(async move {
                let _permit = permits.acquire().await.expect("semaphore open");
                let now = current.fetch_add(1, Ordering::SeqCst) + 1;
                peak.fetch_max(now, Ordering::SeqCst);
                tokio::time::sleep(Duration::from_millis(5)).await;
                current.fetch_sub(1, Ordering::SeqCst);
            });
        }

        while let Some(result) = set.join_next().await {
            result.expect("task did not panic");
        }
        assert_eq!(peak.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn joinset_collects_results() {
        let mut set = JoinSet::new();
        for id in 1..=5 {
            set.spawn(async move { id * 10 });
        }
        let mut values = Vec::new();
        while let Some(result) = set.join_next().await {
            values.push(result.expect("task did not panic"));
        }
        values.sort_unstable();
        assert_eq!(values, vec![10, 20, 30, 40, 50]);
    }

    #[tokio::test]
    async fn spawn_blocking_returns_a_value() {
        let sum = tokio::task::spawn_blocking(|| (1..=100).sum::<u64>())
            .await
            .expect("blocking task did not panic");
        assert_eq!(sum, 5050);
    }

    #[tokio::test]
    async fn retry_succeeds_after_transient_failures() {
        let mut attempts = 0;
        let result = retry(
            || {
                attempts += 1;
                let current = attempts;
                async move {
                    if current < 3 {
                        Err(current)
                    } else {
                        Ok(current)
                    }
                }
            },
            5,
        )
        .await;
        assert_eq!(result, Ok(3));
    }

    #[tokio::test]
    async fn retry_gives_up_at_the_limit() {
        let mut attempts = 0;
        let result = retry(
            || {
                attempts += 1;
                async move { Err::<u32, _>(attempts) }
            },
            3,
        )
        .await;
        assert_eq!(result, Err(3));
    }
}
