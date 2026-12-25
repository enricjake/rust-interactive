// Day 14 — I/O Project: Building a Command Line Program (Part 1)
// The Book Ch. 12 — minigrep: a tiny `grep` clone that searches a file.
//
// Day 14 focuses on the *testable* core: Config parsing + search logic.
// Day 15 will add I/O wiring, case-insensitive search, and env vars.
//
// Usage (after `cargo build`):
//   cargo run --manifest-path day-14-minigrep/Cargo.toml -- <query> <file>
//   cargo run --manifest-path day-14-minigrep/Cargo.toml -- frog poem.txt
//
// Run tests: `cargo test --manifest-path day-14-minigrep/Cargo.toml`

use std::{env, error::Error, fs};

// ---------------------------------------------------------------------------
// Config — owns the query and file path. Parses CLI args.
// ---------------------------------------------------------------------------
#[derive(Debug)]
pub struct Config {
    pub query: String,
    pub file_path: String,
    pub ignore_case: bool,
}

impl Config {
    /// Build Config from an iterator of args. Using `impl Iterator<Item=String>`
    /// makes this testable without relying on `env::args()` directly.
    ///
    /// Expected: args[0] is program name, args[1] is query, args[2] is file path.
    /// `IGNORE_CASE` env var (set to any value) enables case-insensitive search
    /// (preview for Day 15; default is case-sensitive here).
    pub fn build(mut args: impl Iterator<Item = String>) -> Result<Config, &'static str> {
        args.next(); // skip program name

        let query = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a query string"),
        };
        let file_path = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a file path"),
        };

        let ignore_case = env::var("IGNORE_CASE").is_ok();

        Ok(Config {
            query,
            file_path,
            ignore_case,
        })
    }
}

// ---------------------------------------------------------------------------
// Core logic — pure, testable, no I/O side effects
// ---------------------------------------------------------------------------

/// Case-sensitive search. Returns lines containing `query`.
pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    contents
        .lines()
        .filter(|line| line.contains(query))
        .collect()
}

/// Case-insensitive variant — lowercases both sides for comparison,
/// but returns the original line (preserving case for display).
pub fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let query = query.to_lowercase();
    contents
        .lines()
        .filter(|line| line.to_lowercase().contains(&query))
        .collect()
}

/// Orchestrates reading the file and printing matches. Returns `Result` so
/// `main` can handle errors gracefully without panicking.
pub fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(&config.file_path)?;

    let results = if config.ignore_case {
        search_case_insensitive(&config.query, &contents)
    } else {
        search(&config.query, &contents)
    };

    if results.is_empty() {
        println!(
            "No matches for \"{}\" in {}",
            config.query, config.file_path
        );
    } else {
        println!(
            "Found {} match(es) for \"{}\" in {}:",
            results.len(),
            config.query,
            config.file_path
        );
        for line in results {
            println!("{line}");
        }
    }

    Ok(())
}

// ---------------------------------------------------------------------------
// Binary entry point — minimal I/O glue, delegates to Config + run.
// `main` returns `Result` so we can use `?` and let Rust print errors.
// ---------------------------------------------------------------------------
fn main() -> Result<(), Box<dyn Error>> {
    // Create a demo file if the user runs without args — makes `cargo run` feel useful.
    // Real CLI usage still expects explicit args; this is just a friendly default.
    let demo_path = "/tmp/day14_poem.txt";
    if fs::metadata(demo_path).is_err() {
        fs::write(
            demo_path,
            "\
I'm nobody! Who are you?
Are you nobody, too?
Then there's a pair of us — don't tell!
They'd banish us, you know.

How dreary to be somebody!
How public, like a frog
To tell your name the livelong day
To an admiring bog!
",
        )?;
    }

    let args: Vec<String> = env::args().collect();
    if args.len() == 1 {
        println!("=== Day 14: minigrep (Part 1) ===\n");
        println!("No CLI args given — running a demo search for \"frog\" in a sample poem.\n");
        println!("Try: cargo run --manifest-path day-14-minigrep/Cargo.toml -- frog {demo_path}");
        println!(
            "     IGNORE_CASE=1 cargo run --manifest-path day-14-minigrep/Cargo.toml -- frog {demo_path}\n"
        );

        let config = Config {
            query: "frog".to_string(),
            file_path: demo_path.to_string(),
            ignore_case: env::var("IGNORE_CASE").is_ok(),
        };
        return run(config);
    }

    // Real CLI path
    let config = Config::build(env::args())?;
    run(config)
}

// ---------------------------------------------------------------------------
// Tests — the same tests from The Book, proving `search` works without touching disk.
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_build_ok() {
        let args = vec![
            "minigrep".to_string(),
            "query".to_string(),
            "file.txt".to_string(),
        ];
        let cfg = Config::build(args.into_iter()).unwrap();
        assert_eq!(cfg.query, "query");
        assert_eq!(cfg.file_path, "file.txt");
    }

    #[test]
    fn config_missing_query() {
        let args = vec!["minigrep".to_string()];
        assert!(Config::build(args.into_iter()).is_err());
    }

    #[test]
    fn config_missing_file_path() {
        let args = vec!["minigrep".to_string(), "only_query".to_string()];
        assert!(Config::build(args.into_iter()).is_err());
    }

    #[test]
    fn case_sensitive() {
        let query = "duct";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Duct tape.";
        assert_eq!(vec!["safe, fast, productive."], search(query, contents));
    }

    #[test]
    fn case_insensitive() {
        let query = "rUsT";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Trust me.";
        assert_eq!(
            vec!["Rust:", "Trust me."],
            search_case_insensitive(query, contents)
        );
    }

    #[test]
    fn no_results() {
        assert!(search("nobody will match this", "hello\nworld").is_empty());
    }

    #[test]
    fn run_on_missing_file_returns_err() {
        let config = Config {
            query: "hi".to_string(),
            file_path: "/tmp/__day14_nonexistent__.txt".to_string(),
            ignore_case: false,
        };
        assert!(run(config).is_err());
    }
}
