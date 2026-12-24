// Day 15 — Idiomatic Trait Implementations
//
// Rust APIs are assembled from small, well-known traits. Implementing them is
// what makes a type feel like it belongs in the standard library:
//
//   From / Into / TryFrom / FromStr  -> infallible / fallible conversion
//   AsRef / Borrow                   -> cheap borrowed views
//   Default                          -> a sensible zero value
//   Display / Debug                  -> user-facing / developer-facing output
//   Add / AddAssign / Sum            -> operator overloading
//
// Rule of thumb (Rust API Guidelines): implement the trait, not an ad-hoc method.
// `Money::add` is noise; `impl Add for Money` lets callers write `a + b`.

use std::fmt;
use std::iter::Sum;
use std::ops::{Add, AddAssign};
use std::str::FromStr;

// ---------------------------------------------------------------------------
// 1. Newtype + From / Into
// ---------------------------------------------------------------------------
// A newtype is a one-field wrapper. It costs nothing at runtime but gives the
// inner type a name and a place to hang invariants (here: trimming input).

#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Name(String);

impl From<&str> for Name {
    fn from(value: &str) -> Self {
        Self(value.trim().to_string())
    }
}

impl From<String> for Name {
    fn from(value: String) -> Self {
        Self(value)
    }
}

// `AsRef<str>` is the idiomatic "I can lend you a &str" bound. Prefer it over
// `&String` in parameters: it accepts String, &str, Cow<str>, and this newtype.
impl AsRef<str> for Name {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

// Accept anything that can be viewed as a string. Callers keep ownership.
fn greet(name: impl AsRef<str>) -> String {
    format!("Hello, {}!", name.as_ref())
}

// ---------------------------------------------------------------------------
// 2. Fallible conversion: TryFrom + FromStr
// ---------------------------------------------------------------------------
// `TryFrom` is the fallible sibling of `From`. Implementing it gives you
// `TryInto` for free, and `FromStr` makes `"21.5".parse::<Celsius>()` work.

#[derive(Debug, Clone, Copy, PartialEq)]
struct Celsius(f64);

#[derive(Debug, PartialEq, Eq)]
enum TempError {
    Empty,
    NotANumber,
    BelowAbsoluteZero,
}

impl fmt::Display for TempError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("temperature is empty"),
            Self::NotANumber => f.write_str("temperature is not a number"),
            Self::BelowAbsoluteZero => f.write_str("temperature is below absolute zero"),
        }
    }
}

// Implementing `Error` lets `?` work with `Box<dyn Error>` and error crates.
impl std::error::Error for TempError {}

impl TryFrom<&str> for Celsius {
    type Error = TempError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return Err(TempError::Empty);
        }
        let parsed: f64 = trimmed.parse().map_err(|_| TempError::NotANumber)?;
        if parsed < -273.15 {
            return Err(TempError::BelowAbsoluteZero);
        }
        Ok(Self(parsed))
    }
}

impl FromStr for Celsius {
    type Err = TempError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::try_from(s)
    }
}

impl fmt::Display for Celsius {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.1}°C", self.0)
    }
}

// ---------------------------------------------------------------------------
// 3. Operator traits
// ---------------------------------------------------------------------------
// Money is stored in integer cents: never use f64 for currency. `Cents` derives
// the comparison traits, then adds arithmetic through the operator traits.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
struct Cents(i64);

impl Cents {
    fn dollars(self) -> f64 {
        self.0 as f64 / 100.0
    }
}

impl From<i64> for Cents {
    fn from(value: i64) -> Self {
        Self(value)
    }
}

impl Add for Cents {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0)
    }
}

impl AddAssign for Cents {
    fn add_assign(&mut self, rhs: Self) {
        self.0 += rhs.0;
    }
}

// `Sum` powers `.sum()` on any iterator of Cents.
impl Sum for Cents {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self(0), Add::add)
    }
}

impl fmt::Display for Cents {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.0 < 0 { "-" } else { "" };
        let absolute = self.0.abs();
        write!(f, "{sign}${}.{:02}", absolute / 100, absolute % 100)
    }
}

// ---------------------------------------------------------------------------
// 4. Default: a real zero value, not just "all fields zero"
// ---------------------------------------------------------------------------

#[derive(Debug, PartialEq, Eq)]
struct Config {
    host: String,
    port: u16,
    retries: u8,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            host: "localhost".to_string(),
            port: 8080,
            retries: 3,
        }
    }
}

// ---------------------------------------------------------------------------
// Demo
// ---------------------------------------------------------------------------

fn main() {
    println!("--- From / Into ---");
    let name: Name = "  Ada Lovelace  ".into();
    let owned: Name = String::from("Grace Hopper").into();
    println!("{name} / {owned}");
    println!("{}", greet(&name));
    println!("{}", greet("borrowed &str"));

    println!("\n--- TryFrom / FromStr ---");
    for raw in ["21.5", "  -40 ", "not-a-number", "", "-300"] {
        match Celsius::try_from(raw) {
            Ok(celsius) => println!("{raw:>12?} -> {celsius}"),
            Err(error) => println!("{raw:>12?} -> error: {error}"),
        }
    }
    let parsed: Celsius = "-12.5".parse().expect("valid temperature");
    println!("parsed via FromStr: {parsed}");

    println!("\n--- Operators ---");
    let prices = [Cents::from(1299), Cents::from(450), Cents::from(99)];
    let total: Cents = prices.iter().copied().sum();
    let mut running = Cents::default();
    for price in prices {
        running += price;
    }
    println!(
        "total = {total}, running = {running}, dollars = {:.2}",
        total.dollars()
    );
    println!("subtotal + fee = {}", Cents::from(1848) + Cents::from(50));

    println!("\n--- Default ---");
    let config = Config::default();
    println!("{config:?}");
    println!(
        "connect = {}:{} (retries {})",
        config.host, config.port, config.retries
    );

    println!("\n--- Display vs Debug ---");
    println!("Display: {name}");
    println!("Debug:   {name:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_str_trims_whitespace() {
        assert_eq!(Name::from("  Ada  ").as_ref(), "Ada");
    }

    #[test]
    fn from_string_keeps_content() {
        assert_eq!(Name::from(String::from("Ada")).as_ref(), "Ada");
    }

    #[test]
    fn greet_accepts_newtype_and_str() {
        let name = Name::from("Ada");
        assert_eq!(greet(&name), "Hello, Ada!");
        assert_eq!(greet("Grace"), "Hello, Grace!");
    }

    #[test]
    fn cents_add_and_sum() {
        let prices = [Cents::from(100), Cents::from(250), Cents::from(5)];
        let total: Cents = prices.iter().copied().sum();
        assert_eq!(total, Cents::from(355));
        assert_eq!(Cents::from(1) + Cents::from(2), Cents::from(3));
    }

    #[test]
    fn cents_display_handles_sign_and_padding() {
        assert_eq!(Cents::from(1299).to_string(), "$12.99");
        assert_eq!(Cents::from(5).to_string(), "$0.05");
        assert_eq!(Cents::from(-5).to_string(), "-$0.05");
    }

    #[test]
    fn celsius_try_from_accepts_valid_input() {
        assert_eq!(Celsius::try_from(" 21.5 "), Ok(Celsius(21.5)));
        assert_eq!("-40".parse::<Celsius>(), Ok(Celsius(-40.0)));
    }

    #[test]
    fn celsius_try_from_rejects_bad_input() {
        assert_eq!(Celsius::try_from(""), Err(TempError::Empty));
        assert_eq!(Celsius::try_from("warm"), Err(TempError::NotANumber));
        assert_eq!(Celsius::try_from("-300"), Err(TempError::BelowAbsoluteZero));
    }

    #[test]
    fn config_default_is_usable() {
        let config = Config::default();
        assert_eq!(config.port, 8080);
        assert_eq!(config.retries, 3);
        assert!(!config.host.is_empty());
    }
}
