// Day 15 — Minigrep refactor (search module).
// Book: Ch 12.4 (TDD `search`), 12.5 (case-insensitive), 12.6 (`run` + `?`).
// Pure line-filter functions plus the fallible `run` entry point.

use crate::config::Config;

/// Case-sensitive search: lines containing `query` verbatim.
///
/// Returns borrowed line slices, so no allocation beyond the `Vec`.
#[must_use]
pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    contents
        .lines()
        .filter(|line| line.contains(query))
        .collect()
}

/// Case-insensitive search: lowercases both sides per line.
///
/// (The Book's O(n) lowercase-per-line approach — simple and correct.)
#[must_use]
pub fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let lowered_query = query.to_lowercase();
    contents
        .lines()
        .filter(|line| line.to_lowercase().contains(&lowered_query))
        .collect()
}

/// Run the search: read the file, pick the search flavour from the config,
/// and print each matching line. The `?` operator propagates I/O errors to
/// the caller (`main`), which reports them on stderr.
pub fn run(config: Config) -> Result<(), Box<dyn std::error::Error>> {
    let contents = std::fs::read_to_string(&config.file_path)?;

    let results = if config.ignore_case {
        search_case_insensitive(&config.query, &contents)
    } else {
        search(&config.query, &contents)
    };

    for line in results {
        println!("{line}");
    }
    Ok(())
}

#[cfg(test)]
mod search_tests {
    use super::*;

    const POEM: &str = "How dreary to be somebody!\nHow public, like a Frog\nTo tell your name the livelong day\nTo an admiring Bog!";

    #[test]
    fn case_sensitive_finds_exact() {
        assert_eq!(search("Frog", POEM), vec!["How public, like a Frog"]);
    }

    #[test]
    fn case_sensitive_respects_case() {
        // Lowercase "frog" does NOT match capitalized "Frog".
        assert!(search("frog", POEM).is_empty());
    }

    #[test]
    fn case_insensitive_matches_either_case() {
        assert_eq!(
            search_case_insensitive("frog", POEM),
            vec!["How public, like a Frog"]
        );
        assert_eq!(
            search_case_insensitive("FROG", POEM),
            vec!["How public, like a Frog"]
        );
    }

    #[test]
    fn no_results_is_empty_vec() {
        assert!(search("nematode", POEM).is_empty());
        assert!(search_case_insensitive("nematode", POEM).is_empty());
    }
}
