// Day 36 — Structured Data with Serde + serde_json (Serde docs tour)
// Concepts: Serialize/Deserialize derives, field rename/default/skip,
// nested structs + Vec, Result-based file load/save, expect-free errors.
//
// Run demo: `cargo run --manifest-path day-36-serde-json/Cargo.toml`
// Tests:    `cargo test --manifest-path day-36-serde-json/Cargo.toml`
//
// TASKS:
// 1. Model config structs with serde attributes.
// 2. Serialize to pretty JSON and deserialize back (roundtrip).
// 3. Prove missing fields fall back to defaults.
// 4. Save/load through a /tmp file with Result error handling (no unwrap/expect).

use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fs;
use std::path::Path;

// ---------------------------------------------------------------------------
// Domain model — serde attributes do the schema work.
// ---------------------------------------------------------------------------

/// JSON default for `port` when the key is missing.
fn default_port() -> u16 {
    8080
}

/// JSON default for the DB pool size.
fn default_pool_size() -> u32 {
    5
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Database {
    pub host: String,
    /// Missing `pool_size` in JSON -> `default_pool_size()`.
    #[serde(default = "default_pool_size")]
    pub pool_size: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppConfig {
    /// Renamed on the wire: Rust `app_name` <-> JSON `appName`.
    #[serde(rename = "appName")]
    pub app_name: String,
    /// Missing `port` in JSON -> 8080.
    #[serde(default = "default_port")]
    pub port: u16,
    /// Optional notes: omitted from JSON when None, defaults to None.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Missing `debug` in JSON -> false (bool::default).
    #[serde(default)]
    pub debug: bool,
    pub database: Database,
    /// Missing `tags` in JSON -> empty vec.
    #[serde(default)]
    pub tags: Vec<String>,
}

impl AppConfig {
    /// A friendly sample used by the demo and several tests.
    pub fn sample() -> Self {
        Self {
            app_name: String::from("day28-demo"),
            port: 8080,
            description: Some(String::from("serde tour")),
            debug: true,
            database: Database {
                host: String::from("localhost"),
                pool_size: 5,
            },
            tags: vec![String::from("rust"), String::from("serde")],
        }
    }
}

// ---------------------------------------------------------------------------
// Pure JSON helpers + Result-based file I/O (no unwrap/expect).
// ---------------------------------------------------------------------------

/// Serialize a config to pretty JSON.
pub fn to_json_pretty(config: &AppConfig) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(config)
}

/// Deserialize a config from a JSON string.
pub fn from_json(text: &str) -> Result<AppConfig, serde_json::Error> {
    serde_json::from_str(text)
}

/// Save a config as pretty JSON to `path`. Parent dirs are created.
pub fn save_to_file(path: &Path, config: &AppConfig) -> Result<(), Box<dyn Error>> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    let text = serde_json::to_string_pretty(config)?;
    fs::write(path, text)?;
    Ok(())
}

/// Load a config from a JSON file on disk.
pub fn load_from_file(path: &Path) -> Result<AppConfig, Box<dyn Error>> {
    let text = fs::read_to_string(path)?;
    let config: AppConfig = serde_json::from_str(&text)?;
    Ok(config)
}

// ---------------------------------------------------------------------------
// Demo entry point.
// ---------------------------------------------------------------------------

fn run_demo() -> Result<(), Box<dyn Error>> {
    println!("=== Day 36: serde + serde_json demo ===\n");

    let config = AppConfig::sample();
    let pretty = to_json_pretty(&config)?;
    println!("Serialized pretty JSON:\n{pretty}\n");

    // Missing-field defaults: this JSON omits port/pool_size/debug/tags.
    let sparse = r#"{"appName": "sparse", "database": {"host": "db.local"}}"#;
    let filled = from_json(sparse)?;
    println!(
        "Sparse JSON filled defaults -> port {}, pool_size {}, debug {}, tags {:?}",
        filled.port, filled.database.pool_size, filled.debug, filled.tags
    );

    let path = Path::new("/tmp/day28_demo.json");
    save_to_file(path, &config)?;
    let loaded = load_from_file(path)?;
    println!(
        "\nSaved to {} and reloaded: equal = {}",
        path.display(),
        loaded == config
    );
    Ok(())
}

fn main() {
    if let Err(err) = run_demo() {
        eprintln!("day-28 error: {err}");
    }
}

// ---------------------------------------------------------------------------
// Tests (>=5): roundtrip, rename, defaults, skip, file save/load.
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn json_roundtrip_preserves_value() {
        let config = AppConfig::sample();
        let text = to_json_pretty(&config).unwrap();
        let back = from_json(&text).unwrap();
        assert_eq!(back, config);
    }

    #[test]
    fn field_rename_uses_app_name_camel_case() {
        let config = AppConfig::sample();
        let value: serde_json::Value = serde_json::to_value(&config).unwrap();
        assert!(value.get("appName").is_some());
        assert!(value.get("app_name").is_none());
        let back: AppConfig = serde_json::from_value(value).unwrap();
        assert_eq!(back.app_name, "day28-demo");
    }

    #[test]
    fn missing_fields_fall_back_to_defaults() {
        let sparse = r#"{"appName": "sparse", "database": {"host": "db.local"}}"#;
        let config = from_json(sparse).unwrap();
        assert_eq!(config.port, 8080);
        assert_eq!(config.database.pool_size, 5);
        assert!(!config.debug);
        assert!(config.description.is_none());
        assert!(config.tags.is_empty());
    }

    #[test]
    fn none_description_is_skipped_on_the_wire() {
        let mut config = AppConfig::sample();
        config.description = None;
        let value: serde_json::Value = serde_json::to_value(&config).unwrap();
        assert!(value.get("description").is_none());
    }

    #[test]
    fn invalid_json_returns_error_not_panic() {
        assert!(from_json("{not json").is_err());
    }

    #[test]
    fn save_and_load_roundtrip_via_tmp_file() {
        let mut path = PathBuf::from("/tmp");
        path.push(format!("day28_test_{}.json", std::process::id()));
        let config = AppConfig::sample();
        save_to_file(&path, &config).unwrap();
        let loaded = load_from_file(&path).unwrap();
        assert_eq!(loaded, config);
        // Best-effort cleanup; a leftover file must not fail the test.
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn load_missing_file_returns_error() {
        let missing = Path::new("/tmp/__day28_definitely_missing__.json");
        assert!(load_from_file(missing).is_err());
    }
}
