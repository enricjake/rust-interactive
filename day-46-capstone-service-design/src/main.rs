// Day 46 — Capstone 2, part 1: demo the configuration + data layer.
//
// Run:
//   cargo run --manifest-path day-46-capstone-service-design/Cargo.toml
//   cargo run --manifest-path day-46-capstone-service-design/Cargo.toml -- --log debug
//
// The demo uses an in-memory database, so it never leaves a file behind.

use clap::Parser;
use day_46_capstone_service_design::{Config, Store, init_tracing};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let config = Config::parse();
    init_tracing(&config.log)?;

    println!("--- Configuration ---");
    println!("bind     = {}", config.bind);
    println!("database = {}", config.database.display());
    println!("log      = {}", config.log);

    let store = Store::in_memory().await?;
    store.migrate().await?;

    println!("\n--- Data layer ---");
    let design = store.create("design the service").await?;
    let build = store.create("build the service").await?;
    println!("created  = {design:?}");
    println!("created  = {build:?}");
    println!("count    = {}", store.count().await?);

    let completed = store.complete(design.id).await?;
    println!("completed = {completed:?}");
    println!("get 1     = {:?}", store.get(1).await?);
    println!("list      = {:?}", store.list().await?);

    store.delete(build.id).await?;
    println!("after delete, count = {}", store.count().await?);

    println!("\n--- Next ---");
    println!("Day 47 wraps this layer in axum and serves it over HTTP.");

    Ok(())
}
