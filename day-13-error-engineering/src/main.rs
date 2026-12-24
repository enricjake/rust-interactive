// Day 13 — Binary side: `anyhow` for context, typed errors still matchable.
//
// The library (`src/lib.rs`) returns `InventoryError`. The binary adds context
// with `anyhow::Context` and reports the whole chain, but it can still match on
// the concrete error when it needs to react differently.

use std::error::Error as StdError;
use std::path::Path;

use anyhow::{Context, Result, bail, ensure};
use inventory::{Inventory, InventoryError, load_from, parse_quantity};

fn validate_port(port: u16) -> Result<()> {
    ensure!(port >= 1024, "port {port} is privileged (use >= 1024)");
    Ok(())
}

fn parse_mode(mode: &str) -> Result<&str> {
    match mode {
        "fast" | "safe" => Ok(mode),
        other => bail!("unknown mode `{other}` (expected fast or safe)"),
    }
}

fn run() -> Result<()> {
    println!("--- Typed errors ---");
    match parse_quantity(" 12 ") {
        Ok(value) => println!("parsed 12 -> {value}"),
        Err(error) => println!("unexpected: {error}"),
    }
    if let Err(error) = parse_quantity("many") {
        println!("message: {error}");
        let mut source = StdError::source(&error);
        while let Some(cause) = source {
            println!("  caused by: {cause}");
            source = cause.source();
        }
    }

    println!("\n--- Operations ---");
    let mut inventory = Inventory::open();
    inventory.restock("bolt", 10)?;
    inventory.restock("nut", 4)?;
    println!("shipped bolts, remaining = {}", inventory.ship("bolt", 3)?);
    for (item, quantity) in [("bolt", 100), ("washer", 1)] {
        match inventory.ship(item, quantity) {
            Ok(remaining) => println!("shipped {item}: {remaining} left"),
            Err(error) => println!("{item}: {error}"),
        }
    }
    println!("total units = {}", inventory.total());

    println!("\n--- anyhow context ---");
    let missing = Path::new(env!("CARGO_MANIFEST_DIR")).join("does-not-exist.toml");
    match load_from(&missing).context("load inventory file") {
        Ok(_) => println!("loaded"),
        Err(error) => {
            println!("report: {error:#}");
            for cause in error.chain() {
                println!("  chain: {cause}");
            }
        }
    }

    println!("\n--- ensure / bail ---");
    for port in [80, 8080] {
        match validate_port(port) {
            Ok(()) => println!("port {port} ok"),
            Err(error) => println!("port {port}: {error}"),
        }
    }
    for mode in ["fast", "turbo"] {
        match parse_mode(mode) {
            Ok(mode) => println!("mode {mode} accepted"),
            Err(error) => println!("mode {mode}: {error}"),
        }
    }

    println!("\n--- typed error still matchable at the boundary ---");
    match inventory.ship("bolt", 100) {
        Ok(_) => println!("unexpected success"),
        Err(InventoryError::InsufficientStock { available, .. }) => {
            println!("caller can react: only {available} available");
        }
        Err(other) => println!("unexpected: {other}"),
    }

    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("fatal: {error:#}");
        std::process::exit(1);
    }
}
