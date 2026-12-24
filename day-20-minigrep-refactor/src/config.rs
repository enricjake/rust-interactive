// Day 20 — Minigrep refactor (config module).
// Book: Ch 12.3 (Refactoring), 12.4 (TDD search), 12.5 (env vars), 12.6 (stderr).
// Holds CLI configuration parsed from an argument iterator.

/// Parsed command-line configuration for minigrep.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Substring (or line filter) to search for.
    pub query: String,
    /// Path of the file to search.
    pub file_path: String,
    /// `true` when `IGNORE_CASE` env var is set — search is case-insensitive.
    pub ignore_case: bool,
}

impl Config {
    /// Build a `Config` from an argument iterator.
    ///
    /// Skips `argv[0]` (program name), then expects `<query> <file_path>`.
    /// Returns `Err` with a usage message when arguments are missing.
    /// `ignore_case` is derived from the `IGNORE_CASE` environment variable
    /// (any value, including empty, enables it — matching the Book).
    pub fn build(mut args: impl Iterator<Item = String>) -> Result<Config, &'static str> {
        // Discard argv[0].
        args.next();

        let query = match args.next() {
            Some(q) => q,
            None => return Err("missing <query> argument"),
        };
        let file_path = match args.next() {
            Some(p) => p,
            None => return Err("missing <file_path> argument"),
        };

        // `is_ok` converts `Result` -> `bool` without `unwrap`.
        let ignore_case = std::env::var("IGNORE_CASE").is_ok();

        Ok(Config {
            query,
            file_path,
            ignore_case,
        })
    }
}

#[cfg(test)]
mod config_tests {
    use super::*;

    #[test]
    fn build_ok_with_two_args() {
        let args = vec![
            String::from("minigrep"),
            String::from("frog"),
            String::from("poem.txt"),
        ];
        let cfg = Config::build(args.into_iter()).expect("args should parse");
        assert_eq!(cfg.query, "frog");
        assert_eq!(cfg.file_path, "poem.txt");
    }

    #[test]
    fn build_missing_file_path_errs() {
        let args = vec![String::from("minigrep"), String::from("only-query")];
        assert!(Config::build(args.into_iter()).is_err());
    }

    #[test]
    fn build_missing_all_args_errs() {
        let args = vec![String::from("minigrep")];
        assert!(Config::build(args.into_iter()).is_err());
    }
}
