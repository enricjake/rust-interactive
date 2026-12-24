# Day 29 — OOP Features in Rust

Phase: Object-Oriented Patterns · Book Ch. 17 · ~60 min

## Objectives

- Encapsulate state with `pub` structs and private fields.
- Build a trait-object GUI (`Screen` + `Vec<Box<dyn Draw>>`).
- Model a blog `Post` state machine (Draft → PendingReview → Published).
- Contrast Rust traits/generics/composition with classical inheritance.

## Pre-read

- The Rust Book Ch. 17 (all sections).

## Demo

```sh
cargo run --manifest-path day-29-oop-features/Cargo.toml
```

Shows the averaging collection, the GUI render, the `Post` lifecycle
(content hidden until published), and the Rust-vs-OOP comparison.

## Tasks

1. Encapsulation
   - Steps: implement `AveragedCollection::{add, remove, average}` keeping the cached average consistent; return `None` on empty remove.
   - Acceptance: `cargo test --manifest-path day-29-oop-features/Cargo.toml averaged_collection` passes (2 tests).
2. Trait objects
   - Steps: implement `Draw` for `Button`/`SelectBox`; store both in one `Screen`; render via dynamic dispatch.
   - Acceptance: `screen_renders_all_widgets` passes.
3. State pattern
   - Steps: implement `State` for `Draft`/`PendingReview`/`Published`; gate `content()` on published.
   - Acceptance: `post_hides_content_until_published` and `post_approve_draft_is_noop` pass.
4. Rust-vs-OOP comparison
   - Steps: read the TASK 4 demo; extend `oop_comparison` with your own entry.
   - Acceptance: `oop_comparison_known_topics` passes.

## Stretch

- Reimplement `Post` as a type-state (generic `Post<State>`) and compare ergonomics.
- Add a third widget (e.g. `TextField`) without touching `Screen`.
- Implement `Default` manually instead of deriving and note the difference.

## Definition of Done

- `cargo fmt --check --manifest-path day-29-oop-features/Cargo.toml` clean.
- `cargo clippy --manifest-path day-29-oop-features/Cargo.toml --all-targets -- -D warnings` zero warnings.
- `cargo test --manifest-path day-29-oop-features/Cargo.toml` all green (6 tests).
- `cargo run --manifest-path day-29-oop-features/Cargo.toml` renders the screen and publishes the post.

## Resources

- The Rust Book Ch. 17.
- `std::boxed::Box`, trait objects reference.
