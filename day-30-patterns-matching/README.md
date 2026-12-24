# Day 30 — Patterns & Matching

Phase: Idiomatic Rust · Book Ch. 18 · ~60 min

## Objectives

- Match on literals, ranges, and guards.
- Destructure structs, tuples, and enums.
- Bind with `@` and ignore with `_` / `..`.
- Simplify with `if let`, `while let`, `let-else`, and `matches!`.

## Pre-read

- The Rust Book Ch. 18 (all sections).

## Demo

```sh
cargo run --manifest-path day-30-patterns-matching/Cargo.toml
```

Classifies numbers, parses headers, destructures points/messages/tickets,
and drains a stack with `while let`.

## Tasks

1. `classify_number` (guards)
   - Steps: order literal → range → guarded arms; cover zero, 1|2, 3..=9, negative even/odd, positive even/odd.
   - Acceptance: `cargo test --manifest-path day-30-patterns-matching/Cargo.toml classify_covers_arms` passes.
2. `parse_header` (`let-else`)
   - Steps: split on `:`; reject empty keys/values; implement `header_value_len` with `let-else`.
   - Acceptance: `parse_header_ok_and_malformed` and `header_value_len_uses_let_else` pass.
3. Destructuring
   - Steps: implement `quadrant`, `first_and_last`, `describe_message`.
   - Acceptance: `quadrant_and_tuple_destructure` and `describe_message_variants` pass.
4. `@` bindings and ignoring
   - Steps: implement `ticket_price` with `@ 100..=500` / `@ 0..=20`; implement `y_only` with `..`.
   - Acceptance: `ticket_price_and_vip` passes.
5. `if let` / `while let` / `matches!`
   - Steps: implement `shout_if_write`, `drain_stack`, `is_vip`, `is_free_or_quit_msg`.
   - Acceptance: `if_while_matches_helpers` passes.

## Stretch

- Add an irrefutable-vs-refutable `let` example that fails to compile; document why.
- Rewrite one `match` with `matches!` + guard and compare readability.
- Parse `Key=Value` lines with `@` range checks on the value length.

## Definition of Done

- `cargo fmt --check --manifest-path day-30-patterns-matching/Cargo.toml` clean.
- `cargo clippy --manifest-path day-30-patterns-matching/Cargo.toml --all-targets -- -D warnings` zero warnings.
- `cargo test --manifest-path day-30-patterns-matching/Cargo.toml` all green (7 tests).
- `cargo run --manifest-path day-30-patterns-matching/Cargo.toml` prints all five task sections.

## Resources

- The Rust Book Ch. 18.
- Rust Reference: Patterns and Match.
