// Day 20 — Minigrep Refactor (multi-file binary)
// Book: The Rust Programming Language, Ch 12.3 (Refactoring into modules),
//       12.4 (TDD `search`), 12.5 (IGNORE_CASE env var), 12.6 (stderr + exit).
// Concepts: `mod config; mod search;` module tree, `Config::build` from an
//           args iterator, case-insensitive search via env var, `run()` with
//           `?` error propagation, `main() -> Result` with `eprintln!` +
//           `process::exit(1)` on failure, demo mode when no CLI args given.
// Run: `cargo run --manifest-path day-20-minigrep-refactor/Cargo.toml -- <query> <file>`
//      (bare `cargo run` triggers the self-contained /tmp poem demo).
//
// TASKS:
//   1. Config::build from iterator (ok + missing-args errors).
//   2. Case-sensitive `search`.
//   3. Case-insensitive search via IGNORE_CASE.
//   4. `run()` with `?` + missing-file error.
//   5. `main` error handling with eprintln! + exit(1).
//   6. Demo mode: create /tmp/day15_poem.txt if missing, search "frog".

mod config;
mod search;

use std::env;
use std::process;

use config::Config;

/// Demo poem used when the binary is run without arguments.
const DEMO_POEM: &str = "\
How dreary to be somebody!
How public, like a Frog
To tell your name the livelong day
To an admiring Bog!
The little frog sings in the bog
";

/// Path for the demo file (world-writable tmp, stable across runs).
const DEMO_PATH: &str = "/tmp/day15_poem.txt";

/// Ensure the demo poem file exists, creating it when missing.
///
/// Returns the path on success; I/O errors propagate with `?`.
fn ensure_demo_file() -> Result<String, Box<dyn std::error::Error>> {
    if std::fs::metadata(DEMO_PATH).is_err() {
        std::fs::write(DEMO_PATH, DEMO_POEM)?;
    }
    Ok(DEMO_PATH.to_string())
}

/// Entry point returning `Result` so `run()` errors propagate with `?`.
///
/// - No CLI args: demo mode — ensure `/tmp/day15_poem.txt`, search "frog".
/// - With args: parse `Config` and `run`; on error, `eprintln!` to stderr
///   and `process::exit(1)` (never `panic!` for user-facing CLI errors).
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let raw_args: Vec<String> = env::args().collect();

    // Demo mode: bare `cargo run` with no search args.
    if raw_args.len() <= 1 {
        println!("=== Day 20 — Minigrep refactor demo (no args) ===");
        let path = ensure_demo_file()?;
        println!("Created/verified demo file: {path}");
        let demo_config = Config {
            query: String::from("frog"),
            file_path: path,
            ignore_case: env::var("IGNORE_CASE").is_ok(),
        };
        println!(
            "Searching for {:?} (ignore_case={}) ...",
            demo_config.query, demo_config.ignore_case
        );
        return search::run(demo_config);
    }

    let config = Config::build(env::args()).unwrap_or_else(|err| {
        eprintln!("Argument error: {err}");
        eprintln!("Usage: {} <query> <file_path>", raw_args[0]);
        process::exit(1);
    });

    if let Err(e) = search::run(config) {
        eprintln!("Application error: {e}");
        process::exit(1);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::config::Config;
    use super::search::{run, search, search_case_insensitive};

    const POEM: &str = "How dreary to be somebody!\nHow public, like a Frog\nTo tell your name the livelong day\nTo an admiring Bog!";

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn config_ok_parses_query_and_path() {
        let cfg = Config::build(args(&["prog", "frog", "poem.txt"]).into_iter())
            .expect("valid args should build");
        assert_eq!(cfg.query, "frog");
        assert_eq!(cfg.file_path, "poem.txt");
    }

    #[test]
    fn config_missing_args_errs() {
        assert!(Config::build(args(&["prog"]).into_iter()).is_err());
        assert!(Config::build(args(&["prog", "only-query"]).into_iter()).is_err());
    }

    #[test]
    fn search_case_sensitive() {
        assert_eq!(search("Frog", POEM), vec!["How public, like a Frog"]);
    }

    #[test]
    fn search_case_insensitive_finds() {
        assert_eq!(
            search_case_insensitive("frog", POEM),
            vec!["How public, like a Frog"]
        );
    }

    #[test]
    fn search_no_results_is_empty() {
        assert!(search("xyz-no-match", POEM).is_empty());
    }

    #[test]
    fn run_missing_file_errs() {
        let cfg = Config {
            query: String::from("frog"),
            file_path: String::from("/tmp/day15_definitely_missing_xyz.txt"),
            ignore_case: false,
        };
        assert!(run(cfg).is_err());
    }

    #[test]
    fn run_existing_file_ok() {
        let path = "/tmp/day15_test_poem.txt";
        std::fs::write(path, POEM).expect("test fixture write should succeed");
        let cfg = Config {
            query: String::from("Frog"),
            file_path: String::from(path),
            ignore_case: false,
        };
        assert!(run(cfg).is_ok());
    }
}
