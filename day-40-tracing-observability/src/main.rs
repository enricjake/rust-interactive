// Day 40 — Observability with `tracing`
//
// `println!` tells you *that* something happened. `tracing` tells you *where*,
// *for which request*, and *with what fields*:
//
//   span   -> a unit of work with fields (request id, user, order)
//   event  -> a point-in-time log inside a span
//   filter -> per-crate verbosity at runtime (`RUST_LOG`)
//   json   -> machine-readable output for log aggregation
//
// The `#[instrument]` attribute creates a span from a function's arguments and
// keeps it entered across `.await` points, which is exactly what async needs.

use std::error::Error;
use std::fmt;
use std::time::Duration;

use tracing::{Instrument, debug, error, info, info_span, instrument, warn};
use tracing_subscriber::EnvFilter;

#[derive(Debug)]
enum OrderError {
    Empty,
    TooLarge(u64),
}

impl fmt::Display for OrderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("order has no items"),
            Self::TooLarge(total) => write!(f, "order total {total} exceeds the limit"),
        }
    }
}

impl Error for OrderError {}

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("day_38_observability=debug,info"));

    if std::env::var("LOG_JSON").is_ok() {
        tracing_subscriber::fmt()
            .json()
            .with_env_filter(filter)
            .init();
    } else {
        tracing_subscriber::fmt().with_env_filter(filter).init();
    }
}

#[instrument(skip(items), fields(item_count = items.len()))]
async fn process_order(order_id: u64, items: &[&str]) -> Result<u64, OrderError> {
    if items.is_empty() {
        error!("rejecting empty order");
        return Err(OrderError::Empty);
    }

    info!("validating items");
    tokio::time::sleep(Duration::from_millis(10)).await;

    let total: u64 = items.iter().map(|item| item.len() as u64).sum();
    debug!(total, "computed total");

    if total > 100 {
        return Err(OrderError::TooLarge(total));
    }

    info!(order_id, total, "order accepted");
    Ok(total)
}

#[instrument]
async fn charge(total: u64) -> Result<(), OrderError> {
    info!("charging card");
    tokio::time::sleep(Duration::from_millis(5)).await;
    if total == 0 {
        warn!("zero-value charge");
    }
    Ok(())
}

#[tokio::main]
async fn main() {
    init_tracing();

    info!(version = env!("CARGO_PKG_VERSION"), "service starting");

    let checkout = info_span!("checkout", order_id = 42, customer = "ada");
    async {
        info!("checkout started");

        match process_order(42, &["bolt", "nut"]).await {
            Ok(total) => {
                info!(total, "order accepted");
                if let Err(error) = charge(total).await {
                    error!(%error, "charge failed");
                }
            }
            Err(error) => error!(%error, "order failed"),
        }

        match process_order(43, &[]).await {
            Ok(total) => info!(total, "unexpected success"),
            Err(error) => warn!(%error, "expected rejection"),
        }
    }
    .instrument(checkout)
    .await;

    warn!("demo finished");
    println!("\nTry RUST_LOG=trace and LOG_JSON=1 to change the output.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn process_order_sums_item_lengths() {
        let total = process_order(1, &["ab", "cde"]).await.expect("valid order");
        assert_eq!(total, 5);
    }

    #[tokio::test]
    async fn empty_order_is_rejected() {
        assert!(matches!(
            process_order(1, &[]).await,
            Err(OrderError::Empty)
        ));
    }

    #[tokio::test]
    async fn large_order_is_rejected() {
        let long = "x".repeat(101);
        assert!(matches!(
            process_order(1, &[long.as_str()]).await,
            Err(OrderError::TooLarge(101))
        ));
    }

    #[tokio::test]
    async fn charge_succeeds() {
        charge(10).await.expect("charge");
    }

    #[test]
    fn error_display_is_specific() {
        assert_eq!(OrderError::Empty.to_string(), "order has no items");
        assert_eq!(
            OrderError::TooLarge(120).to_string(),
            "order total 120 exceeds the limit"
        );
    }
}
