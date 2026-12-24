fn main() {
    // Immutable variable (inferred as i32 by default)
    let age = 25;
    println!("I am {} years old.", age);

    // Mutable variable
    let mut temperature = 72.5; // Inferred as f64
    println!("Initial temperature: {}", temperature);

    temperature = 75.0; // Allowed because it is mutable
    println!("Updated temperature: {}", temperature);

    // Constant
    const PLANET: &str = "Earth";
    println!("We are on {}", PLANET);
}

// Test helpers: small pure functions mirroring the demo values in `main`.
// They exist so `cargo test` can cover Day 01 concepts without changing demo output.
// `allow(dead_code)` because they are only called from `#[cfg(test)]` tests;
// `main` intentionally keeps its original inline demo code so `cargo run` output is unchanged.
#[allow(dead_code)]
fn format_age(age: i32) -> String {
    format!("I am {age} years old.")
}

#[allow(dead_code)]
fn format_temperature(temperature: f64) -> String {
    format!("{temperature}")
}

#[allow(dead_code)]
fn planet_name() -> &'static str {
    "Earth"
}

// Demonstrates shadowing: each `let` creates a new binding.
#[allow(dead_code)]
fn shadowed_value() -> i32 {
    let x = 5;
    let x = x + 1;
    x * 2
}

// Demonstrates mutation: a `mut` binding can be reassigned.
#[allow(dead_code)]
fn updated_temperature() -> f64 {
    let mut temperature = 72.5;
    temperature += 2.5;
    temperature
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn age_message_matches_demo_output() {
        assert_eq!(format_age(25), "I am 25 years old.");
    }

    #[test]
    fn age_message_works_for_other_values() {
        assert_eq!(format_age(0), "I am 0 years old.");
        assert_eq!(format_age(99), "I am 99 years old.");
    }

    #[test]
    fn temperature_update_yields_75() {
        assert_eq!(updated_temperature(), 75.0);
    }

    #[test]
    fn temperature_display_matches_demo_output() {
        // `println!("{}", 75.0)` prints "75", and `main` prints 72.5 then 75.
        assert_eq!(format_temperature(72.5), "72.5");
        assert_eq!(format_temperature(updated_temperature()), "75");
    }

    #[test]
    fn planet_is_earth() {
        assert_eq!(planet_name(), "Earth");
    }

    #[test]
    fn shadowing_chain_yields_twelve() {
        assert_eq!(shadowed_value(), 12);
    }
}
