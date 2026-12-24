// Day 47 — Capstone 2, part 2: run the production service.
//
//   cargo run --manifest-path day-47-capstone-service/Cargo.toml
//   cargo run --manifest-path day-47-capstone-service/Cargo.toml -- \
//     --database /tmp/tasks.db --bind 127.0.0.1:3000 --log debug
//
// Then:
//   curl -s localhost:3000/health
//   curl -s -X POST localhost:3000/tasks -H 'content-type: application/json' \
//     -d '{"title":"ship the capstone"}'
//   curl -s localhost:3000/tasks
//   curl -s -X POST localhost:3000/tasks/1/complete
//   curl -s -X DELETE localhost:3000/tasks/1 -o /dev/null -w '%{http_code}\n'

use std::error::Error;

use clap::Parser;
use day_47_capstone_service::{AppState, Config, Store, app, init_tracing};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let config = Config::parse();
    init_tracing(&config.log)?;

    let store = Store::connect(&config.database).await?;
    store.migrate().await?;

    let listener = TcpListener::bind(config.bind).await?;
    tracing::info!(address = %listener.local_addr()?, "listening");

    axum::serve(listener, app(AppState::new(store)))
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
    tracing::info!("shutdown signal received");
}
