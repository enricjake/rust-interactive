# Day 34 — Modern std & Edition 2024

Part II — Beyond the Book · Prerequisite: Day 25 (the Book finished) · Time: ~75 min

> **Part II — Beyond the Book.** You should already know: Day 25 (the Book finished). New words are defined as they appear.
> Try-it boxes run in this page; the full project runs on your machine (commands below).

### Warm-up (runs in this page)
```rust,playground
use std::sync::LazyLock;
static GREETING: LazyLock<String> = LazyLock::new(|| "hello".to_uppercase());
fn main() {
    println!("{}", &*GREETING);
    println!("{}", &*GREETING);
}
```
**Predict:** How many times does the closure run? **What happens:** `HELLO` twice, built once — LazyLock initializes on first use and caches after that.

## Objectives

- Initialize process-wide state with `OnceLock` and `LazyLock` (no `lazy_static`).
- Flatten early returns with `let-else` and combine patterns with **let chains**.
- Choose `Box<str>` / `Rc<str>` / `Arc<str>` when a `String` is more than you need.
- Use `Option::is_some_and` / `inspect` and `Result::inspect` / `inspect_err`.
- Use `#[expect]` instead of `#[allow]` so a stale suppression fails the build.
- List the edition-2024 changes that affect day-to-day code.

## Pre-read

- Edition Guide — Rust 2024: <https://doc.rust-lang.org/edition-guide/rust-2024/index.html>
- `OnceLock`: <https://doc.rust-lang.org/std/sync/struct.OnceLock.html>
- `LazyLock`: <https://doc.rust-lang.org/std/sync/struct.LazyLock.html>
- `let-else`: <https://doc.rust-lang.org/rust-by-example/flow_control/let_else.html>
- Let chains (Rust 1.88 release notes): <https://blog.rust-lang.org/2025/06/26/Rust-1.88.0/>

## Edition 2024 in one screen

| Change | What it means for you |
|---|---|
| `unsafe extern` | `extern "C" { ... }` must be written `unsafe extern "C" { ... }` |
| `unsafe_op_in_unsafe_fn` | An `unsafe fn` body is no longer an implicit `unsafe` block; add one |
| `gen` reserved | `gen` is a keyword; rename variables/closures called `gen` |
| RPIT capture | `-> impl Trait` captures every in-scope lifetime by default |
| Let chains | `if let Some(x) = a && x > 0 { ... }` is stable |
| Temporary scopes | Tail-expression and `if let` temporaries drop at different points |
| `static mut` | References to `static mut` are denied by default |

## Demo

`cargo run --manifest-path day-34-modern-std-edition/Cargo.toml` prints:

1. `--- OnceLock ---`: the same `&'static Config` on both calls (`same address = true`).
2. `--- LazyLock ---`: `["alpha","beta","gamma"]` materialized on first deref.
3. `--- let-else ---`: two valid pairs, two rejections.
4. `--- let chains ---`: `"key:value"` accepted, `"ab:c"` and `"nope"` rejected.
5. `--- compact strings ---`: `Box<str>` length, `Rc<str>` / `Arc<str>` values.
6. `--- inspect / is_some_and ---`: side effects mid-chain, then filtering.
7. `--- black_box ---`: a checksum the optimizer cannot precompute away.

## Tasks

### 1. `LazyLock<Config>`

Steps: replace the `OnceLock<Config>` with `static CONFIG: LazyLock<Config>` and
delete `get_or_init` at the call site. Compare the two APIs in a comment.

Acceptance: `config()` still returns `&'static Config`; the demo prints the same
values; a test asserts `std::ptr::eq(config(), config())`.

### 2. `parse_point` with `let-else`

Steps: write `fn parse_point(input: &str) -> Option<(i32, i32)>` for `"x,y"` using
two `let-else` statements; call it with `"1,2"`, `"1"`, `"a,2"`, `"1,b"`.

Acceptance: only `"1,2"` parses; a test covers all four inputs.

### 3. Let-chain guard

Steps: extend `classify` so `"key:value:extra"` is accepted only when the middle
segment is non-empty. Use a single let chain, no nested `if`.

Acceptance: `classify(Some("a:b:c")) == "key:value"` and
`classify(Some("a::c")) == "other"`; both tested.

### 4. `Box<[T]>` and `Arc<str>` sharing

Steps: build a `Box<[i32]>` from a `Vec`, iterate it, and share an `Arc<str>`
across two threads with `std::thread::spawn`; join both.

Acceptance: the boxed slice sums correctly and both threads print the same string;
`cargo test` passes.

### 5. Prove `#[expect]` is load-bearing

Steps: change `unused_helper` to `pub fn` and use it once, so `dead_code` no longer
fires. Run `cargo clippy -- -D warnings` and read `unfulfilled_lint_expectations`.
Revert.

Acceptance: the temporary build fails with an unfulfilled expectation; the reverted
build is clean.

## Stretch

- Replace `LazyLock<Vec<&str>>` with `LazyLock<HashMap<&str, u32>>` and look up a key.
- Use `Result::inspect_err` to log a parse failure without consuming the error.
- Read the edition guide's "RPIT lifetime capture" page and write a function that
  only compiles under edition 2024.
- Run `cargo fix --edition` on a copy of an older day and inspect the diff.

## Definition of Done checklist

- [ ] `cargo run --manifest-path day-34-modern-std-edition/Cargo.toml` shows all seven sections
- [ ] `cargo fmt --check --manifest-path day-34-modern-std-edition/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-34-modern-std-edition/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-34-modern-std-edition/Cargo.toml` all green (≥ 9 tests)
- [ ] Quiz 31 in `quizzes.md` answered (`OnceLock`, `LazyLock`, let chains, edition 2024)

## Resources

- Edition Guide: <https://doc.rust-lang.org/edition-guide/rust-2024/index.html>
- `OnceLock`: <https://doc.rust-lang.org/std/sync/struct.OnceLock.html>
- `LazyLock`: <https://doc.rust-lang.org/std/sync/struct.LazyLock.html>
- `#[expect]` lint attribute: <https://doc.rust-lang.org/reference/attributes/diagnostics.html#the-expect-attribute>
- `std::hint::black_box`: <https://doc.rust-lang.org/std/hint/fn.black_box.html>
