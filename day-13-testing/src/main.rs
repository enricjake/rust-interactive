// Day 13 — Writing Automated Tests
//
// The Book Ch. 11. Rust's built-in test framework needs no external runner:
// - `#[cfg(test)]` + `#[test]` for unit tests (inside the same file)
// - `assert!`, `assert_eq!`, `assert_ne!` macros
// - `#[should_panic]` and `Result<T, E>` tests
// - `cargo test` runs them all.
//
// Run: `cargo test --manifest-path day-13-testing/Cargo.toml`
//      `cargo test -- --nocapture`  — show println! output

// ---------------------------------------------------------------------------
// Library-style code under test — pure functions and a small struct.
// In a real project this would be in `src/lib.rs`; here we keep one crate
// so the day remains runnable via `cargo run`.
// ---------------------------------------------------------------------------

/// Returns the shipping cost for a package weight. Expedited adds $15.
pub fn shipping_cost(weight_kg: f64, expedited: bool) -> f64 {
    if weight_kg <= 0.0 {
        panic!("weight must be positive, got {weight_kg}");
    }
    let base = weight_kg * 2.5;
    if expedited { base + 15.0 } else { base }
}

/// Returns `Some(cost)` if qty is valid, `None` if the item is unknown.
/// Demonstrates Option-returning APIs.
pub fn stock_lookup(item: &str) -> Option<u32> {
    match item {
        "widget" => Some(10),
        "gadget" => Some(5),
        "doohickey" => Some(0),
        _ => None,
    }
}

/// Case-sensitive search — extracted so it can be unit tested.
/// This is the same helper that Day 14's minigrep will use.
pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    contents
        .lines()
        .filter(|line| line.contains(query))
        .collect()
}

/// Rectangle with a correctness invariant: width/height > 0
#[derive(Debug)]
pub struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    pub fn new(width: u32, height: u32) -> Self {
        assert!(width > 0 && height > 0, "dimensions must be positive");
        Self { width, height }
    }
    pub fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
    pub fn area(&self) -> u32 {
        self.width * self.height
    }
}

// Greeter example for `assert!` with custom message
pub fn greeting(name: &str) -> String {
    format!("Hello {name}!")
}

// ---------------------------------------------------------------------------
// Main — shows runtime behavior; tests below verify correctness.
// ---------------------------------------------------------------------------
fn main() {
    println!("=== Day 13: Writing Automated Tests ===\n");
    println!(
        " Run `cargo test --manifest-path day-13-testing/Cargo.toml -- --nocapture` to see tests pass.\n"
    );

    println!(
        " shipping_cost(1.2, true) = ${:.2}",
        shipping_cost(1.2, true)
    );
    println!(" stock_lookup(\"widget\") = {:?}", stock_lookup("widget"));
    println!(
        " search(\"duct\", \"Rust:\\n safe, fast, productive.\\n Pick three.\\n Trust me.\") = {:?}",
        search(
            "duct",
            "Rust:\n safe, fast, productive.\n Pick three.\n Trust me."
        )
    );
    println!(
        " rect can_hold: {}",
        Rectangle::new(8, 7).can_hold(&Rectangle::new(5, 1))
    );

    // Tip: `cargo test` compiles with `cfg(test)`; `cargo run` does not include test code.
    println!("\n Tip: tests are not compiled into `cargo run` — they only run with `cargo test`.");
    println!(" Use `#[cfg(test)]` to keep test code out of the release binary.");
}

// ---------------------------------------------------------------------------
// Unit tests — live in the same file, behind `#[cfg(test)]` so they are
// only compiled when `cargo test` is invoked. This is the idiomatic place
// for testing private helpers.
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    // ---- Basic assertions ----
    #[test]
    fn shipping_standard() {
        // assert! with custom message: use `assert!(cond, \"msg\")` for clarity
        let cost = shipping_cost(2.0, false);
        assert!(
            (cost - 5.0).abs() < f64::EPSILON,
            "expected 5.0, got {cost}"
        );
    }

    #[test]
    fn shipping_expedited() {
        assert_eq!(shipping_cost(2.0, true), 20.0); // 2*2.5 + 15
    }

    #[test]
    fn stock_known_items() {
        assert_eq!(stock_lookup("widget"), Some(10));
        assert_eq!(stock_lookup("gadget"), Some(5));
    }

    #[test]
    fn stock_unknown_is_none() {
        assert_eq!(stock_lookup("unknown"), None);
        assert_ne!(stock_lookup("widget"), None);
    }

    // ---- should_panic ----
    #[test]
    #[should_panic(expected = "weight must be positive")]
    fn shipping_zero_weight_panics() {
        shipping_cost(0.0, false);
    }

    #[test]
    #[should_panic]
    fn rectangle_zero_width_panics() {
        Rectangle::new(0, 10);
    }

    // ---- Result-based tests (useful when testing fallible operations) ----
    #[test]
    fn search_finds_match() -> Result<(), String> {
        let query = "duct";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Duct tape.";
        let result = search(query, contents);
        if result == vec!["safe, fast, productive."] {
            Ok(())
        } else {
            Err(format!("expected one match, got {:?}", result))
        }
    }

    #[test]
    fn search_is_case_sensitive() {
        let contents = "Rust\nrust\nRUST";
        assert_eq!(search("rust", contents), vec!["rust"]);
        assert_eq!(search("Rust", contents), vec!["Rust"]);
        assert!(search("RUST", contents).contains(&"RUST"));
    }

    #[test]
    fn search_no_match_returns_empty() {
        assert!(search("nobody", "hello world").is_empty());
    }

    // ---- Struct behavior ----
    #[test]
    fn larger_can_hold_smaller() {
        let larger = Rectangle::new(8, 7);
        let smaller = Rectangle::new(5, 1);
        assert!(larger.can_hold(&smaller));
        assert!(!smaller.can_hold(&larger));
    }

    #[test]
    fn greeting_contains_name() {
        let result = greeting("Carol");
        // Custom message shows up when the assertion fails
        assert!(
            result.contains("Carol"),
            "Greeting did not contain `Carol`, value was `{result}`"
        );
    }

    // ---- Ignored / expensive test ----
    #[test]
    #[ignore]
    fn expensive_integration_like() {
        // This test is skipped by default. Run with `cargo test -- --ignored`
        // Useful for slow tests (file I/O, network, etc.)
        std::thread::sleep(std::time::Duration::from_millis(10));
        assert_eq!(2 + 2, 4);
    }

    // ---- Helper that is not a test (no #[test]) — reusable setup ----
    fn make_rects() -> (Rectangle, Rectangle) {
        (Rectangle::new(10, 10), Rectangle::new(2, 2))
    }

    #[test]
    fn helper_used_in_test() {
        let (big, small) = make_rects();
        assert!(big.can_hold(&small));
    }
}
