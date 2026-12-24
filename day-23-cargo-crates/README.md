# Day 23 — Cargo, Profiles & Crates.io

Phase: Tooling · Book: Ch 14 + Cargo Book · Time: ~60 min

## Objectives

- Read a `Cargo.toml` manifest section by section (anatomy below).
- Contrast `dev` vs `release` profiles and detect them with `cfg!(debug_assertions)`.
- Read package metadata with `env!` / `option_env!` and embed files with `include_str!`.
- Run the quality gate (`fmt` / `clippy` / `test` / `doc` / `build --release`).
- Recite the semver + crates.io publish checklist without publishing anything.

## Pre-read

- Book Ch 14 (More about Cargo): <https://doc.rust-lang.org/book/ch14-00-more-about-cargo.html>
- Cargo Book — manifest + profiles: <https://doc.rust-lang.org/cargo/reference/manifest.html>

## Cargo.toml anatomy (this day's manifest)

```toml
[package]
name = "day-23-cargo-crates"  # crate + binary name; must match the directory
version = "0.1.0"             # semver MAJOR.MINOR.PATCH (Book Ch 14.2)
edition = "2024"              # language edition: syntax + std behaviour

[dependencies]                # empty here: stdlib only (no network needed)
```

Profiles (defaults; override under `[profile.dev]` / `[profile.release]`):

| Setting            | dev               | release          |
| ------------------ | ----------------- | ---------------- |
| `opt-level`        | 0 (fast compile)  | 3 (fast runtime) |
| `debug-assertions` | on                | off              |
| overflow checks    | on                | off              |

`cargo doc` renders rustdoc for this crate; semver (`1.4.2` = major 1) decides
compatible upgrades (`^1.4` allows `1.x`, never `2.0`); workspaces share one
`Cargo.lock` + `target/` via a root `[workspace]` table.

## Demo

`cargo run --manifest-path day-23-cargo-crates/Cargo.toml` prints:

1. Profile (`DEBUG` vs `RELEASE`) + the `--release` re-run hint.
2. `CARGO_PKG_NAME` / `CARGO_PKG_VERSION` / `PROFILE_HINT`.
3. Its own `Cargo.toml` via `include_str!`.
4. `sum(0..5_000_000)` result + elapsed (compare debug vs `--release`).
5. Quality-gate commands + publish checklist + workspace note.

## Tasks

### 1. Profile detection

Steps: implement `is_debug_build() -> bool` with `cfg!(debug_assertions)`; print branch in `main`.

Acceptance: `cargo test --manifest-path day-23-cargo-crates/Cargo.toml` passes `debug_flag_matches_cfg`; `cargo run --release` prints `RELEASE`.

### 2. Metadata macros

Steps: `package_name()` / `package_version()` via `env!`; `opt_profile_hint()` via `option_env!` + `unwrap_or`.

Acceptance: `cargo test` passes `package_metadata_is_baked_in` (`("day-23-cargo-crates", "0.1.0")`).

### 3. Embed own manifest

Steps: `const OWN_MANIFEST: &str = include_str!("../Cargo.toml")`; expose via `cargo_toml_contents()`.

Acceptance: `cargo test` passes `manifest_embeds_package_name` (contains `[package]` + crate name).

### 4. Timing demo

Steps: `timed_workload(u64) -> u64` + `timed_computation` with `Instant::now()`; print result + `Duration`.

Acceptance: `cargo test` passes `workload_sum_is_correct` (`timed_workload(10) == 45`).

### 5. Quality gate + publish checklist (print-only)

Steps: `quality_gate_commands()` (5 cmds) and `publish_checklist()` (semver + `--dry-run`); never invoke publish.

Acceptance: `cargo test` passes `quality_gate_lists_five_commands` and `publish_checklist_is_dry_run_safe`; `cargo run` prints both lists.

## Stretch

- Add `[profile.dev] opt-level = 1` and measure the timing delta.
- Run `cargo doc --no-deps --open` and read the generated `MyBox`-style docs.

## Definition of Done checklist

- [ ] `cargo fmt --check --manifest-path day-23-cargo-crates/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-23-cargo-crates/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-23-cargo-crates/Cargo.toml` all green (8 tests)
- [ ] `cargo run --manifest-path day-23-cargo-crates/Cargo.toml` and `cargo run --release …` both work (same sum, faster release)
- [ ] Nothing was published to crates.io; no `unwrap()` in non-test code

## Resources

- Book Ch 14: <https://doc.rust-lang.org/book/ch14-00-more-about-cargo.html>
- Semver: <https://doc.rust-lang.org/cargo/reference/semver.html>
- Publishing: <https://doc.rust-lang.org/cargo/reference/publishing.html>
