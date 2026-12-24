//! logparse — longitudinal project, Phase 1 starter (Build 1, after Day 07).
//!
//! Phase 1 deliberately does almost nothing: parse two args (`pattern`,
//! `file`), read the file once, print the matching lines, print a count.
//! Ownership, borrowed slices, and `Result` propagation are the whole
//! lesson here — see `logparse/README.md` Phase 1 tasks.
//!
//! No phase-2+ features yet: no `--since`/`--until` filters, no stats
//! struct, no output formats. Each later phase extends this exact code.

use std::env;
use std::fs;
use std::process;

/// Print matching lines and return how many there were.
///
/// Borrows `contents` instead of cloning it: the returned `&str` slices
/// point into `contents`, which `main` owns for the whole run. (Day 05.)
fn print_matches<'a>(pattern: &str, contents: &'a str) -> Vec<&'a str> {
    contents
        .lines()
        .filter(|line| line.contains(pattern))
        .collect()
}

/// Count helper, used by tests (the demo path prints via `print_matches`).
#[cfg(test)]
fn count_matches(pattern: &str, contents: &str) -> usize {
    print_matches(pattern, contents).len()
}

fn run(pattern: &str, path: &str) -> Result<usize, Box<dyn std::error::Error>> {
    // `?` propagates the io error instead of panicking — no unwrap() here.
    let contents = fs::read_to_string(path)?;
    let matches = print_matches(pattern, &contents);
    for line in &matches {
        println!("{line}");
    }
    println!("---");
    println!(
        "{} matching line(s) for {pattern:?} in {path}",
        matches.len()
    );
    Ok(matches.len())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        eprintln!("Usage: {} <pattern> <file>", args[0]);
        eprintln!("Example: logparse ERROR logparse/examples/sample.log");
        process::exit(2);
    }
    match run(&args[1], &args[2]) {
        Ok(_) => {}
        Err(e) => {
            eprintln!("Error: {e}");
            process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "INFO start\nERROR boom\nINFO ok\nERROR again\n";

    #[test]
    fn counts_exact_matches() {
        assert_eq!(count_matches("ERROR", SAMPLE), 2);
    }

    #[test]
    fn substring_matching_is_case_sensitive() {
        assert_eq!(count_matches("error", SAMPLE), 0);
        assert_eq!(count_matches("INFO", SAMPLE), 2);
    }

    #[test]
    fn no_match_counts_zero() {
        assert_eq!(count_matches("TRACE", SAMPLE), 0);
    }

    #[test]
    fn empty_contents_count_zero() {
        assert_eq!(count_matches("ERROR", ""), 0);
    }

    #[test]
    fn empty_pattern_matches_every_line() {
        // `str::contains("")` is always true — documented behaviour:
        // an empty pattern is a degenerate "match all", not an error.
        assert_eq!(count_matches("", SAMPLE), 4);
    }

    #[test]
    fn print_matches_borrows_lines_without_cloning() {
        let found = print_matches("ERROR", SAMPLE);
        assert_eq!(found, vec!["ERROR boom", "ERROR again"]);
    }
}
