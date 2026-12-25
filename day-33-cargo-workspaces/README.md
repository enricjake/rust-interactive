# Day 33 — Cargo Workspaces, Features & Build Scripts

Part II — Beyond the Book · Prerequisite: Day 17 (Cargo) · Time: ~85 min

> **Part II — Beyond the Book.** You should already know: Day 17 (Cargo). New words are defined as they appear.
> Try-it boxes run in this page; the full project runs on your machine (commands below).

### Warm-up (runs in this page)

```rust,playground
mod core_math {
    pub fn add(a: i32, b: i32) -> i32 {
        a + b
    }
}

use crate::core_math::add;

fn main() {
    println!("{}", add(2, 3));
}
```
**Predict:** What prints? **What happens:** `5` — a workspace (next section) does exactly this with real separate crates: one member crate exposes functions, the other uses them.


## Objectives

- Split a project into a binary crate and a library crate inside one **workspace**.
- Share metadata with `[workspace.package]` and dependencies with `[workspace.dependencies]`.
- Gate code with Cargo **features** (`#[cfg(feature = "verbose")]`) and forward features
  from the binary to the library.
- Run a **build script** (`build.rs`) and consume its `cargo:rustc-env` output with `env!`.
- Tune `[profile.release]` and explain `lto` + `codegen-units`.
- Navigate the project with `cargo tree`, `cargo metadata`, and `cargo test -p`.

## Pre-read

- Book Ch 14.3 (Cargo workspaces): <https://doc.rust-lang.org/book/ch14-03-cargo-workspaces.html>
- Cargo Book — workspaces: <https://doc.rust-lang.org/cargo/reference/workspaces.html>
- Cargo Book — features: <https://doc.rust-lang.org/cargo/reference/features.html>
- Cargo Book — build scripts: <https://doc.rust-lang.org/cargo/reference/build-scripts.html>
- Cargo Book — profiles: <https://doc.rust-lang.org/cargo/reference/profiles.html>

## Layout

```
day-33-cargo-workspaces/
├── Cargo.toml          # package + workspace root (hybrid)
├── build.rs            # emits BUILD_PROFILE / BUILD_TARGET / BUILD_EPOCH
├── src/main.rs         # binary: uses the core library
└── core/
    ├── Cargo.toml      # inherits version/edition/rust-version
    └── src/lib.rs      # pure logic + unit tests
```

The root manifest is both a package and a workspace, so the repo's usual
`cargo run --manifest-path ...` still works while `core/` remains an independent
library crate.

## Demo

`cargo run --manifest-path day-33-cargo-workspaces/Cargo.toml` prints:

1. `--- Build script output ---`: `profile = debug`, the target triple, and a Unix epoch.
2. `--- Feature flags ---`: `core built WITHOUT the \`verbose\` feature` and `binary: verbose is OFF`.
3. `--- Workspace member ---`: `normalize("  HeLLo  ") = "hello"` and the `Stats` struct.

Then compare:

```sh
cargo run --manifest-path day-33-cargo-workspaces/Cargo.toml --features verbose
```

which prints `core built WITH the \`verbose\` feature` and `binary: verbose is ON`.

## Tasks

### 1. Add a third crate

Steps: create `util/` with `Cargo.toml` inheriting the workspace metadata and a
`pub fn slugify(&str) -> String`; add it to `[workspace] members` and as a path
dependency of the binary.

Acceptance: `cargo tree -p day-33-cargo-workspaces` shows `day-25-util`;
`slugify("Hello, World!") == "hello-world"` in a test; `cargo test --workspace` passes.

### 2. Add a `fast` feature

Steps: add `fast = []` to the binary's features; under `#[cfg(feature = "fast")]`
run a cheap path in `main`, otherwise the full path. Document the command.

Acceptance: `cargo run --features fast` prints the fast path; the default run prints
the full path; `cargo clippy --all-targets --all-features` is clean.

### 3. Rebuild only when the environment changes

Steps: add `println!("cargo:rerun-if-env-changed=DAY38_MODE");` to `build.rs` and
read `DAY38_MODE` with `option_env!` in `main`, defaulting to `"normal"`.

Acceptance: `DAY38_MODE=chaos cargo run` prints `chaos`; touching an unrelated
file does not rerun the build script (watch `cargo build -v`).

### 4. Inspect the graph

Steps: run `cargo tree -p day-33-cargo-workspaces`, `cargo metadata --no-deps --format-version 1`,
and `cargo test -p day-33-core`.

Acceptance: you can name (a) the direct dependency of the binary, (b) the workspace
root, and (c) the package that owns the five core tests.

### 5. Release profile

Steps: change `[profile.release] lto = true` to `lto = "thin"` (keep
`codegen-units = 1`); build `--release` and compare the binary size with
`ls -lh target/release/...`.

Acceptance: `cargo build --release` succeeds; the demo prints `profile = release`
and the epoch; you can explain why LTO slows the build but shrinks/fastens the binary.

## Stretch

- Add `[profile.dev.package."*"] opt-level = 2` and measure the first-build time.
- Publish `day-33-core` to a local registry (`cargo publish --dry-run` needs metadata).
- Add a `xtask` crate (a workspace member whose binary automates builds) and run it.
- Read the Cargo Book on `resolver = "3"` and list the three resolver changes.

## Definition of Done checklist

- [ ] `cargo run --manifest-path day-33-cargo-workspaces/Cargo.toml` shows all sections
- [ ] `cargo run --manifest-path day-33-cargo-workspaces/Cargo.toml --features verbose` flips both feature lines
- [ ] `cargo fmt --check --manifest-path day-33-cargo-workspaces/Cargo.toml` clean
- [ ] `cargo clippy --workspace --all-targets --manifest-path day-33-cargo-workspaces/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-33-cargo-workspaces/Cargo.toml` green (root + core)
- [ ] Quiz 25 in `quizzes.md` answered (workspaces, features, build scripts, profiles)

## Resources

- Cargo Book — workspaces: <https://doc.rust-lang.org/cargo/reference/workspaces.html>
- Cargo Book — features: <https://doc.rust-lang.org/cargo/reference/features.html>
- Cargo Book — build scripts: <https://doc.rust-lang.org/cargo/reference/build-scripts.html>
- Cargo Book — profiles: <https://doc.rust-lang.org/cargo/reference/profiles.html>
- `cargo tree`: <https://doc.rust-lang.org/cargo/commands/cargo-tree.html>
