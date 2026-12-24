// Day 12 — Error Handling: Recoverable with `Result<T, E>` and Unrecoverable with `panic!`
//
// The Book Ch. 9. Rust has no exceptions. Two categories:
// - Unrecoverable: `panic!` — program stops, stack unwinds (or aborts).
// - Recoverable: `Result<T, E>` — value is `Ok(T)` on success or `Err(E)` on failure.

use std::fs::File;
use std::io::{self, Read};

// Custom error type to show how `?` needs `From` conversions (simplified here via Box<dyn Error>).
#[derive(Debug)]
enum StockError {
    NotFound(String),
    InvalidQuantity(i32),
}

impl std::fmt::Display for StockError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StockError::NotFound(item) => write!(f, "item '{}' not found", item),
            StockError::InvalidQuantity(q) => write!(f, "invalid quantity {}", q),
        }
    }
}
impl std::error::Error for StockError {}

fn main() {
    println!("=== Day 12: Error Handling ===\n");

    demo_panic();
    demo_option();
    demo_result_basics();
    demo_propagating();
    demo_custom_result();
    demo_when_to_panic_vs_result();
}

// ---------------------------------------------------------------------------
// 1. Unrecoverable errors — `panic!`
// ---------------------------------------------------------------------------
// (Allowed: the calls below intentionally demonstrate panic-on-unwrap
// semantics; clippy normally flags unwraps on statically-known values.)
#[allow(clippy::unnecessary_literal_unwrap)]
fn demo_panic() {
    println!("--- panic! (unrecoverable) ---");

    // `panic!` prints a message and unwinds the stack. Useful for bugs that
    // should never happen, not for routine failures.
    // Uncomment to see it crash (kept commented so `cargo run` succeeds):
    // panic!("💥 manual panic — unrecoverable bug!");

    // Many stdlib methods panic on misuse:
    // let v = vec![1, 2, 3];
    // println!("{}", v[99]); // panic: index out of bounds

    // `unwrap` / `expect` panic on Err/None — convenient in examples, risky in prod.
    let ok_val: Option<i32> = Some(42);
    println!(" Some(42).unwrap() = {}", ok_val.unwrap());

    let ok_res: Result<i32, &str> = Ok(100);
    println!(
        " Ok(100).expect(\"should be ok\") = {}",
        ok_res.expect("should be ok")
    );

    let err_res: Result<i32, &str> = Err("oops");
    println!(" Err(...).unwrap_or(0) = {}", err_res.unwrap_or(0));
    println!(
        " Err(...).unwrap_or_else(|e| e.len()) = {}",
        Err::<i32, &str>("oops").unwrap_or_else(|e| e.len() as i32)
    );

    // `expect` gives a better panic message than `unwrap` — use it when you panic intentionally.
    println!();
}

// ---------------------------------------------------------------------------
// 2. Option<T> — for "value may be absent" (not an error, just missing)
// ---------------------------------------------------------------------------
fn demo_option() {
    println!("--- Option<T> (vs Result) ---");

    // `Option` is for absence; `Result` is for failure. Both use `match`/`if let`.
    let stock = ["keyboard", "mouse"];

    // `Option` via `first` (equivalent to `get(0)`, but states the intent)
    match stock.first() {
        Some(item) => println!(" stock[0] = {item}"),
        None => println!(" stock[0] is None"),
    }
    println!(" stock.get(5) = {:?}", stock.get(5));

    // `if let` shorthand when you only care about one variant
    if let Some(first) = stock.first() {
        println!(" if let Some(first) = {first}");
    }

    // Combinators: map, unwrap_or, ok_or
    let maybe_num: Option<&str> = Some("42");
    let parsed = maybe_num.and_then(|s| s.parse::<i32>().ok());
    println!(" parsed Option: {:?}", parsed);

    // Convert Option → Result when absence should be an error
    let res: Result<&&str, &str> = stock.get(10).ok_or("out of stock");
    println!(" ok_or on None → {:?}", res);
    // Use `.copied()` if you want `Result<&str, _>` instead of `Result<&&str, _>`:
    let res2: Result<&str, &str> = stock.get(10).copied().ok_or("out of stock");
    println!(" ok_or + copied → {:?}", res2);
    println!();
}

// ---------------------------------------------------------------------------
// 3. Result<T, E> basics — match, combinators
// ---------------------------------------------------------------------------
fn parse_quantity(input: &str) -> Result<u32, std::num::ParseIntError> {
    input.trim().parse::<u32>()
}

fn demo_result_basics() {
    println!("--- Result<T, E> basics ---");

    for input in ["42", "  7 ", "abc", "-5"] {
        match parse_quantity(input) {
            Ok(n) => println!(" parse_quantity(\"{input}\") → Ok({n})"),
            Err(e) => println!(" parse_quantity(\"{input}\") → Err({e})"),
        }
    }

    // never panic via `match`; propagate or provide fallback
    let n = parse_quantity("not_a_number").unwrap_or(0);
    println!(" unwrap_or fallback: {n}");

    // `map` transforms Ok value, leaves Err untouched
    let doubled = parse_quantity("21").map(|n| n * 2);
    println!(" map double on Ok(21): {:?}", doubled);
    let failed = parse_quantity("bad").map(|n| n * 2);
    println!(" map double on Err: {:?}", failed);
    println!();
}

// ---------------------------------------------------------------------------
// 4. Propagating errors with `?` — the ergonomic early-return
// ---------------------------------------------------------------------------

// Without `?` — manual match boilerplate. (Allowed: this function exists to show
// what `?` desugars to; clippy would otherwise rewrite it with `?`.)
#[allow(clippy::question_mark)]
fn read_username_manual(path: &str) -> Result<String, io::Error> {
    let mut file = match File::open(path) {
        Ok(f) => f,
        Err(e) => return Err(e),
    };
    let mut contents = String::new();
    match file.read_to_string(&mut contents) {
        Ok(_) => Ok(contents.trim().to_string()),
        Err(e) => Err(e),
    }
}

// With `?` — `?` does: if Ok(v) → v, if Err(e) → return Err(From::from(e))
fn read_username(path: &str) -> Result<String, io::Error> {
    let mut file = File::open(path)?; // early return on Err
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    Ok(contents.trim().to_string())
}

// `?` also works with Option in functions returning Option
fn first_char_upper(s: &str) -> Option<char> {
    let first = s.chars().next()?; // returns None early if s is empty
    Some(first.to_ascii_uppercase())
}

fn demo_propagating() {
    println!("--- Propagating with `?` ---");

    // Create a temp file so the demo doesn't depend on external state.
    let tmp = "/tmp/day11_username.txt";
    std::fs::write(tmp, "dork\n").expect("write temp file failed");

    println!(
        " read_username_manual(\"{tmp}\") → {:?}",
        read_username_manual(tmp)
    );
    println!(
        " read_username(\"{tmp}\")        → {:?}",
        read_username(tmp)
    );
    println!(
        " read_username(\"/nope.txt\")    → {:?}",
        read_username("/nope.txt")
    );

    // `?` with Option
    println!(
        " first_char_upper(\"rust\") → {:?}",
        first_char_upper("rust")
    );
    println!(" first_char_upper(\"\")     → {:?}", first_char_upper(""));

    // `?` chaining with a boxed error to mix error types
    let mixed: Result<u32, Box<dyn std::error::Error>> = (|| {
        let raw = std::fs::read_to_string(tmp)?; // io::Error
        let n: u32 = raw.trim().parse::<u32>().unwrap_or(99); // ParseIntError avoided via unwrap_or
        // To show `?` across types, parse a known bad value:
        let _bad: u32 = "not_a_number".parse()?; // ParseIntError → Box<dyn Error> via `From`
        Ok(n)
    })();
    println!(" mixed error types (Box<dyn Error>): {:?}", mixed);
    println!();
}

// ---------------------------------------------------------------------------
// 5. Custom Result and `?` with user-defined errors
// ---------------------------------------------------------------------------
fn get_stock(item: &str) -> Result<u32, StockError> {
    match item {
        "widget" => Ok(10),
        "gadget" => Ok(5),
        _ => Err(StockError::NotFound(item.to_string())),
    }
}

fn ship(item: &str, qty: i32) -> Result<u32, StockError> {
    if qty <= 0 {
        return Err(StockError::InvalidQuantity(qty));
    }
    let available = get_stock(item)?; // propagate NotFound
    if qty as u32 > available {
        return Err(StockError::InvalidQuantity(qty));
    }
    Ok(available - qty as u32)
}

fn demo_custom_result() {
    println!("--- Custom errors + `?` propagation ---");

    for (item, qty) in [
        ("widget", 3),
        ("widget", 20),
        ("unknown", 1),
        ("gadget", -2),
    ] {
        match ship(item, qty) {
            Ok(remaining) => println!(" ship({item}, {qty}) → Ok(remaining={remaining})"),
            Err(e) => println!(" ship({item}, {qty}) → Err({e})"),
        }
    }
    println!();
}

// ---------------------------------------------------------------------------
// 6. When to panic vs when to return Result
// ---------------------------------------------------------------------------
fn demo_when_to_panic_vs_result() {
    println!("--- When to panic vs Result ---");
    println!(" Use panic! / expect / unwrap when:");
    println!("  • Bug / contract violation (e.g., out-of-bounds that should be impossible)");
    println!("  • Prototype / example code where failure should be loud");
    println!("  • Tests — `unwrap` is idiomatic in tests");
    println!();
    println!(" Use Result when:");
    println!("  • Failure is expected (bad user input, missing file, network error)");
    println!("  • Caller should decide how to handle the failure");
    println!("  • You want `?` propagation and composable error handling");
    println!();

    // Idiomatic: validate input and return Result, let `main` decide.
    // `main` itself could return `Result<(), Box<dyn Error>>` and use `?` at top level.
    // Example (commented, because our main returns `()`):
    // fn main() -> Result<(), Box<dyn std::error::Error>> {{
    //     let cfg = read_username("/tmp/day11_username.txt")?;
    //     println!("{cfg}");
    //     Ok(())
    // }}
    println!(" Tip: `fn main() -> Result<(), Box<dyn Error>>` lets you use `?` in main!");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_quantity_accepts_valid_input() {
        assert_eq!(parse_quantity("42").unwrap(), 42);
        assert_eq!(parse_quantity("  7 ").unwrap(), 7);
    }

    #[test]
    fn parse_quantity_rejects_invalid_input() {
        assert!(parse_quantity("abc").is_err());
        // `u32` cannot be negative.
        assert!(parse_quantity("-5").is_err());
        assert!(parse_quantity("").is_err());
    }

    #[test]
    fn ship_succeeds_with_remaining_stock() {
        assert_eq!(ship("widget", 3).unwrap(), 7);
        assert_eq!(ship("gadget", 5).unwrap(), 0);
    }

    #[test]
    fn ship_rejects_unknown_item() {
        match ship("unknown", 1) {
            Err(StockError::NotFound(item)) => assert_eq!(item, "unknown"),
            other => panic!("expected NotFound, got {other:?}"),
        }
    }

    #[test]
    fn ship_rejects_bad_quantities() {
        assert!(matches!(
            ship("widget", 0),
            Err(StockError::InvalidQuantity(0))
        ));
        assert!(matches!(
            ship("gadget", -2),
            Err(StockError::InvalidQuantity(-2))
        ));
        // More than available (widget has 10).
        assert!(matches!(
            ship("widget", 20),
            Err(StockError::InvalidQuantity(20))
        ));
    }

    #[test]
    fn first_char_upper_cases() {
        assert_eq!(first_char_upper("rust"), Some('R'));
        assert_eq!(first_char_upper("Rust"), Some('R'));
        assert_eq!(first_char_upper(""), None);
    }

    #[test]
    fn get_stock_known_and_unknown() {
        assert_eq!(get_stock("widget").unwrap(), 10);
        assert_eq!(get_stock("gadget").unwrap(), 5);
        assert!(matches!(get_stock("missing"), Err(StockError::NotFound(_))));
    }

    #[test]
    fn read_username_roundtrip_via_temp_file() {
        let path = std::env::temp_dir().join("day11_test_username.txt");
        let path_str = path.to_string_lossy().into_owned();
        std::fs::write(&path, "dork\n").expect("write temp file failed");
        assert_eq!(
            read_username(&path_str).expect("read should succeed"),
            "dork"
        );
        assert_eq!(
            read_username_manual(&path_str).expect("manual read should succeed"),
            "dork"
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn read_username_missing_file_is_err() {
        assert!(read_username("/tmp/day11_definitely_missing_xyz.txt").is_err());
        assert!(read_username_manual("/tmp/day11_definitely_missing_xyz.txt").is_err());
    }
}
