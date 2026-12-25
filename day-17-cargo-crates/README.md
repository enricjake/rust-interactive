# Day 17 — Cargo, Crates and Profiles (Book Ch 14)
You will learn what Cargo reads, what a version number promises, and why the same code can be built two different ways. Time: about 60 minutes. Try-it boxes run in this page — no install needed. The last section takes the same ideas to your own computer.

## Words you'll learn
| Word | What it means | Tiny example |
|---|---|---|
| Cargo | The tool that builds, runs, and tests a Rust project on your machine | `cargo run` |
| crate | One piece of Rust code that Cargo builds. A program crate makes an app; a library crate is only used by other code | this day's project |
| `Cargo.toml` | The recipe file at the project root. Cargo reads it before it builds anything | the `[package]` lines below |
| package | The `[package]` section of `Cargo.toml`: the crate's name, version, and edition (which version of the language rules to use) | `name = "my-app"` |
| dependency | Another crate your code uses, listed in `Cargo.toml` so Cargo downloads and builds it too | a crate you add by name |
| profile | A named set of build settings. The two built-in profiles are dev (fast to build) and release (fast to run) | dev / release |
| `debug_assertions` | Extra safety checks switched on in dev builds. `cfg!(debug_assertions)` is `true` in a normal `cargo run` | `cfg!(debug_assertions)` |
| semver | The version rule `MAJOR.MINOR.PATCH`. Major = breaking change, minor = new features that still work, patch = fixes | `1.4.2` |
| crates.io | The public website where crate authors publish crates, and from which Cargo downloads them | publishing a crate |
| workspace | A group of related crates that share one lock file (`Cargo.lock`, the list of exact versions used) and one build folder | several crates, one folder |
| quality gate | Your fixed list of checks that must pass before code counts as done | format, lint, test |

## Lesson
### 1. Cargo reads a recipe before it builds
A Cargo project is a folder. Inside it sits `Cargo.toml`, the recipe, and a `src` folder holding your `.rs` files. The recipe has a `[package]` section with lines like `name = "..."`, `version = "..."`, and `edition = "..."`. Below that, a `[dependencies]` section lists crates your code uses. This day's project lists none, so it needs no network.

Cargo itself cannot run in this page. The boxes below only print the same facts with plain Rust code. On your machine, Cargo does the real reading.

In Rust code, `cfg!(debug_assertions)` asks a compile-time question: "were debug checks switched on for this build?" The answer is fixed when the code is built, not while it runs.

```rust,playground
fn main() {
    if cfg!(debug_assertions) {
        println!("build kind: dev (debug checks on)");
    } else {
        println!("build kind: release (debug checks off)");
    }
}
```
**Predict:** Which line prints here?
**What happens:** It prints `build kind: dev (debug checks on)`. This page builds like a normal `cargo run`. On your machine, `cargo run --release` would take the other branch: checks off, and the code is tuned to run faster.

### 2. A version number is a promise
Semver means `MAJOR.MINOR.PATCH`, for example `1.4.2`. The major number (1) changes only when old code would break. The minor number (4) grows for new features that still work with old code. The patch number (2) grows for fixes.

When your recipe asks for a crate version like `1.4`, Cargo may upgrade to `1.9.0` but never to `2.0.0`, because the major promise would break. The exact versions chosen are pinned in `Cargo.lock`.

This box uses an example version string. It is not read from any file here; on your machine the string comes from `Cargo.toml`.

```rust,playground
fn main() {
    let version = "1.4.2";
    let parts: Vec<&str> = version.split('.').collect();
    println!("major: {}", parts[0]);
    println!("minor: {}", parts[1]);
    println!("patch: {}", parts[2]);
}
```
**Predict:** What three lines print?
**What happens:** It prints `major: 1`, `minor: 4`, `patch: 2`. `split('.')` cuts the string at each dot, and `collect()` gathers the pieces into a list.

### 3. Dev and release give the same answer
The dev profile builds fast. It keeps debug checks on and does little speed tuning. The release profile builds slower, because it spends time making the program run fast. It switches debug checks off.

Both profiles must give the same correct answer. Only the speed differs. Speed depends on your machine, so the box prints the answer, not a time.

```rust,playground
fn main() {
    let mut total: u64 = 0;
    for i in 0..10 {
        total += i;
    }
    println!("total: {total}");
}
```
**Predict:** What total prints? Would `--release` change it?
**What happens:** It prints `total: 45` (0+1+...+9). Release mode would print the same `45`, only faster. That is the whole point of profiles.

### 4. A fixed list of checks
A quality gate is your saved list of commands that must all pass. Common ones check formatting (tidy spacing), linting (style warnings), and tests. On your machine you run them from a terminal, a text window where you type commands.

This box just prints command names as text. It does not run Cargo. Running Cargo is the local-machine part of this day.

```rust,playground
fn main() {
    let checks = [
        "cargo fmt --check",
        "cargo clippy --all-targets -- -D warnings",
        "cargo test",
    ];
    for check in checks {
        println!("{check}");
    }
}
```
**Predict:** How many lines print, and what is the last one?
**What happens:** Three lines print. The last is `cargo test`. The middle one, `clippy` with `-D warnings`, means "treat every warning as an error and stop".

## Your turn
**1. Change the version promise.** Change the example version to `2.0.1`. The parts code below should then print the new parts. This is an example string in the page; on your machine the matching line lives in `Cargo.toml`.

```rust,playground
fn main() {
    let version = "1.4.2";
    let parts: Vec<&str> = version.split('.').collect();
    println!("major: {}", parts[0]);
    println!("minor: {}", parts[1]);
    println!("patch: {}", parts[2]);
}
```
**Check:** When finished, the output is exactly:
```text
major: 2
minor: 0
patch: 1
```

**2. Finish the quality gate list.** Add one more string to the list: `"cargo build --release"`. The loop already prints every item.

```rust,playground
fn main() {
    let checks = [
        "cargo fmt --check",
        "cargo clippy --all-targets -- -D warnings",
        "cargo test",
        // TODO: add "cargo build --release" as a fourth item.
    ];
    for check in checks {
        println!("{check}");
    }
}
```
**Check:** When finished, the output is exactly:
```text
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

## Take it to your machine
Cargo itself is the local-machine part of this day: only your computer can read `Cargo.toml`, apply a profile, or download dependencies. Run the real project with:

```sh
cargo run --manifest-path day-17-cargo-crates/Cargo.toml
cargo run --release --manifest-path day-17-cargo-crates/Cargo.toml
cargo test --manifest-path day-17-cargo-crates/Cargo.toml
cargo fmt --check --manifest-path day-17-cargo-crates/Cargo.toml
cargo clippy --all-targets --manifest-path day-17-cargo-crates/Cargo.toml -- -D warnings
cargo doc --no-deps --manifest-path day-17-cargo-crates/Cargo.toml
```

Old tasks, condensed. Work in `src/main.rs`:
1. Profile detection: `is_debug_build()` returns `cfg!(debug_assertions)`. Done when `cargo run` says DEBUG and `cargo run --release` says RELEASE.
2. Package metadata: `package_name()` / `package_version()` use `env!("CARGO_PKG_NAME")` and `env!("CARGO_PKG_VERSION")`, values Cargo fills in from `Cargo.toml` at build time. `opt_profile_hint()` uses `option_env!`, which gives `None` instead of failing when a variable is missing. Done when the test sees `day-17-cargo-crates` and `0.1.0`.
3. Embed the manifest: `include_str!("../Cargo.toml")` copies the recipe into the program at build time. Done when the test finds `[package]` and the crate name inside it.
4. Timing demo: `timed_workload` sums `0..iterations` with `u64` numbers; `timed_computation` times it with `Instant::now()`. Done when `timed_workload(10)` is `45`. Compare the printed elapsed time between dev and `--release`; the sum must match.
5. Print-only lists: `quality_gate_commands()` (five commands) and `publish_checklist()` (metadata, `cargo publish --dry-run`, semver). Done when both lists print. Never actually publish in this course.

Same lists, real tool: on your machine Cargo reads the recipe for real, picks the profile, and runs the checks for you.

## Recap
- Now you can point to the `[package]` lines in `Cargo.toml` and say what each one does.
- Now you can explain dev vs release profiles, and how to detect the build kind.
- Now you can read a semver number and say which part may change without breaking you.
- Now you can name a quality gate and run it locally.
- Now you know this page never runs Cargo; your machine does.

## Definition of Done
- [ ] I ran every Try-it box in the Lesson and predicted before looking.
- [ ] I finished both Your turn exercises and matched the Check output.
- [ ] `cargo fmt --check --manifest-path day-17-cargo-crates/Cargo.toml` is clean.
- [ ] `cargo clippy --all-targets --manifest-path day-17-cargo-crates/Cargo.toml -- -D warnings` shows no warnings, and `cargo test --manifest-path day-17-cargo-crates/Cargo.toml` passes.
- [ ] I ran both `cargo run` and `cargo run --release`, and nothing was published to crates.io.
- [ ] I answered the Day 17 quiz in `quizzes.md`, and marked Day 17 in my progress tracker.

## Resources
- Book Ch 14 (More about Cargo): <https://doc.rust-lang.org/book/ch14-00-more-about-cargo.html> — follow this chapter in the same order as this lesson.
- Explanations and examples are written for this course and follow *The Rust Programming Language* (Steve Klabnik & Carol Nichols), freely available under CC BY-SA 4.0 — see the link above.
- Cargo Book, semver rules: <https://doc.rust-lang.org/cargo/reference/semver.html>
- Cargo Book, publishing a crate: <https://doc.rust-lang.org/cargo/reference/publishing.html>

## Stretch (optional)
- Add a `[profile.dev]` setting such as `opt-level = 1` on your machine, then compare dev timing before and after.
- Run `cargo doc --no-deps` locally and open the generated pages for this crate.
