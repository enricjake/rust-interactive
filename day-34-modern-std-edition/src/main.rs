// Day 34 — Modern std & Edition 2024
//
// The repo targets `edition = "2024"`, but no earlier day explained what that
// changes or which std additions are worth reaching for. This day covers the
// modern toolbox:
//
//   OnceLock / LazyLock   -> process-wide initialization without `lazy_static`
//   let-else              -> early return without nested matches
//   let chains            -> `if let ... && let ... && cond`
//   Box<str> / Arc<str>   -> compact immutable strings
//   Option/Result inspect -> side effects in the middle of a chain
//   #[expect]             -> silence a lint you *expect* to fire
//   black_box             -> keep the optimizer honest in micro-benchmarks
//
// Edition 2024 highlights (see the README for the full list):
//   - `unsafe extern` blocks are required
//   - `unsafe_op_in_unsafe_fn` warns by default
//   - `gen` is a reserved keyword
//   - RPIT captures all in-scope lifetimes by default
//   - let chains are stable
//   - tail-expression and `if let` temporary scopes changed

use std::hint::black_box;
use std::rc::Rc;
use std::sync::{Arc, LazyLock, OnceLock};

// ---------------------------------------------------------------------------
// 1. OnceLock: initialize once, then hand out &'static T
// ---------------------------------------------------------------------------

#[derive(Debug, PartialEq, Eq)]
struct Config {
    name: String,
    retries: u8,
}

static CONFIG: OnceLock<Config> = OnceLock::new();

fn config() -> &'static Config {
    CONFIG.get_or_init(|| Config {
        name: "demo".to_string(),
        retries: 3,
    })
}

// ---------------------------------------------------------------------------
// 2. LazyLock: a `static` computed on first deref
// ---------------------------------------------------------------------------
// Unlike `OnceLock`, the initializer lives with the static, so no `get_or_init`
// call is needed at every use site.

static DEFAULTS: LazyLock<Vec<&'static str>> = LazyLock::new(|| vec!["alpha", "beta", "gamma"]);

// ---------------------------------------------------------------------------
// 3. let-else: flat early returns
// ---------------------------------------------------------------------------

fn parse_pair(input: &str) -> Option<(i32, i32)> {
    let (left, right) = input.split_once(',')?;
    let Ok(left) = left.trim().parse::<i32>() else {
        return None;
    };
    let Ok(right) = right.trim().parse::<i32>() else {
        return None;
    };
    Some((left, right))
}

// ---------------------------------------------------------------------------
// 4. let chains: combine several patterns and a boolean guard
// ---------------------------------------------------------------------------
// Stabilized in Rust 1.88 for edition 2024. The `&&` between a `let` and a
// boolean expression is what makes this a chain rather than nested `if let`s.

fn classify(value: Option<&str>) -> &'static str {
    if let Some(text) = value
        && let Some((key, _)) = text.split_once(':')
        && key.len() >= 3
    {
        "key:value"
    } else {
        "other"
    }
}

// ---------------------------------------------------------------------------
// 5. Compact immutable strings
// ---------------------------------------------------------------------------

fn compact(input: &str) -> Box<str> {
    input.trim().into()
}

fn shared_strings() -> (Rc<str>, Arc<str>) {
    (Rc::from("rc-shared"), Arc::from("arc-shared"))
}

// ---------------------------------------------------------------------------
// 6. `inspect` and `is_some_and`
// ---------------------------------------------------------------------------

fn double_positive(value: Option<i32>) -> Option<i32> {
    value
        .inspect(|number| println!("  inspecting {number}"))
        .filter(|number| *number > 0)
        .map(|number| number * 2)
}

fn all_positive(values: &[i32]) -> bool {
    values.iter().all(|value| value.is_positive())
}

// ---------------------------------------------------------------------------
// 7. `#[expect]`: the lint *must* fire, or the build fails
// ---------------------------------------------------------------------------
// `#[allow]` hides a lint forever. `#[expect]` documents that the lint is
// expected and produces `unfulfilled_lint_expectations` if it stops firing.

#[expect(dead_code, reason = "kept as a documentation example")]
fn unused_helper() -> u32 {
    42
}

// ---------------------------------------------------------------------------
// Demo
// ---------------------------------------------------------------------------

fn main() {
    println!("--- OnceLock ---");
    println!("first  = {:?}", config());
    println!("second = {:?}", config());
    println!("same address = {}", std::ptr::eq(config(), config()));

    println!("\n--- LazyLock ---");
    println!("defaults = {:?}", *DEFAULTS);
    println!("len = {}", DEFAULTS.len());

    println!("\n--- let-else ---");
    for input in ["1,2", " 3 , 4 ", "x,2", "1"] {
        match parse_pair(input) {
            Some((left, right)) => println!("{input:?} -> ({left}, {right})"),
            None => println!("{input:?} -> rejected"),
        }
    }

    println!("\n--- let chains ---");
    for input in [Some("key:value"), Some("ab:c"), Some("nope"), None] {
        println!("{input:?} -> {}", classify(input));
    }

    println!("\n--- compact strings ---");
    let boxed = compact("  hello  ");
    let (rc, arc) = shared_strings();
    println!("boxed = {boxed:?} ({} bytes)", boxed.len());
    println!("rc = {rc}, arc = {arc}");

    println!("\n--- inspect / is_some_and ---");
    println!("double_positive(Some(4)) = {:?}", double_positive(Some(4)));
    println!(
        "double_positive(Some(-4)) = {:?}",
        double_positive(Some(-4))
    );
    println!("all_positive = {}", all_positive(&[1, 2, 3]));
    println!("all_positive = {}", all_positive(&[1, -2, 3]));

    println!("\n--- black_box ---");
    let checksum = black_box((0..1_000).sum::<i64>());
    println!("checksum = {checksum}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn once_lock_initializes_once() {
        let cell = OnceLock::new();
        let first = cell.get_or_init(|| 7);
        let second = cell.get_or_init(|| 99);
        assert_eq!(first, second);
        assert_eq!(*first, 7);
    }

    #[test]
    fn lazy_lock_materializes_on_deref() {
        assert_eq!(DEFAULTS.len(), 3);
        assert_eq!(DEFAULTS[0], "alpha");
    }

    #[test]
    fn let_else_parses_valid_pairs() {
        assert_eq!(parse_pair("1,2"), Some((1, 2)));
        assert_eq!(parse_pair(" 3 , 4 "), Some((3, 4)));
    }

    #[test]
    fn let_else_rejects_bad_pairs() {
        assert_eq!(parse_pair("1"), None);
        assert_eq!(parse_pair("a,2"), None);
        assert_eq!(parse_pair("1,b"), None);
    }

    #[test]
    fn let_chains_require_every_step() {
        assert_eq!(classify(Some("key:value")), "key:value");
        assert_eq!(classify(Some("ab:c")), "other");
        assert_eq!(classify(Some("nope")), "other");
        assert_eq!(classify(None), "other");
    }

    #[test]
    fn compact_strings_trim() {
        assert_eq!(&*compact("  hello  "), "hello");
    }

    #[test]
    fn shared_strings_are_cheap_clones() {
        let (rc, arc) = shared_strings();
        let rc_clone = Rc::clone(&rc);
        let arc_clone = Arc::clone(&arc);
        assert_eq!(&*rc_clone, "rc-shared");
        assert_eq!(&*arc_clone, "arc-shared");
        assert_eq!(Rc::strong_count(&rc), 2);
        assert_eq!(Arc::strong_count(&arc), 2);
    }

    #[test]
    fn inspect_does_not_change_the_value() {
        assert_eq!(double_positive(Some(4)), Some(8));
        assert_eq!(double_positive(Some(-4)), None);
        assert_eq!(double_positive(None), None);
    }

    #[test]
    fn is_some_and_combines_check_and_unwrap() {
        let value = Some(5);
        assert!(value.is_some_and(|number| number > 3));
        assert!(!value.is_some_and(|number| number > 9));
    }
}
