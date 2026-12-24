# Day 32 — Advanced Features & Unsafe Rust

Phase: Advanced Rust · Book Ch. 19 (19.1, 19.4, 19.5 core + 19.2–19.3 survey) · ~75 min

## Objectives

- Build safe abstractions over `unsafe` (raw-pointer `split_at_mut`).
- Wrap an `unsafe fn` in a checked safe API.
- Declare and call an `extern "C"` function.
- Replace `static mut` with atomics and explain why.
- Use `!`, newtypes, associated types, default type params, supertraits.

## Pre-read

- The Rust Book Ch. 19.1 (unsafe), 19.4 (advanced types), 19.5 (macros survey).
- Skim 19.2 (advanced traits) and 19.3 (advanced types/newtype).

## Demo

```sh
cargo run --manifest-path day-32-advanced-unsafe/Cargo.toml
```

Splits an array via raw pointers, reads a byte through a safe wrapper,
calls a C-ABI function, bumps an atomic counter, and demos `!`/newtypes/traits.

## Tasks

1. `my_split_at_mut`
   - Steps: read the `// SAFETY:` comment; verify `mid <= len` assert; mutate one half and observe aliasing-free split.
   - Acceptance: `cargo test --manifest-path day-32-advanced-unsafe/Cargo.toml split_` passes (3 tests).
2. `unsafe fn` + safe wrapper
   - Steps: read `dangerous_read_byte`'s `# Safety` contract; confirm `safe_first_byte` discharges it via the borrow checker.
   - Acceptance: `safe_first_byte_reads` passes; every `unsafe` block has a `// SAFETY:` comment.
3. `extern "C"`
   - Steps: call `call_c_inc`; verify saturation at `u32::MAX`.
   - Acceptance: `c_inc_saturates` passes.
4. Atomics over `static mut`
   - Steps: read the TASK 4 comment; bump `EVENT_COUNT` via `record_event`.
   - Acceptance: `grep -rnE '^[[:space:]]*static mut' day-32-advanced-unsafe/src` returns nothing (only comments mention it).
5. Advanced types/traits
   - Steps: run the newtype speed calc, `Legs` associated-type iteration, `AddOffset` default-param demo, `OutlinePrint` supertrait.
   - Acceptance: `newtype_speed`, `legs_iterator_sums`, `add_offset_both_impls`, `outline_uses_display` pass.

## Stretch

- Implement a tiny `MyBox<T>` with `Deref` (Book 19.2) and test deref coercion.
- Write a `macro_rules!` helper (Book 19.5 survey) for test fixtures.
- Audit with `cargo clippy -- -W clippy::undocumented_unsafe_blocks`.

## Definition of Done

- `cargo fmt --check --manifest-path day-32-advanced-unsafe/Cargo.toml` clean.
- `cargo clippy --manifest-path day-32-advanced-unsafe/Cargo.toml --all-targets -- -D warnings` zero warnings.
- `cargo test --manifest-path day-32-advanced-unsafe/Cargo.toml` all green (10 tests).
- `cargo run --manifest-path day-32-advanced-unsafe/Cargo.toml` completes; no `static mut` in `src/`.

## Resources

- The Rust Book Ch. 19.
- `std::slice::from_raw_parts_mut`, `std::sync::atomic` docs.
- Rustonomicon (unsafe rules reference).
