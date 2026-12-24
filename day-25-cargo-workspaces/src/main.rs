// Day 25 — Workspaces, Features & Build Scripts
//
// One workspace, two crates:
//   day-25-cargo-workspaces (this binary) -> depends on `day-25-core`
//   day-25-core             (library)     -> pure logic, unit-tested
//
// Try:
//   cargo run --manifest-path day-25-cargo-workspaces/Cargo.toml
//   cargo run --manifest-path day-25-cargo-workspaces/Cargo.toml --features verbose
//   cargo test --manifest-path day-25-cargo-workspaces/Cargo.toml --workspace

use day_25_core::{describe_build, normalize, stats};

fn main() {
    println!("--- Build script output ---");
    println!("profile = {}", env!("BUILD_PROFILE"));
    println!("target  = {}", env!("BUILD_TARGET"));
    println!("epoch   = {}", env!("BUILD_EPOCH"));

    println!("\n--- Feature flags (compile time) ---");
    println!("{}", describe_build());
    #[cfg(feature = "verbose")]
    println!("binary: verbose is ON");
    #[cfg(not(feature = "verbose"))]
    println!("binary: verbose is OFF");

    println!("\n--- Workspace member ---");
    println!("normalize = {:?}", normalize("  HeLLo  "));
    match stats(&[3, 1, 4, 1, 5]) {
        Some(stats) => println!("stats = {stats:?}"),
        None => println!("no values"),
    }

    println!("\n--- Commands to try ---");
    println!("cargo tree -p day-25-cargo-workspaces");
    println!("cargo test -p day-25-core");
    println!("cargo build --release   # lto + codegen-units=1 from [profile.release]");
    println!("cargo metadata --no-deps --format-version 1");
}

#[cfg(test)]
mod tests {
    #[test]
    fn build_script_exposed_the_profile() {
        assert!(!env!("BUILD_PROFILE").is_empty());
    }

    #[test]
    fn build_script_exposed_the_target() {
        assert!(!env!("BUILD_TARGET").is_empty());
    }
}
