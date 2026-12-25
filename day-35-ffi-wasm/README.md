# Day 35 — FFI, Safe Wrappers & wasm/PyO3 Survey

Part II — Beyond the Book · Prerequisite: Day 23 (advanced features) — optional appendix · Time: ~1–2h

> **Part II — Beyond the Book.** You should already know: Day 23 (advanced features) — optional appendix. New words are defined as they appear.
> Try-it boxes run in this page; the full project runs on your machine (commands below).

### Warm-up (runs in this page)
```rust,playground
fn main() {
    let mut data = [1, 2, 3, 4];
    let (left, _right) = data.split_at_mut(2);
    left[0] = 99;
    println!("{data:?}");
}
```
**Predict:** What array prints? **What happens:** `[99, 2, 3, 4]` — safe code can hand out two mutable halves that cannot overlap. The lesson shows where `unsafe` is truly needed.

## Objectives

- Export a C-ABI function and wrap it in a documented safe API.
- Move strings across the boundary with `CString`/`CStr` without leaks.
- Guarantee layout with `#[repr(C)]` and gate wasm glue with `cfg`.

## Pre-read

- Book Ch 19.1 (unsafe superpowers, `extern`, SAFETY comments).
- `std::ffi::{CString, CStr}` docs.

## Demo

```sh
cargo run --manifest-path day-35-ffi-wasm/Cargo.toml
cargo test --manifest-path day-35-ffi-wasm/Cargo.toml
```

Demo prints: `safe_add`, wrapping overflow, CString roundtrip, NUL rejection, `Point` layout, wasm note.

## Tasks

1. C export — `#[unsafe(no_mangle)] pub extern "C" fn add`.
   - Acceptance: symbol is C-ABI; overflow wraps (defined behavior).
2. Safe wrapper — `safe_add` with a SAFETY justification.
   - Acceptance: no `unsafe` blocks outside the wrapper + `from_c_ptr`.
3. C strings — `to_c_string` / `from_c_ptr` / `c_string_roundtrip` / `c_strlen`.
   - Acceptance: roundtrip preserves UTF-8; interior NUL errors.
4. `repr(C)` struct — `Point { x: f64, y: f64 }` with layout asserts.
   - Acceptance: size 16, align 8, offsets 0/8.
5. wasm gate — `wasm_glue` only on `target_arch = "wasm32"`.
   - Acceptance: host build prints `wasm_note()`; wasm target includes the module.

## Stretch

- Build for `wasm32-unknown-unknown` with `wasm-pack` + `wasm-bindgen`.
- Expose `Point` to Python via PyO3 (`#[pyclass]`).
- Add a `cbindgen` header generation step.

## Definition of Done

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` green (≥5 tests).
- Compiles as a normal host binary with zero non-std dependencies.

## Resources

- Book Ch 19.1 / 19.4
- wasm-bindgen guide: <https://rustwasm.github.io/wasm-bindgen/>
- PyO3 guide: <https://pyo3.rs/>

## Survey: wasm-bindgen vs PyO3 (summary)

| Axis | wasm-bindgen (+ wasm-pack) | PyO3 (+ maturin/setuptools-rust) |
|---|---|---|
| Host | Browser / Node / WASI via `wasm32-unknown-unknown` | CPython interpreter (native ext module) |
| ABI | wasm linear memory + generated JS glue | CPython C-API, GIL-aware |
| String passing | `JsValue` / `String` conversions in glue | `PyString` extractors, `#[pyfunction]` |
| Build | `wasm-pack build --target web` | `maturin develop` |
| Use when | Shipping Rust logic to the web | Speeding up Python or exposing Rust APIs |

Rule of thumb: browser/edge → wasm-bindgen; Python speedup → PyO3; both start
from the same discipline practiced here (C ABI, explicit ownership, safe wrappers).
