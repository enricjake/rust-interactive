// Day 02 — Variables, Mutability & Data Types
// Book: The Rust Programming Language, Ch 3.1 (Variables & Mutability)
//       and Ch 3.2 (Data Types: scalar + compound).
// Concepts: `let` vs `mut`, shadowing, `const`, scalar types
//           (integer / float / bool / char), compound types (tuple / array),
//           type annotations, string -> number parsing with shadowing.
// Run: `cargo run --manifest-path day-02-variables-types/Cargo.toml`
//
// TASKS:
//   1. Shadowing chain — build a value through successive `let` shadows.
//   2. `const` vs `let` — contrast compile-time constants with runtime bindings.
//   3. Tuple destructure fn — destructure a tuple inside a function.
//   4. Array bounds-safe access fn — return `Option` instead of panicking.
//   5. String -> number parse fn — return `Result` for invalid input.

// A compile-time constant: always immutable, must be type-annotated,
// evaluated at compile time. Naming convention is SCREAMING_SNAKE_CASE.
const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;

/// Task 1 — Shadowing chain.
///
/// Each `let x = ...` creates a *new* variable that shadows the previous
/// one (rather than mutating it). Shadowing even allows changing the type,
/// which `mut` does not permit.
#[must_use]
pub fn shadowing_chain() -> i32 {
    let x = 5;
    let x = x + 1; // shadows: 6
    let x = x * 2; // shadows again: 12
    x
}

/// Task 2 — `const` vs `let`.
///
/// Returns the constant together with a runtime-computed `let` binding so
/// callers can see the difference: `const` is inlined at compile time,
/// `let` lives at runtime (and may be `mut`).
#[must_use]
pub fn const_vs_let(hours: u32) -> (u32, u32) {
    // `let` binding computed at runtime from the argument.
    let seconds = hours * 60 * 60;
    (THREE_HOURS_IN_SECONDS, seconds)
}

/// Task 3 — Tuple destructure fn.
///
/// Takes the Book's canonical `(i32, f64, u8)` tuple, destructures it with
/// `let (x, y, z) = tup;`, and returns a human-readable summary.
#[must_use]
pub fn describe_tuple(tup: (i32, f64, u8)) -> String {
    // Destructuring binds each element to its own variable in one step.
    let (x, y, z) = tup;
    format!("int={x}, float={y}, byte={z}")
}

/// Task 4 — Array bounds-safe access fn.
///
/// Indexing (`arr[i]`) panics out of bounds. `.get(i)` returns `Option`,
/// so callers handle the missing case explicitly.
#[must_use]
pub fn safe_array_access(arr: &[i32], index: usize) -> Option<i32> {
    // `.copied()` turns `Option<&i32>` into `Option<i32>` (i32 is `Copy`).
    arr.get(index).copied()
}

/// Task 5 — String -> number parse fn.
///
/// `str::parse` returns `Result`, forcing the caller to handle garbage
/// input instead of crashing. No `unwrap`/`expect` here — errors propagate.
pub fn parse_number(s: &str) -> Result<i32, std::num::ParseIntError> {
    s.trim().parse::<i32>()
}

fn main() {
    println!("=== Day 02 — Variables, Mutability & Types (Ch 3.1-3.2) ===\n");

    // --- Mutability -----------------------------------------------------
    // Variables are immutable by default; add `mut` to opt into mutation.
    let immutable = 10;
    let mut mutable = 20;
    mutable += 5;
    println!("immutable = {immutable}, mutable (20 + 5) = {mutable}");

    // --- Shadowing ------------------------------------------------------
    let shadowed = shadowing_chain();
    println!("shadowing chain (5 -> +1 -> *2) = {shadowed}");

    // Shadowing can also change the type — `mut` cannot do this:
    let spaces = "   "; // &str
    let spaces = spaces.len(); // shadowed as usize
    println!("shadowed type change: \"   \".len() = {spaces}");

    // --- const vs let ---------------------------------------------------
    let (const_val, runtime_val) = const_vs_let(3);
    println!("const THREE_HOURS_IN_SECONDS = {const_val}");
    println!("runtime let for 3 hours      = {runtime_val}");

    // --- Scalar types ---------------------------------------------------
    // Integers, floats, booleans, chars — with explicit annotations.
    let int_val: i32 = -42;
    let float_val: f64 = 42.195;
    let bool_val: bool = true;
    let char_val: char = '🦀';
    println!("scalars: int={int_val}, float={float_val}, bool={bool_val}, char={char_val}");

    // --- Compound types -------------------------------------------------
    let tup: (i32, f64, u8) = (500, 6.4, 1);
    println!("tuple demo: {}", describe_tuple(tup));
    // Destructuring at the call site works too:
    let (t0, t1, t2) = tup;
    println!("destructured directly: {t0}, {t1}, {t2}");

    let months = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    println!(
        "array demo: first month = {}, total = {}",
        months[0],
        months.len()
    );

    let numbers = [10, 20, 30, 40, 50];
    println!(
        "safe access [2] = {:?}, [99] = {:?}",
        safe_array_access(&numbers, 2),
        safe_array_access(&numbers, 99)
    );

    // --- Parse / shadowing demo -----------------------------------------
    // Classic Book pattern: parse a string, shadowing the &str with a number.
    let input = "42";
    match parse_number(input) {
        Ok(n) => println!("parsed \"{input}\" -> {n}"),
        Err(e) => println!("failed to parse \"{input}\": {e}"),
    }
    let bad_input = "forty-two";
    match parse_number(bad_input) {
        Ok(n) => println!("parsed \"{bad_input}\" -> {n}"),
        Err(e) => println!("failed to parse \"{bad_input}\": {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shadowing_chain_yields_twelve() {
        assert_eq!(shadowing_chain(), 12);
    }

    #[test]
    fn const_value_is_10800() {
        assert_eq!(THREE_HOURS_IN_SECONDS, 10_800);
        let (c, _) = const_vs_let(1);
        assert_eq!(c, 10_800);
    }

    #[test]
    fn const_vs_let_runtime_scales() {
        assert_eq!(const_vs_let(1), (10_800, 3_600));
        assert_eq!(const_vs_let(2), (10_800, 7_200));
    }

    #[test]
    fn tuple_destructure_formats() {
        assert_eq!(describe_tuple((500, 6.4, 1)), "int=500, float=6.4, byte=1");
    }

    #[test]
    fn safe_access_in_bounds() {
        let arr = [10, 20, 30];
        assert_eq!(safe_array_access(&arr, 0), Some(10));
        assert_eq!(safe_array_access(&arr, 2), Some(30));
    }

    #[test]
    fn safe_access_out_of_bounds_is_none() {
        let arr = [10, 20, 30];
        assert_eq!(safe_array_access(&arr, 3), None);
        assert_eq!(safe_array_access(&[], 0), None);
    }

    #[test]
    fn parse_valid_number() {
        assert_eq!(parse_number("42"), Ok(42));
        assert_eq!(parse_number("  -7  "), Ok(-7));
    }

    #[test]
    fn parse_invalid_number_errs() {
        assert!(parse_number("forty-two").is_err());
        assert!(parse_number("").is_err());
    }
}
