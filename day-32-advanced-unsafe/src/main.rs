// Day 32 — Advanced Features & Unsafe Rust
//
// The Book Ch. 19 (19.1, 19.4, 19.5 core + survey of 19.2–19.3).
// Safe abstractions over `unsafe`: a `split_at_mut` reimplementation
// with raw pointers + `// SAFETY:` comments, an `unsafe fn` with a safe
// wrapper, an `extern "C"` demo, atomics instead of `static mut`,
// the never type `!`, the newtype pattern, and advanced-trait bits
// (associated types, default type params, supertraits).
//
// Run: `cargo run --manifest-path day-32-advanced-unsafe/Cargo.toml`
//
// TASKS:
// 1. Reimplement `split_at_mut` with raw pointers (SAFETY justified).
// 2. Wrap an `unsafe fn` in a checked safe wrapper.
// 3. Declare + call an `extern "C"` function.
// 4. Replace `static mut` with `AtomicUsize` (and explain why).
// 5. Use the never type `!`, newtypes, associated types, default
//    type params, and supertraits.
//
// Every `unsafe` block below carries a `// SAFETY:` comment explaining
// why the operation is sound. No `static mut` appears in this file:
// mutable globals without synchronization are data races, which are
// undefined behaviour — atomics (or `Mutex`) are the fix.

use std::fmt::Display;
use std::sync::atomic::{AtomicUsize, Ordering};

// ---------------------------------------------------------------------------
// TASK 1: split_at_mut over raw pointers.
// ---------------------------------------------------------------------------

/// Split a mutable slice at `mid`, like `slice::split_at_mut`.
///
/// # Panics
/// Panics if `mid > values.len()`.
#[must_use]
pub fn my_split_at_mut(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = values.len();
    assert!(mid <= len, "mid {mid} out of bounds for len {len}");
    let ptr = values.as_mut_ptr();
    // SAFETY: `ptr` is valid for `len` elements for the lifetime of the
    // `&mut` borrow, which guarantees uniqueness. `mid <= len`, so
    // `[0, mid)` and `[mid, len)` are disjoint valid ranges, and the
    // returned borrows inherit the original exclusive lifetime.
    unsafe {
        (
            std::slice::from_raw_parts_mut(ptr, mid),
            std::slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}

// ---------------------------------------------------------------------------
// TASK 2: unsafe fn + safe wrapper.
// ---------------------------------------------------------------------------

/// Read the byte at `ptr` without checking anything.
///
/// # Safety
/// Caller must guarantee `ptr` is valid, aligned, non-null, and points to
/// initialised memory that is not concurrently mutated.
unsafe fn dangerous_read_byte(ptr: *const u8) -> u8 {
    // SAFETY: upheld by the caller per this function's `# Safety` contract.
    unsafe { *ptr }
}

/// Safe wrapper: the borrow checker guarantees the reference is valid,
/// so the `unsafe` precondition is discharged by the type system.
#[must_use]
pub fn safe_first_byte(values: &[u8]) -> Option<u8> {
    if values.is_empty() {
        return None;
    }
    // SAFETY: `as_ptr` is valid for `len` readable bytes; the slice is
    // non-empty and alive for this call, so offset 0 is in bounds.
    unsafe { Some(dangerous_read_byte(values.as_ptr())) }
}

// ---------------------------------------------------------------------------
// TASK 3: extern "C" demo. The function below uses the C ABI so it could
// be called from (or match) C code. A Rust-defined `extern "C" fn` is
// called like a normal safe function; calling a *foreign-declared*
// function (see `abs` below) is `unsafe` because the compiler cannot
// verify contracts across the FFI boundary.
// ---------------------------------------------------------------------------

/// Simple saturating increment with the C ABI.
extern "C" fn c_saturating_inc(x: u32) -> u32 {
    x.saturating_add(1)
}

/// Direct call: safe because the callee is defined in this binary.
#[must_use]
pub fn call_c_inc(x: u32) -> u32 {
    c_saturating_inc(x)
}

// Foreign declaration (libc `abs`). Edition 2024 requires `unsafe extern`
// for foreign blocks: merely declaring FFI is an explicit opt-in.
unsafe extern "C" {
    fn abs(input: i32) -> i32;
}

/// Safe wrapper around libc `abs`.
#[must_use]
pub fn call_abs(x: i32) -> i32 {
    if x == i32::MIN {
        // `abs(i32::MIN)` overflows; saturate instead of invoking UB.
        return i32::MAX;
    }
    // SAFETY: `abs` is a pure libc function, valid for every `i32`
    // except `i32::MIN`, which is excluded above. No pointers, no globals.
    unsafe { abs(x) }
}

// ---------------------------------------------------------------------------
// TASK 4: atomics instead of `static mut`.
// `static mut` allows unsynchronised mutation from anywhere — a data race
// if two threads write (or read+write) concurrently, which is instant UB.
// `AtomicUsize` performs the same global counting with hardware atomicity.
// ---------------------------------------------------------------------------

/// Process-wide event counter. `SeqCst` keeps the demo easy to reason about.
static EVENT_COUNT: AtomicUsize = AtomicUsize::new(0);

/// Record one event, returning the new total.
pub fn record_event() -> usize {
    EVENT_COUNT.fetch_add(1, Ordering::SeqCst).saturating_add(1)
}

/// Read the current total without mutating.
#[must_use]
pub fn event_count() -> usize {
    EVENT_COUNT.load(Ordering::SeqCst)
}

// ---------------------------------------------------------------------------
// TASK 5a: never type `!` — a function that cannot return.
// ---------------------------------------------------------------------------

/// Abort the program with context. `-> !` tells the compiler the code
/// after a call is unreachable, so callers need no dummy return value.
pub fn fatal(message: &str) -> ! {
    panic!("fatal: {message}")
}

/// Parse a port or diverge via `fatal` (no `unwrap` needed).
#[must_use]
pub fn parse_port_or_fatal(text: &str) -> u16 {
    match text.trim().parse::<u16>() {
        Ok(port) => port,
        Err(_) => fatal("port must be 0-65535"),
    }
}

// ---------------------------------------------------------------------------
// TASK 5b: newtype pattern — distinct types over one representation.
// ---------------------------------------------------------------------------

/// Metres — cannot be mixed up with `Seconds` at compile time.
/// (Book 19.3 surveys newtypes for the orphan rule + type safety.)
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Metres(pub f64);

/// Seconds — same inner type, incompatible outer type.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Seconds(pub f64);

impl Metres {
    #[must_use]
    pub fn speed_over(self, time: Seconds) -> f64 {
        if time.0 == 0.0 {
            f64::INFINITY
        } else {
            self.0 / time.0
        }
    }
}

// ---------------------------------------------------------------------------
// TASK 5c: advanced traits — associated types, default type params,
// supertraits (Book 19.2–19.3 survey with runnable examples).
// ---------------------------------------------------------------------------

/// Associated type: each `Iterator`-like impl picks its own `Item`.
/// Here a minimal distance iterator over a route's legs.
pub struct Legs {
    legs: Vec<f64>,
    index: usize,
}

impl Legs {
    #[must_use]
    pub fn new(legs: Vec<f64>) -> Self {
        Self { legs, index: 0 }
    }
}

pub trait DistanceIter {
    type Item;
    fn next_leg(&mut self) -> Option<Self::Item>;
}

impl DistanceIter for Legs {
    type Item = f64;
    fn next_leg(&mut self) -> Option<Self::Item> {
        let leg = *self.legs.get(self.index)?;
        self.index += 1;
        Some(leg)
    }
}

/// Default type param: `Add<Rhs = Self>`-style — callers can override it.
/// `Metres + Metres` works by default; `Metres + f64` also works via the
/// second impl, mirroring `std::ops::Add`'s `Rhs = Self` default.
pub trait AddOffset<Rhs = Self> {
    type Output;
    fn add_offset(self, rhs: Rhs) -> Self::Output;
}

impl AddOffset for Metres {
    type Output = Metres;
    fn add_offset(self, rhs: Self) -> Self::Output {
        Metres(self.0 + rhs.0)
    }
}

impl AddOffset<f64> for Metres {
    type Output = Metres;
    fn add_offset(self, rhs: f64) -> Self::Output {
        Metres(self.0 + rhs)
    }
}

/// Supertrait: `OutlinePrint` requires `Display` first, then reuses it.
pub trait OutlinePrint: Display {
    fn outline_print(&self) -> String {
        let inner = self.to_string();
        let border = "*".repeat(inner.len() + 4);
        format!("{border}\n* {inner} *\n{border}")
    }
}

impl Display for Metres {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} m", self.0)
    }
}

impl OutlinePrint for Metres {}

fn main() {
    println!("=== Day 32: Advanced Features & Unsafe Rust ===\n");

    // TASK 1.
    println!("--- Task 1: safe split_at_mut over raw pointers ---");
    let mut values = [1, 2, 3, 4, 5, 6];
    let (left, right) = my_split_at_mut(&mut values, 3);
    left.iter_mut().for_each(|x| *x *= 10);
    println!(" left x10: {left:?}, right untouched: {right:?}");
    println!(" full array now: {values:?}\n");

    // TASK 2.
    println!("--- Task 2: unsafe fn + safe wrapper ---");
    let bytes = [0x41_u8, 0x42, 0x43];
    match safe_first_byte(&bytes) {
        Some(b) => println!(" first byte of {bytes:?} = 0x{b:02X} ('{}')", char::from(b)),
        None => println!(" empty slice"),
    }
    println!(" empty slice -> {:?}", safe_first_byte(&[]));
    println!();

    // TASK 3.
    println!("--- Task 3: extern \"C\" ---");
    println!(" c_saturating_inc(41) = {}", call_c_inc(41));
    println!(
        " c_saturating_inc(u32::MAX) = {} (saturates)",
        call_c_inc(u32::MAX)
    );
    println!(" libc abs(-41) via safe wrapper = {}", call_abs(-41));
    println!();

    // TASK 4.
    println!("--- Task 4: atomics instead of static mut ---");
    record_event();
    record_event();
    println!(" recorded 2 events; EVENT_COUNT = {}", event_count());
    println!(" `static mut` would be a data race here; AtomicUsize is lock-free + sound.\n");

    // TASK 5.
    println!("--- Task 5: !, newtypes, advanced traits ---");
    println!(
        " parse_port_or_fatal(\"8080\") = {}",
        parse_port_or_fatal("8080")
    );
    let distance = Metres(100.0);
    let time = Seconds(9.58);
    println!(
        " {distance} / {time:?} = {:.2} m/s",
        distance.speed_over(time)
    );
    println!(" {}\n", distance.outline_print());

    let mut legs = Legs::new(vec![1.5, 2.0, 0.5]);
    let mut total = 0.0;
    while let Some(leg) = legs.next_leg() {
        total += leg;
    }
    println!(" associated type demo: route total = {total} km");

    let sum = Metres(3.0).add_offset(Metres(4.0));
    let sum2 = Metres(3.0).add_offset(2.5_f64);
    println!(" default type param demo: {sum} and {sum2}");
    println!(" (Uncomment `fatal(\"boom\")` to see the never type `!` diverge.)");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_covers_both_halves() {
        let mut v = [1, 2, 3, 4];
        let (l, r) = my_split_at_mut(&mut v, 2);
        assert_eq!(l, &[1, 2]);
        assert_eq!(r, &[3, 4]);
        l[0] = 99;
        assert_eq!(v[0], 99);
    }

    #[test]
    fn split_at_edges() {
        let mut v = [1, 2, 3];
        let (l, r) = my_split_at_mut(&mut v, 0);
        assert!(l.is_empty());
        assert_eq!(r, &[1, 2, 3]);
        let (l, r) = my_split_at_mut(&mut v, 3);
        assert_eq!(l, &[1, 2, 3]);
        assert!(r.is_empty());
    }

    #[test]
    #[should_panic]
    fn split_out_of_bounds_panics() {
        let mut v = [1, 2];
        let _ = my_split_at_mut(&mut v, 9);
    }

    #[test]
    fn safe_first_byte_reads() {
        assert_eq!(safe_first_byte(&[10, 20]), Some(10));
        assert_eq!(safe_first_byte(&[]), None);
    }

    #[test]
    fn c_inc_saturates() {
        assert_eq!(call_c_inc(41), 42);
        assert_eq!(call_c_inc(u32::MAX), u32::MAX);
    }

    #[test]
    fn abs_wrapper_handles_signs() {
        assert_eq!(call_abs(-41), 41);
        assert_eq!(call_abs(7), 7);
        assert_eq!(call_abs(0), 0);
    }

    #[test]
    fn newtype_speed() {
        let v = Metres(100.0).speed_over(Seconds(10.0));
        assert!((v - 10.0).abs() < f64::EPSILON);
    }

    #[test]
    fn legs_iterator_sums() {
        let mut legs = Legs::new(vec![1.0, 2.0]);
        assert_eq!(legs.next_leg(), Some(1.0));
        assert_eq!(legs.next_leg(), Some(2.0));
        assert_eq!(legs.next_leg(), None);
    }

    #[test]
    fn add_offset_both_impls() {
        assert_eq!(Metres(1.0).add_offset(Metres(2.0)), Metres(3.0));
        assert_eq!(Metres(1.0).add_offset(2.0_f64), Metres(3.0));
    }

    #[test]
    fn outline_uses_display() {
        let s = Metres(5.0).outline_print();
        assert!(s.contains("5 m"));
        assert!(s.contains("***"));
    }
}
