// Day 39 — FFI, Safe Wrappers & the wasm/PyO3 Landscape (Book Ch 19.1/19.4 survey)
// Concepts: extern "C" ABI, #[unsafe(no_mangle)], SAFETY contracts, safe
// wrappers, CString/CStr ownership, #[repr(C)] layout, cfg-gated wasm stubs.
//
// Run demo: `cargo run --manifest-path day-39-ffi-wasm/Cargo.toml`
// Tests:    `cargo test --manifest-path day-39-ffi-wasm/Cargo.toml`
//
// TASKS:
// 1. Expose a C-ABI `add` function and call it only via a safe wrapper.
// 2. Round-trip a Rust &str through CString -> C pointer -> CStr -> String.
// 3. Define a #[repr(C)] struct and assert its layout.
// 4. Gate wasm-only glue with #[cfg(target_arch = "wasm32")].
//
// SURVEY (see README.md for the full write-up):
// - wasm-bindgen + wasm-pack: Rust <-> JS glue for browsers/Node.
// - PyO3: native Python extension modules written in Rust.
// This binary stays std-only and compiles normally on the host.

use std::ffi::{CStr, CString, NulError};
use std::os::raw::{c_char, c_int};

// ---------------------------------------------------------------------------
// 1. C-ABI export + safe wrapper.
// ---------------------------------------------------------------------------

/// Add two 32-bit ints with the C ABI so C/Python/wasm hosts can link it.
///
/// # Safety
///
/// - Takes/returns plain `c_int` by value: no pointers, no aliasing, no
///   lifetimes, so there is no way for a caller to violate memory safety
///   through this signature itself.
/// - Uses `wrapping_add` deliberately: C `int` overflow is UB, Rust debug
///   overflow panics; wrapping gives one defined behavior everywhere.
/// - `#[unsafe(no_mangle)]` (Edition 2024 spelling) keeps the symbol name
///   stable for foreign linkers. The function is declared `unsafe` because
///   foreign callers are outside Rust's safety invariants; Rust code must
///   therefore call it inside `unsafe` and justify it (see `safe_add`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn add(left: c_int, right: c_int) -> c_int {
    left.wrapping_add(right)
}

/// Safe wrapper: the only way Rust code in this crate calls `add`.
///
/// SAFETY: `add` takes integers by value and touches no shared state, so
/// calling it cannot break Rust's aliasing/lifetime invariants.
pub fn safe_add(left: i32, right: i32) -> i32 {
    // SAFETY: justified above; no pointers cross the boundary.
    unsafe { add(left, right) }
}

// ---------------------------------------------------------------------------
// 2. C-string handling: ownership stays explicit.
// ---------------------------------------------------------------------------

/// Convert Rust &str -> CString (fails if the input contains a NUL byte).
/// Returning Result keeps the NUL-byte edge case visible, not panicky.
pub fn to_c_string(text: &str) -> Result<CString, NulError> {
    CString::new(text)
}

/// Read a C string pointer back into a Rust String.
///
/// # Safety
/// The caller must guarantee `ptr` is non-null, points to a valid NUL
/// terminated C string, and stays alive for this call.
pub unsafe fn from_c_ptr(ptr: *const c_char) -> Result<String, String> {
    if ptr.is_null() {
        return Err(String::from("null C string pointer"));
    }
    // SAFETY: upheld by the caller per the contract above.
    let viewed = unsafe { CStr::from_ptr(ptr) };
    match viewed.to_str() {
        Ok(text) => Ok(text.to_string()),
        Err(err) => Err(format!("C string was not valid UTF-8: {err}")),
    }
}

/// Full roundtrip: &str -> CString -> raw ptr -> CStr -> String.
/// Proves ownership discipline: the CString must outlive the raw pointer.
pub fn c_string_roundtrip(text: &str) -> Result<String, String> {
    let owned = match to_c_string(text) {
        Ok(c) => c,
        Err(err) => return Err(format!("interior NUL byte: {err}")),
    };
    // SAFETY: `owned` is alive for the whole call, and CString guarantees
    // a valid NUL-terminated buffer, so `as_ptr` upholds `from_c_ptr`.
    unsafe { from_c_ptr(owned.as_ptr()) }
}

/// Byte length of a C string as seen from the C side (excludes the NUL).
pub fn c_strlen(text: &str) -> Result<usize, String> {
    let owned = match to_c_string(text) {
        Ok(c) => c,
        Err(err) => return Err(format!("interior NUL byte: {err}")),
    };
    // SAFETY: same justification as `c_string_roundtrip`.
    let len = unsafe {
        let viewed = CStr::from_ptr(owned.as_ptr());
        viewed.to_bytes().len()
    };
    Ok(len)
}

// ---------------------------------------------------------------------------
// 3. #[repr(C)] struct with a guaranteed field order for foreign code.
// ---------------------------------------------------------------------------

/// A 2-D point with C layout: `x` first, then `y`, no reordering.
/// C, Python (ctypes), and wasm hosts can map this to an identical struct.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn magnitude_squared(self) -> f64 {
        self.x * self.x + self.y * self.y
    }
}

// ---------------------------------------------------------------------------
// 4. Conditional wasm glue — compiled only for the wasm32 target.
// ---------------------------------------------------------------------------

/// wasm32-only entry point shape (what wasm-bindgen would wrap).
/// This module vanishes entirely on host builds, proving cfg-gating works.
#[cfg(target_arch = "wasm32")]
pub mod wasm_glue {
    /// Placeholder for a `#[wasm_bindgen]` export: adds in wasm land.
    pub fn wasm_add(left: i32, right: i32) -> i32 {
        left.wrapping_add(right)
    }
}

/// Host-visible note about what the wasm target would do.
#[cfg(not(target_arch = "wasm32"))]
pub fn wasm_note() -> &'static str {
    "wasm glue is cfg-gated out on host builds; target wasm32-unknown-unknown to include it"
}

// ---------------------------------------------------------------------------
// Demo entry point.
// ---------------------------------------------------------------------------

fn run_demo() {
    println!("=== Day 39: FFI + wasm/PyO3 survey ===\n");

    println!("safe_add(20, 22) = {}", safe_add(20, 22));
    println!("safe_add(i32::MAX, 1) wraps to {}", safe_add(i32::MAX, 1));

    match c_string_roundtrip("hello, C!") {
        Ok(back) => println!("CString roundtrip: {back:?}"),
        Err(err) => eprintln!("CString roundtrip failed: {err}"),
    }
    match c_strlen("hello") {
        Ok(len) => println!("c_strlen(\"hello\") = {len}"),
        Err(err) => eprintln!("c_strlen failed: {err}"),
    }
    match to_c_string("bad\0input") {
        Ok(_) => println!("unexpected: NUL input accepted"),
        Err(_) => println!("NUL input correctly rejected by CString::new"),
    }

    let point = Point::new(3.0, 4.0);
    println!(
        "Point {{ x: {}, y: {} }}, |p|^2 = {}, size = {} bytes",
        point.x,
        point.y,
        point.magnitude_squared(),
        std::mem::size_of::<Point>()
    );
    println!("{}", wasm_note());
    println!("\nSee README.md for the wasm-bindgen / PyO3 survey.");
}

fn main() {
    run_demo();
}

// ---------------------------------------------------------------------------
// Tests (>=5): wrapper math, CString roundtrip, repr(C) layout.
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrapper_adds_correctly() {
        assert_eq!(safe_add(2, 3), 5);
        assert_eq!(safe_add(-4, 4), 0);
    }

    #[test]
    fn wrapper_wraps_on_overflow() {
        assert_eq!(safe_add(i32::MAX, 1), i32::MIN);
    }

    #[test]
    fn c_string_roundtrip_preserves_text() {
        assert_eq!(c_string_roundtrip("hello").unwrap(), "hello");
        assert_eq!(c_string_roundtrip("").unwrap(), "");
        assert_eq!(c_string_roundtrip("héllo 🦀").unwrap(), "héllo 🦀");
    }

    #[test]
    fn c_string_rejects_interior_nul() {
        assert!(to_c_string("a\0b").is_err());
        assert!(c_string_roundtrip("a\0b").is_err());
    }

    #[test]
    fn c_strlen_counts_bytes_without_nul() {
        assert_eq!(c_strlen("hello").unwrap(), 5);
        assert_eq!(c_strlen("").unwrap(), 0);
    }

    #[test]
    fn repr_c_point_layout() {
        // f64 is 8 bytes / 8-aligned on every supported target, so a
        // two-field repr(C) Point must be exactly 16 bytes, 8-aligned,
        // with x at offset 0 and y at offset 8.
        assert_eq!(std::mem::size_of::<Point>(), 16);
        assert_eq!(std::mem::align_of::<Point>(), 8);
        assert_eq!(std::mem::offset_of!(Point, x), 0);
        assert_eq!(std::mem::offset_of!(Point, y), 8);
    }

    #[test]
    fn point_math() {
        let point = Point::new(3.0, 4.0);
        assert_eq!(point.magnitude_squared(), 25.0);
    }
}
