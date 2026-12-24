use std::net::SocketAddr;
use std::path::PathBuf;

use clap::Parser;

/// Parsed once at startup. Environment variables are the fallback for every flag.
#[derive(Debug, Clone, Parser)]
#[command(
    name = "taskd",
    version,
    about = "Task service — the Day 47 capstone",
    long_about = "A small production-style HTTP service: axum + sqlx + tracing + clap."
)]
pub struct Config {
    /// Address to bind.
    #[arg(long, env = "TASKD_BIND", default_value = "127.0.0.1:3000")]
    pub bind: SocketAddr,

    /// SQLite database file.
    #[arg(long, env = "TASKD_DB", default_value = "tasks.db")]
    pub database: PathBuf,

    /// Tracing filter, for example `info` or `taskd=debug`.
    #[arg(long, env = "TASKD_LOG", default_value = "info")]
    pub log: String,
}
