// Day 03 — Functions & Control Flow
// Book: The Rust Programming Language, Ch 3.3 (Functions), 3.4 (Comments
//       — see inline docs), 3.5 (Control Flow: if / loop / while / for).
// Concepts: fn params & return values, expressions vs statements, `if/else`,
//           `loop` with break value, `while`, `for`, iterative Fibonacci,
//           Fahrenheit-to-Celsius converter, first-word-style string slice.
// Run: `cargo run --manifest-path day-03-functions-control-flow/Cargo.toml`
//
// TASKS:
//   1. Fibonacci (iterative) — `fibonacci(n) -> u64`.
//   2. F-to-C converter — `fahrenheit_to_celsius(f: f64) -> f64`.
//   3. First-word slice fn — `first_word(s: &str) -> &str`.
//   4. `loop` with break value — `loop_with_break_value(limit) -> u32`.
//   5. `while` countdown + `for` summation helpers.

/// Task 1 — Iterative Fibonacci.
///
/// `fibonacci(0) == 0`, `fibonacci(1) == 1`, then each term is the sum of
/// the previous two. Iterative (O(n) time, O(1) space) — no recursion.
#[must_use]
pub fn fibonacci(n: u32) -> u64 {
    // `match` on the base cases is an *expression* returning a value.
    match n {
        0 => 0,
        1 => 1,
        _ => {
            let mut prev: u64 = 0;
            let mut curr: u64 = 1;
            // `for` over a range; loop body is a statement sequence.
            for _ in 2..=n {
                let next = prev + curr;
                prev = curr;
                curr = next;
            }
            curr
        }
    }
}

/// Task 2 — Fahrenheit to Celsius converter.
///
/// Formula: C = (F − 32) × 5 / 9. Pure function over `f64`.
#[must_use]
pub fn fahrenheit_to_celsius(f: f64) -> f64 {
    (f - 32.0) * 5.0 / 9.0
}

/// Task 3 — First-word-style slice fn.
///
/// Returns a borrow into `s` up to the first ASCII space, or the whole
/// string when there is no space. Lifetime elision ties the output
/// lifetime to the input borrow.
#[must_use]
pub fn first_word(s: &str) -> &str {
    // `find` returns `Option<usize>`; fall back to the full length.
    let end = s.find(' ').unwrap_or(s.len());
    &s[..end]
}

/// Task 4 — `loop` with a break value.
///
/// Spins a `loop`, doubling a counter until it exceeds `limit`, then
/// `break`s *with* the value — proving `loop` is an expression.
#[must_use]
pub fn loop_with_break_value(limit: u32) -> u32 {
    let mut counter = 1_u32;
    loop {
        counter *= 2;
        if counter > limit {
            break counter;
        }
    }
}

/// Task 5a — `while` countdown helper.
///
/// Counts down from `start` to 1, collecting each step. Demonstrates a
/// condition-driven `while` loop (use when the trip count is unknown).
#[must_use]
pub fn countdown_while(start: u32) -> Vec<u32> {
    let mut remaining = start;
    let mut steps = Vec::new();
    while remaining > 0 {
        steps.push(remaining);
        remaining -= 1;
    }
    steps
}

/// Task 5b — `for` summation helper.
///
/// Sums `1..=n` with a `for` loop over a range (preferred when iterating
/// a known collection or range — safer than manual indexing).
#[must_use]
pub fn sum_for(n: u32) -> u32 {
    let mut total = 0;
    for i in 1..=n {
        total += i;
    }
    total
}

/// `if/else` demo helper: classifies a number. An `if` used as an
/// expression — each arm evaluates to a `&'static str`.
#[must_use]
pub fn describe_number(n: i32) -> &'static str {
    if n < 0 {
        "negative"
    } else if n == 0 {
        "zero"
    } else if n % 2 == 0 {
        "positive even"
    } else {
        "positive odd"
    }
}

fn main() {
    println!("=== Day 03 — Functions & Control Flow (Ch 3.3-3.5) ===\n");

    // --- Expressions vs statements --------------------------------------
    // Statements end with `;` and return `()`. Expressions evaluate to a
    // value — the trailing expression (no `;`) is the return value.
    println!("--- Expressions vs statements ---");
    println!(
        "fibonacci(10) = {} (expression tail returns the value)",
        fibonacci(10)
    );

    // --- Fibonacci -------------------------------------------------------
    println!("\n--- Fibonacci (iterative) ---");
    for n in 0..=10 {
        println!("fib({n}) = {}", fibonacci(n));
    }

    // --- F-to-C converter ------------------------------------------------
    println!("\n--- Fahrenheit -> Celsius ---");
    for f in [32.0, 68.0, 100.0, 212.0] {
        println!("{f:.1}°F = {:.2}°C", fahrenheit_to_celsius(f));
    }

    // --- First word slice ------------------------------------------------
    println!("\n--- First-word slice ---");
    for s in ["hello world", "single", "", "leading space"] {
        println!("first_word({s:?}) = {:?}", first_word(s));
    }

    // --- if / else -------------------------------------------------------
    println!("\n--- if/else classification ---");
    for n in [-3, 0, 4, 7] {
        println!("{n} is {}", describe_number(n));
    }

    // --- loop with break value -------------------------------------------
    println!("\n--- loop with break value ---");
    println!("doubling past 10 gives {}", loop_with_break_value(10));

    // --- while ------------------------------------------------------------
    println!("\n--- while countdown from 5 ---");
    println!("{:?}", countdown_while(5));

    // --- for ---------------------------------------------------------------
    println!("\n--- for summation ---");
    println!("sum 1..=100 = {}", sum_for(100));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fib_base_cases() {
        assert_eq!(fibonacci(0), 0);
        assert_eq!(fibonacci(1), 1);
    }

    #[test]
    fn fib_known_values() {
        assert_eq!(fibonacci(2), 1);
        assert_eq!(fibonacci(10), 55);
        assert_eq!(fibonacci(20), 6_765);
    }

    #[test]
    fn freezing_and_boiling_points() {
        assert!((fahrenheit_to_celsius(32.0) - 0.0).abs() < f64::EPSILON);
        assert!((fahrenheit_to_celsius(212.0) - 100.0).abs() < f64::EPSILON);
    }

    #[test]
    fn body_temp_conversion() {
        // 98.6°F ≈ 37°C
        assert!((fahrenheit_to_celsius(98.6) - 37.0).abs() < 0.01);
    }

    #[test]
    fn first_word_cases() {
        assert_eq!(first_word("hello world"), "hello");
        assert_eq!(first_word("single"), "single");
        assert_eq!(first_word(""), "");
        assert_eq!(first_word("a b c"), "a");
    }

    #[test]
    fn loop_break_value_doubles_past_limit() {
        assert_eq!(loop_with_break_value(10), 16);
        assert_eq!(loop_with_break_value(1), 2);
    }

    #[test]
    fn countdown_collects_descending() {
        assert_eq!(countdown_while(3), vec![3, 2, 1]);
        assert!(countdown_while(0).is_empty());
    }

    #[test]
    fn for_sum_matches_formula() {
        assert_eq!(sum_for(100), 5_050);
        assert_eq!(sum_for(0), 0);
    }

    #[test]
    fn describe_number_branches() {
        assert_eq!(describe_number(-5), "negative");
        assert_eq!(describe_number(0), "zero");
        assert_eq!(describe_number(4), "positive even");
        assert_eq!(describe_number(7), "positive odd");
    }
}
