// Day 36 — Async Internals: `Future`, `Pin`, `Stream`
//
// Day 35 used `async`/`await` as syntax. This day opens the box:
//
//   Future  -> a state machine with `poll(self: Pin<&mut Self>, cx) -> Poll<T>`
//   Pin     -> a pointer that promises the pointee will not move
//   Waker   -> how a future tells the executor "poll me again"
//   Stream  -> the async analogue of Iterator (`poll_next`)
//
// You do not need to hand-write futures often, but you cannot read `tokio`,
// `axum`, or `sqlx` internals without understanding this layer.

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;

use futures::stream::{self, StreamExt};

// ---------------------------------------------------------------------------
// 1. A hand-written Future
// ---------------------------------------------------------------------------
// `Countdown` is a tiny state machine: each poll decrements the counter and
// wakes itself. A real timer would register the waker with the OS/reactor and
// return `Pending` without spinning.

struct Countdown {
    remaining: u8,
}

impl Future for Countdown {
    type Output = &'static str;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.remaining == 0 {
            Poll::Ready("liftoff")
        } else {
            self.remaining -= 1;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

// ---------------------------------------------------------------------------
// 2. Yield once: the simplest cooperative future
// ---------------------------------------------------------------------------

struct YieldNow {
    yielded: bool,
}

impl Future for YieldNow {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.yielded {
            Poll::Ready(())
        } else {
            self.yielded = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

// ---------------------------------------------------------------------------
// 3. `async fn` in a trait (stable since Rust 1.75)
// ---------------------------------------------------------------------------
// This is *not* dyn-compatible: every implementor has a different anonymous
// future type. Use a boxed future (`Pin<Box<dyn Future>>`) or the
// `async-trait` crate when you need `dyn`.

trait Fetcher {
    async fn fetch(&self, id: u32) -> String;
}

struct StaticFetcher;

impl Fetcher for StaticFetcher {
    async fn fetch(&self, id: u32) -> String {
        tokio::time::sleep(Duration::from_millis(5)).await;
        format!("item-{id}")
    }
}

// ---------------------------------------------------------------------------
// Demo
// ---------------------------------------------------------------------------

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("--- Hand-written Future ---");
    println!("countdown = {}", Countdown { remaining: 3 }.await);

    println!("\n--- YieldNow ---");
    YieldNow { yielded: false }.await;
    println!("yielded once");

    println!("\n--- async fn in a trait ---");
    let fetcher = StaticFetcher;
    println!("fetched = {}", fetcher.fetch(7).await);

    println!("\n--- join / spawn ---");
    let (left, right) = tokio::join!(async { 1 }, async { 2 });
    println!("join = ({left}, {right})");
    let handle = tokio::spawn(async { 21 * 2 });
    println!("spawn = {}", handle.await?);

    println!("\n--- select ---");
    tokio::select! {
        _ = tokio::time::sleep(Duration::from_millis(10)) => println!("fast timer won"),
        _ = tokio::time::sleep(Duration::from_millis(50)) => println!("slow timer won"),
    }

    println!("\n--- Stream ---");
    let doubled: Vec<i32> = stream::iter(1..=5).map(|value| value * 2).collect().await;
    println!("doubled = {doubled:?}");

    println!("\n--- Pin ---");
    let boxed: Pin<Box<dyn Future<Output = u32>>> = Box::pin(async { 42 });
    println!("boxed future = {}", boxed.await);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn countdown_reaches_zero() {
        assert_eq!(Countdown { remaining: 3 }.await, "liftoff");
        assert_eq!(Countdown { remaining: 0 }.await, "liftoff");
    }

    #[tokio::test]
    async fn yield_now_completes() {
        YieldNow { yielded: false }.await;
    }

    #[tokio::test]
    async fn trait_async_fn_returns_a_value() {
        assert_eq!(StaticFetcher.fetch(1).await, "item-1");
    }

    #[tokio::test]
    async fn join_preserves_order() {
        let (left, right) = tokio::join!(async { "a" }, async { "b" });
        assert_eq!((left, right), ("a", "b"));
    }

    #[tokio::test]
    async fn spawn_returns_the_value() {
        let handle = tokio::spawn(async { 21 * 2 });
        assert_eq!(handle.await.expect("task did not panic"), 42);
    }

    #[tokio::test]
    async fn stream_maps_and_collects() {
        let doubled: Vec<i32> = stream::iter(1..=3).map(|value| value * 2).collect().await;
        assert_eq!(doubled, vec![2, 4, 6]);
    }

    #[tokio::test]
    async fn select_returns_the_fast_branch() {
        let winner = tokio::select! {
            _ = tokio::time::sleep(Duration::from_millis(5)) => "fast",
            _ = tokio::time::sleep(Duration::from_millis(100)) => "slow",
        };
        assert_eq!(winner, "fast");
    }
}
