//! Day 30 — Testing in Depth
//!
//! Day 13 covered unit tests in one file. A real crate also needs:
//!
//! - **integration tests** in `tests/` that use only the public API
//! - **doc tests** that keep examples compiling
//! - **property tests** that check invariants over generated inputs
//! - **benchmarks** that measure instead of guessing
//!
//! This crate is a library so the integration tests can import it.

use std::fmt;

/// Counts whitespace-separated words.
///
/// ```
/// use day_30_testing_in_depth::word_count;
/// assert_eq!(word_count("hello  world"), 2);
/// assert_eq!(word_count("   "), 0);
/// ```
pub fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

/// Clamps `value` into `low..=high`.
///
/// # Panics
///
/// Panics if `low > high`, matching `i32::clamp`.
///
/// ```
/// use day_30_testing_in_depth::clamp;
/// assert_eq!(clamp(15, 0, 10), 10);
/// assert_eq!(clamp(-5, 0, 10), 0);
/// ```
pub fn clamp(value: i32, low: i32, high: i32) -> i32 {
    value.clamp(low, high)
}

/// A range parsed from `"low..high"`.
#[derive(Debug, PartialEq, Eq)]
pub enum RangeError {
    MissingSeparator,
    NotANumber(String),
    Reversed,
}

impl fmt::Display for RangeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingSeparator => f.write_str("expected `low..high`"),
            Self::NotANumber(value) => write!(f, "not a number: `{value}`"),
            Self::Reversed => f.write_str("low is greater than high"),
        }
    }
}

impl std::error::Error for RangeError {}

/// Parses `"1..5"` into `(1, 5)`.
///
/// ```
/// use day_30_testing_in_depth::parse_range;
/// assert_eq!(parse_range("1..5"), Ok((1, 5)));
/// assert!(parse_range("5..1").is_err());
/// ```
pub fn parse_range(input: &str) -> Result<(i32, i32), RangeError> {
    let (low, high) = input.split_once("..").ok_or(RangeError::MissingSeparator)?;

    let low: i32 = low
        .trim()
        .parse()
        .map_err(|_| RangeError::NotANumber(low.to_string()))?;
    let high: i32 = high
        .trim()
        .parse()
        .map_err(|_| RangeError::NotANumber(high.to_string()))?;

    if low > high {
        return Err(RangeError::Reversed);
    }

    Ok((low, high))
}

/// Returns the running maximum of `values` (same length as the input).
///
/// ```
/// use day_30_testing_in_depth::running_max;
/// assert_eq!(running_max(&[3, 1, 4, 1, 5]), vec![3, 3, 4, 4, 5]);
/// ```
pub fn running_max(values: &[i32]) -> Vec<i32> {
    let mut max = i32::MIN;
    values
        .iter()
        .map(|&value| {
            max = max.max(value);
            max
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_count_ignores_extra_whitespace() {
        assert_eq!(word_count("one two\tthree\nfour"), 4);
        assert_eq!(word_count(""), 0);
    }

    #[test]
    fn clamp_handles_both_ends() {
        assert_eq!(clamp(-1, 0, 10), 0);
        assert_eq!(clamp(11, 0, 10), 10);
        assert_eq!(clamp(5, 0, 10), 5);
    }

    #[test]
    #[should_panic(expected = "min > max")]
    fn clamp_panics_when_bounds_are_reversed() {
        clamp(5, 10, 0);
    }

    #[test]
    fn parse_range_accepts_valid_input() {
        assert_eq!(parse_range("1..5"), Ok((1, 5)));
        assert_eq!(parse_range(" -2 .. 2 "), Ok((-2, 2)));
    }

    #[test]
    fn parse_range_rejects_bad_input() {
        assert_eq!(parse_range("1-5"), Err(RangeError::MissingSeparator));
        assert_eq!(
            parse_range("a..5"),
            Err(RangeError::NotANumber("a".to_string()))
        );
        assert_eq!(parse_range("5..1"), Err(RangeError::Reversed));
    }

    #[test]
    fn running_max_is_monotonic() {
        assert_eq!(running_max(&[3, 1, 4, 1, 5]), vec![3, 3, 4, 4, 5]);
        assert!(running_max(&[]).is_empty());
    }
}
