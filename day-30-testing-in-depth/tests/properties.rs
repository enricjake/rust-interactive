// Property tests: instead of one example, assert an invariant over hundreds of
// generated inputs. Proptest shrinks a failure to the smallest counterexample.

use day_30_testing_in_depth::{clamp, parse_range, running_max};
use proptest::prelude::*;

proptest! {
    #[test]
    fn clamp_always_stays_in_bounds(value in -10_000i32..10_000, low in -100i32..0, high in 0i32..100) {
        let result = clamp(value, low, high);
        prop_assert!(result >= low);
        prop_assert!(result <= high);
    }

    #[test]
    fn running_max_never_decreases(values in prop::collection::vec(-1_000i32..1_000, 1..50)) {
        let result = running_max(&values);
        prop_assert_eq!(result.len(), values.len());
        prop_assert!(result.windows(2).all(|pair| pair[0] <= pair[1]));
    }

    #[test]
    fn parse_range_round_trips(low in -1_000i32..0, high in 0i32..1_000) {
        let input = format!("{low}..{high}");
        prop_assert_eq!(parse_range(&input), Ok((low, high)));
    }
}
