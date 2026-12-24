// Integration tests: these can only use the crate's public API.
// They catch "the function works but the API is unusable" bugs.

use day_18_testing_in_depth::{RangeError, clamp, parse_range, running_max, word_count};

#[test]
fn public_api_works_end_to_end() {
    let (low, high) = parse_range("2..6").expect("valid range");
    let values: Vec<i32> = (0..10).map(|value| clamp(value, low, high)).collect();
    assert_eq!(values, vec![2, 2, 2, 3, 4, 5, 6, 6, 6, 6]);
}

#[test]
fn errors_are_public_and_matchable() {
    assert_eq!(parse_range("1-5"), Err(RangeError::MissingSeparator));
}

#[test]
fn word_count_and_running_max_compose() {
    let text = "a bb ccc";
    let lengths: Vec<i32> = text
        .split_whitespace()
        .map(|word| word.len() as i32)
        .collect();
    assert_eq!(word_count(text), 3);
    assert_eq!(running_max(&lengths), vec![1, 2, 3]);
}

#[test]
#[ignore = "slow example: run with `cargo test -- --ignored`"]
fn deliberately_ignored() {
    let sum: usize = (0..1_000_000).filter(|n| n % 7 == 0).sum();
    assert!(sum > 0);
}
