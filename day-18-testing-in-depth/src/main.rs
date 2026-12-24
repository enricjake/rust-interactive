// Day 18 — Demo. The real content is in `src/lib.rs`, `tests/`, and `benches/`.

use day_18_testing_in_depth::{clamp, parse_range, running_max, word_count};

fn main() {
    println!("--- Unit-tested functions ---");
    println!(
        "word_count(\"hello  world\") = {}",
        word_count("hello  world")
    );
    println!("clamp(15, 0, 10) = {}", clamp(15, 0, 10));
    println!(
        "running_max([3,1,4,1,5]) = {:?}",
        running_max(&[3, 1, 4, 1, 5])
    );

    println!("\n--- Fallible parsing ---");
    for input in ["1..5", "5..1", "a..5", "1-5"] {
        match parse_range(input) {
            Ok((low, high)) => println!("{input:>5} -> {low}..{high}"),
            Err(error) => println!("{input:>5} -> error: {error}"),
        }
    }

    println!("\n--- Test commands ---");
    println!("cargo test                                   # unit + integration + doc tests");
    println!("cargo test -- --nocapture                    # show stdout");
    println!("cargo test --test api                        # one integration file");
    println!("cargo test -- --ignored                      # opt-in slow tests");
    println!("cargo bench                                  # criterion benchmarks");
}
