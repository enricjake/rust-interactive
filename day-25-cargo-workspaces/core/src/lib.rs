// Day 25 — Workspace member library.
//
// `version.workspace = true` in `core/Cargo.toml` inherits the version from the
// root `[workspace.package]` table, so every crate in the workspace stays in
// lockstep without copy-pasting metadata.

/// Normalizes user input: trims and lowercases.
pub fn normalize(input: &str) -> String {
    input.trim().to_lowercase()
}

/// Basic statistics over a non-empty slice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stats {
    pub count: usize,
    pub sum: i64,
    pub min: i64,
    pub max: i64,
}

/// Returns `None` for an empty slice instead of panicking.
pub fn stats(values: &[i64]) -> Option<Stats> {
    let first = *values.first()?;
    let mut stats = Stats {
        count: values.len(),
        sum: first,
        min: first,
        max: first,
    };

    for &value in &values[1..] {
        stats.sum += value;
        stats.min = stats.min.min(value);
        stats.max = stats.max.max(value);
    }

    Some(stats)
}

/// Selected at compile time by the `verbose` feature.
#[cfg(feature = "verbose")]
pub fn describe_build() -> &'static str {
    "core built WITH the `verbose` feature"
}

/// Selected at compile time by the `verbose` feature.
#[cfg(not(feature = "verbose"))]
pub fn describe_build() -> &'static str {
    "core built WITHOUT the `verbose` feature"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_trims_and_lowercases() {
        assert_eq!(normalize("  HeLLo  "), "hello");
    }

    #[test]
    fn stats_returns_none_for_empty() {
        assert_eq!(stats(&[]), None);
    }

    #[test]
    fn stats_computes_all_fields() {
        let stats = stats(&[3, 1, 4, 1, 5]).expect("non-empty");
        assert_eq!(
            stats,
            Stats {
                count: 5,
                sum: 14,
                min: 1,
                max: 5,
            }
        );
    }

    #[test]
    fn stats_handles_negative_values() {
        let stats = stats(&[-2, -8, -1]).expect("non-empty");
        assert_eq!(stats.min, -8);
        assert_eq!(stats.max, -1);
        assert_eq!(stats.sum, -11);
    }

    #[test]
    fn describe_build_mentions_the_feature() {
        let text = describe_build();
        assert!(text.contains("verbose"));
    }
}
