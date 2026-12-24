// Day 23 — Cargo, Profiles & Crates.io
// Book: The Rust Programming Language, Ch 14 (Cargo deep-dive) + the Cargo
//       Book (manifest anatomy, profiles, semver, publishing, workspaces).
// Concepts: Cargo.toml anatomy (see README for the annotated manifest),
//           dev vs release profiles, `cargo doc`, semantic versioning,
//           crates.io publish checklist (dry-run safe: print only, never
//           publish), workspaces explained, quality-gate demo
//           (`fmt` / `clippy` / `test` / `doc` / `build --release`).
// Run: `cargo run --manifest-path day-23-cargo-crates/Cargo.toml`
//
// TASKS:
//   1. Report build profile via `cfg!(debug_assertions)`.
//   2. Report package metadata via `env!("CARGO_PKG_*")` + `option_env!`.
//   3. Show own manifest via `include_str!("../Cargo.toml")`.
//   4. Release-vs-debug timing demo (`Instant` + workload fn).
//   5. Print the quality-gate + publish-checklist (no side effects).

use std::time::{Duration, Instant};

/// This crate's manifest, embedded at compile time. Proves `include_str!`
/// works with a path relative to the current source file.
const OWN_MANIFEST: &str = include_str!("../Cargo.toml");

/// Task 4 workload: deterministic sum of `0..iterations`.
///
/// Uses `u64` arithmetic so large iteration counts do not overflow in debug
/// (where overflow panics) or release (where it would wrap).
#[must_use]
pub fn timed_workload(iterations: u64) -> u64 {
    let mut acc: u64 = 0;
    for i in 0..iterations {
        acc = acc.wrapping_add(i);
    }
    acc
}

/// Time `timed_workload`, returning `(result, elapsed)`.
#[must_use]
pub fn timed_computation(iterations: u64) -> (u64, Duration) {
    let start = Instant::now();
    let result = timed_workload(iterations);
    (result, start.elapsed())
}

/// Task 1 — `true` in debug builds, `false` with `--release`.
///
/// `cfg!` evaluates at compile time; no runtime cost.
#[must_use]
pub fn is_debug_build() -> bool {
    cfg!(debug_assertions)
}

/// Task 2a — Crate version baked in by Cargo at compile time.
#[must_use]
pub fn package_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Task 2b — Crate name baked in by Cargo at compile time.
#[must_use]
pub fn package_name() -> &'static str {
    env!("CARGO_PKG_NAME")
}

/// Task 2c — Optional build-time config (never panics).
///
/// `option_env!` yields `Option`, so missing vars are handled gracefully.
/// Falls back to `"<unset>"` for display.
#[must_use]
pub fn opt_profile_hint() -> &'static str {
    // Cargo does not set `PROFILE_HINT` by default; this demonstrates the
    // graceful `None` path. Override with `PROFILE_HINT=... cargo run`.
    option_env!("PROFILE_HINT").unwrap_or("<unset>")
}

/// Task 3 — Contents of this crate's own `Cargo.toml`.
#[must_use]
pub fn cargo_toml_contents() -> &'static str {
    OWN_MANIFEST
}

/// Task 5a — The quality-gate command list (print-only, no side effects).
#[must_use]
pub fn quality_gate_commands() -> Vec<&'static str> {
    vec![
        "cargo fmt --check",
        "cargo clippy --all-targets -- -D warnings",
        "cargo test",
        "cargo doc --no-deps",
        "cargo build --release",
    ]
}

/// Task 5b — crates.io publish checklist (print-only; never publishes).
#[must_use]
pub fn publish_checklist() -> Vec<&'static str> {
    vec![
        "1. Fill [package] metadata: description, license, repository, keywords",
        "2. cargo package --list   (inspect what would upload)",
        "3. cargo publish --dry-run   (safe: validates without uploading)",
        "4. cargo publish   (only when ready — irreversible per version)",
        "5. Follow semver: MAJOR.MINOR.PATCH (Book Ch 14.2)",
    ]
}

fn main() {
    println!("=== Day 23 — Cargo, Profiles & Crates.io (Ch 14) ===\n");

    // --- Task 1: profile ---------------------------------------------------
    if is_debug_build() {
        println!("Profile: DEBUG (debug_assertions ON, opt-level 0, fast compile)");
    } else {
        println!("Profile: RELEASE (debug_assertions OFF, opt-level 3, fast runtime)");
    }
    println!("Try: cargo run --release --manifest-path day-23-cargo-crates/Cargo.toml");

    // --- Task 2: package metadata -------------------------------------------
    println!("\n--- Package metadata (env! / option_env!) ---");
    println!("package name    = {}", package_name());
    println!("package version = {}", package_version());
    println!("PROFILE_HINT    = {}", opt_profile_hint());

    // --- Task 3: own manifest -------------------------------------------------
    println!("\n--- Own Cargo.toml (include_str!) ---");
    println!("{}", cargo_toml_contents());

    // --- Task 4: timing demo ----------------------------------------------------
    println!("--- Release-vs-debug timing demo ---");
    let iterations = 5_000_000_u64;
    let (result, elapsed) = timed_computation(iterations);
    println!("sum(0..{iterations}) = {result} in {elapsed:?}");
    println!("(Re-run with --release: same result, much smaller elapsed.)");

    // --- Task 5: quality gate + publish checklist --------------------------------
    println!("\n--- Quality gate (run these, in order) ---");
    for cmd in quality_gate_commands() {
        println!("  $ {cmd}");
    }
    println!("\n--- crates.io publish checklist (dry-run safe) ---");
    for item in publish_checklist() {
        println!("  {item}");
    }
    println!("\nWorkspaces: a root Cargo.toml with [workspace] members shares one");
    println!("Cargo.lock + target/ across crates — see README for details.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_flag_matches_cfg() {
        assert_eq!(is_debug_build(), cfg!(debug_assertions));
    }

    #[test]
    fn package_metadata_is_baked_in() {
        assert_eq!(package_name(), "day-23-cargo-crates");
        assert_eq!(package_version(), "0.1.0");
    }

    #[test]
    fn opt_hint_never_panics() {
        // Just assert it returns *something* displayable.
        assert!(!opt_profile_hint().is_empty());
    }

    #[test]
    fn manifest_embeds_package_name() {
        assert!(cargo_toml_contents().contains("day-23-cargo-crates"));
        assert!(cargo_toml_contents().contains("[package]"));
    }

    #[test]
    fn workload_sum_is_correct() {
        // Sum of 0..10 = 45.
        assert_eq!(timed_workload(10), 45);
        assert_eq!(timed_workload(0), 0);
    }

    #[test]
    fn timed_computation_returns_result() {
        let (result, _) = timed_computation(100);
        assert_eq!(result, 4_950);
    }

    #[test]
    fn quality_gate_lists_five_commands() {
        let cmds = quality_gate_commands();
        assert_eq!(cmds.len(), 5);
        assert!(cmds.iter().any(|c| c.contains("clippy")));
        assert!(cmds.iter().any(|c| c.contains("--release")));
    }

    #[test]
    fn publish_checklist_is_dry_run_safe() {
        let items = publish_checklist();
        // Must mention --dry-run and must NOT suggest blind publishing.
        assert!(items.iter().any(|i| i.contains("--dry-run")));
        assert!(items.iter().any(|i| i.contains("semver")));
    }
}
