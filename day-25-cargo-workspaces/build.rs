// Build scripts run on the host before the crate is compiled. They are the only
// place where a crate can inspect the environment and emit `cargo:` directives.
//
// Common uses: code generation, `pkg-config` probing, embedding git metadata,
// and `cargo:rerun-if-changed` to avoid rebuilding on every change.

use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    // Only rebuild when this script changes (the default is "any file changed").
    println!("cargo:rerun-if-changed=build.rs");

    let profile = std::env::var("PROFILE").unwrap_or_else(|_| "unknown".to_string());
    let target = std::env::var("TARGET").unwrap_or_else(|_| "unknown".to_string());
    let epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs());

    // `cargo:rustc-env=KEY=VALUE` makes `env!("KEY")` work at compile time.
    println!("cargo:rustc-env=BUILD_PROFILE={profile}");
    println!("cargo:rustc-env=BUILD_TARGET={target}");
    println!("cargo:rustc-env=BUILD_EPOCH={epoch}");
}
