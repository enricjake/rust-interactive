# Day 09 — Packages, Crates & Modules

Phase: Modularity · Book: Ch 7 · Time: ~75 min

## Objectives

- Distinguish package (Cargo.toml) vs crate (`src/main.rs` binary root) vs module.
- Read file modules `src/warehouse.rs` (`pub mod inventory`, `deliver`, `pub(crate) audit`)
  and `src/front_of_house.rs` (`pub mod hosting`, private `mod serving`).
- Trace the inline module `garden` (struct `Vegetable`, nested `tools::report`, `super::`).
- Use absolute (`crate::warehouse::...`) vs aliased (`use ... as inv`) paths.
- Predict privacy errors for `sort_shelf`, `seat_at_table`, `serving::take_order`.

## Pre-read

- Book Ch 7 (Packages, Crates, Modules): <https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html>
- Book Ch 7.2 (Modules & privacy): <https://doc.rust-lang.org/book/ch07-02-defining-modules-to-control-scope-and-privacy.html>
- Video: Let's Get Rusty (modules episode): <https://www.youtube.com/@letsgetrusty>

## Demo

`cargo run --manifest-path day-09-modules/Cargo.toml` prints:

1. `=== Day 09: Packages, Crates, and Modules ===` header.
2. `pkg1 valid? true` + two `📦 '...' | ..kg | expedited=.. | cost=$..` lines via
   `inventory::list_package` (called directly and via the `inv` alias).
3. `🚚 Delivering 'Mechanical Keyboard' ...` + `🔍 Warehouse audit complete` (`pub(crate)`).
4. `🪑 Added 'Alice' to the waitlist.` + seating line, then `📝 Taking order` via
   public wrapper `relay_order()` (private `serving` stays hidden).
5. `🌱 Garden report: 'Carrot' x12` via `garden::tools::report` (nested `super::` path).
6. The module-tree summary (crate → `warehouse` → `inventory`, `front_of_house`, `garden`).

## Tasks

### 1. Predict the privacy errors

Steps: uncomment each marked line one at a time — `warehouse::sort_shelf()`,
`hosting::seat_at_table("Bob")`, `serving::take_order()` — predict the error first.

Acceptance: each fails with `E0603` (private module) or `E0624`/`E0603` (private
associated fn); all three stay commented and the build is green.

### 2. Absolute vs aliased paths

Steps: in `main`, construct one `Package` via the full `crate::warehouse::inventory::Package::new`
and one via the `inv` alias; assert both names with `assert_eq!`.

Acceptance: `cargo run --manifest-path day-09-modules/Cargo.toml` output unchanged and
both constructions compile side by side.

### 3. Add a public API over a private helper

Steps: in `warehouse::inventory`, add `pub fn describe(pkg: &Package) -> String` that
calls private `validate_weight`; print it for `pkg1` in `main`.

Acceptance: `cargo run --manifest-path day-09-modules/Cargo.toml` prints your description
line (name + valid flag) without exposing `validate_weight`.

### 4. New file module `shipping`

Steps: create `src/shipping.rs` with `pub fn label(pkg: &crate::warehouse::inventory::Package) -> String`,
declare `mod shipping;` in `main.rs`, and print a label for `pkg2`.

Acceptance: `cargo run --manifest-path day-09-modules/Cargo.toml` prints the shipping label;
deleting `mod shipping;` fails with `E0432/E0583` (unresolved module) — try it, then restore.

### 5. `pub(crate)` boundary

Steps: mark a new helper in `warehouse` as `pub(crate)`, call it from `main`;
then try `pub(self)`/`private` and predict which call sites break.

Acceptance: `pub(crate)` version compiles and runs; the private version fails with
`E0603`, and you can state why `pub(crate)` exists for crate-internal APIs.

## Stretch

- Re-export with `pub use warehouse::inventory::Package;` at the root and shorten one call site.
- Split `garden` into `src/garden.rs` + `src/garden/tools.rs` (or `garden/mod.rs` style) keeping `report` working.

## Definition of Done checklist

- [ ] `cargo run --manifest-path day-09-modules/Cargo.toml` shows warehouse + hosting + garden sections
- [ ] `cargo fmt --check --manifest-path day-09-modules/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-09-modules/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-09-modules/Cargo.toml` passes (no built-in tests; yours from Tasks if added)
- [ ] Matching quiz in `quizzes.md` answered (packages vs crates, `mod`/`use`/`pub`)

## Resources

- Rust Book Ch 7: <https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html>
- Rust reference (modules): <https://doc.rust-lang.org/reference/items/modules.html>
- Rustlings (modules): <https://github.com/rust-lang/rustlings>
- Exercism Rust track: <https://exercism.org/tracks/rust>
