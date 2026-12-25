// Day 16 — Closures & Iterators
// Book: The Rust Programming Language, Ch 13 (Functional features:
//       closures, iterators, and the shirt-store example).
// Concepts: closure syntax `|args| expr`, type inference, `Fn` / `FnMut` /
//           `FnOnce` traits, `move` closures, lazy iterators, adaptors
//           (`map` / `filter` / `collect` / `sum`), custom `Iterator` impl
//           (`Counter`), the Book's shirt-store `unwrap_or_else` example.
// Run: `cargo run --manifest-path day-16-closures-iterators/Cargo.toml`
//
// TASKS:
//   1. Shirt-store closure example (Option preference or most-stocked).
//   2. Fn / FnMut / FnOnce capture demo.
//   3. `move` closure demo.
//   4. Iterator adaptor pipeline (map / filter / collect / sum).
//   5. Custom `Counter` iterator impl.

use std::thread;

// --- Task 1: Book's shirt-store example -----------------------------------
/// Shirt colours stocked by the store.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum ShirtColor {
    Red,
    Blue,
}

/// Store inventory; the giveaway logic mirrors Book Ch 13.1 exactly.
#[derive(Debug)]
struct Inventory {
    shirts: Vec<ShirtColor>,
}

impl Inventory {
    /// Give away the preferred colour, or the most-stocked colour when the
    /// user has no preference. The `unwrap_or_else` closure runs lazily —
    /// `most_stocked()` is only called for `None`.
    fn giveaway(&self, preference: Option<ShirtColor>) -> ShirtColor {
        preference.unwrap_or_else(|| self.most_stocked())
    }

    /// Colour with the highest stock count (ties break toward Blue, as in
    /// the Book's `>=` comparison).
    fn most_stocked(&self) -> ShirtColor {
        let mut red = 0;
        let mut blue = 0;
        for shirt in &self.shirts {
            match shirt {
                ShirtColor::Red => red += 1,
                ShirtColor::Blue => blue += 1,
            }
        }
        if red > blue {
            ShirtColor::Red
        } else {
            ShirtColor::Blue
        }
    }
}

// --- Task 2 helpers: Fn / FnMut / FnOnce ----------------------------------

/// Takes an `Fn` closure (immutable borrow of captures) and calls it twice.
fn call_twice_f(f: impl Fn() -> i32) -> (i32, i32) {
    (f(), f())
}

/// Takes an `FnMut` closure (mutable borrow) — must be declared `mut` to call.
fn call_twice_f_mut(mut f: impl FnMut() -> i32) -> (i32, i32) {
    (f(), f())
}

/// Takes an `FnOnce` closure (takes ownership of captures) — callable once.
fn call_once_f_once(f: impl FnOnce() -> String) -> String {
    f()
}

// --- Task 4: iterator pipeline --------------------------------------------

/// Sum of squares of even numbers in `nums`.
///
/// Demonstrates laziness (`iter()` does nothing until consumed) plus the
/// `filter` / `map` / `sum` adaptor chain.
#[must_use]
pub fn sum_even_squares(nums: &[i32]) -> i32 {
    nums.iter().filter(|n| *n % 2 == 0).map(|n| n * n).sum()
}

/// Uppercase every name starting with 'a' (case-insensitive), collected.
#[must_use]
pub fn filter_map_collect(names: &[&str]) -> Vec<String> {
    names
        .iter()
        .filter(|n| n.to_lowercase().starts_with('a'))
        .map(|n| (*n).to_uppercase())
        .collect()
}

// --- Task 5: custom Counter iterator ---------------------------------------

/// Counts 1..=5, then stops. Mirrors the Book's `Counter` example.
#[derive(Debug)]
struct Counter {
    count: u32,
}

impl Counter {
    fn new() -> Self {
        Counter { count: 0 }
    }
}

impl Iterator for Counter {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.count < 5 {
            self.count += 1;
            Some(self.count)
        } else {
            None
        }
    }
}

impl Default for Counter {
    fn default() -> Self {
        Self::new()
    }
}

fn main() {
    println!("=== Day 16 — Closures & Iterators (Ch 13) ===\n");

    // --- Task 1: shirt store ------------------------------------------------
    let store = Inventory {
        shirts: vec![ShirtColor::Blue, ShirtColor::Red, ShirtColor::Blue],
    };
    println!("--- Shirt store (Book Ch 13.1) ---");
    println!(
        "preference Some(Red) -> {:?}",
        store.giveaway(Some(ShirtColor::Red))
    );
    println!(
        "preference None       -> {:?} (most stocked)",
        store.giveaway(None)
    );

    // --- Task 2: Fn / FnMut / FnOnce ----------------------------------------
    println!("\n--- Fn / FnMut / FnOnce ---");
    let base = 10;
    // `Fn`: borrows `base` immutably; callable repeatedly.
    let add_base = |x: i32| x + base;
    println!("Fn closure: add_base(5) = {}", add_base(5));
    println!("call_twice_f -> {:?}", call_twice_f(|| base + 1));

    // `FnMut`: mutates a captured counter.
    let mut tally = 0;
    let mut bump = || {
        tally += 1;
        tally
    };
    println!("FnMut closure: {:?}", call_twice_f_mut(&mut bump));

    // `FnOnce`: moves `owned` out; callable exactly once.
    let owned = String::from("owned-data");
    println!(
        "FnOnce closure: {}",
        call_once_f_once(|| format!("consumed {owned}"))
    );

    // --- Task 3: move closures -----------------------------------------------
    println!("\n--- move closure + thread ---");
    let message = String::from("hello from main");
    let handle = thread::spawn(move || format!("thread says: {message}"));
    match handle.join() {
        Ok(s) => println!("{s}"),
        Err(_) => println!("thread panicked"),
    }

    // --- Task 4: iterator adaptors --------------------------------------------
    println!("\n--- Iterator adaptors (lazy) ---");
    let nums = [1, 2, 3, 4, 5, 6];
    println!(
        "sum of even squares in {nums:?} = {}",
        sum_even_squares(&nums)
    );
    let names = ["Alice", "bob", "Anna", "carol"];
    println!("a-names uppercased: {:?}", filter_map_collect(&names));

    // --- Task 5: custom Counter -------------------------------------------------
    println!("\n--- Custom Counter iterator ---");
    let collected: Vec<u32> = Counter::new().collect();
    println!("Counter yields: {collected:?}");
    // Iterator combinators compose: zip / skip / sum all work on Counter.
    let zipped: Vec<(u32, u32)> = Counter::new().zip(Counter::new().skip(1)).collect();
    println!("zip(Counter, Counter.skip(1)): {zipped:?}");
    println!("Counter sum = {}", Counter::new().sum::<u32>());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn giveaway_honours_preference() {
        let store = Inventory {
            shirts: vec![ShirtColor::Blue, ShirtColor::Blue, ShirtColor::Red],
        };
        assert_eq!(store.giveaway(Some(ShirtColor::Red)), ShirtColor::Red);
    }

    #[test]
    fn giveaway_falls_back_to_most_stocked() {
        let store = Inventory {
            shirts: vec![ShirtColor::Blue, ShirtColor::Red, ShirtColor::Blue],
        };
        assert_eq!(store.giveaway(None), ShirtColor::Blue);
    }

    #[test]
    fn fn_closure_borrows_immutably() {
        let base = 100;
        let (a, b) = call_twice_f(|| base + 1);
        assert_eq!((a, b), (101, 101));
    }

    #[test]
    fn fn_mut_closure_accumulates() {
        let mut n = 0;
        let (a, b) = call_twice_f_mut(|| {
            n += 5;
            n
        });
        assert_eq!((a, b), (5, 10));
    }

    #[test]
    fn fn_once_consumes_capture() {
        let s = String::from("hi");
        assert_eq!(call_once_f_once(|| s + "!"), "hi!");
    }

    #[test]
    fn sum_even_squares_pipeline() {
        assert_eq!(sum_even_squares(&[1, 2, 3, 4]), 4 + 16);
        assert_eq!(sum_even_squares(&[1, 3, 5]), 0);
    }

    #[test]
    fn filter_map_collect_names() {
        assert_eq!(
            filter_map_collect(&["Alice", "bob", "anna"]),
            vec![String::from("ALICE"), String::from("ANNA")]
        );
    }

    #[test]
    fn counter_yields_one_through_five() {
        assert_eq!(Counter::new().collect::<Vec<u32>>(), vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn counter_composes_with_adaptors() {
        // Book's canonical check: zip with skip(1), map product, filter, sum.
        let sum: u32 = Counter::new()
            .zip(Counter::new().skip(1))
            .map(|(a, b)| a * b)
            .filter(|x| x % 3 == 0)
            .sum();
        assert_eq!(sum, 18);
    }
}
