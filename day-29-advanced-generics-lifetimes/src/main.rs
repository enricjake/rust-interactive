// Day 29 — Advanced Generics, Lifetimes & Type-Level Rust
//
// Day 12 introduced the syntax. This day covers the parts you need to *read*
// modern crate signatures: const generics, GATs, higher-ranked trait bounds,
// variance, `impl Trait` in both positions, object safety, and `PhantomData`.

use std::fmt::Display;
use std::marker::PhantomData;

// ---------------------------------------------------------------------------
// 1. Const generics: the length lives in the type, not in a runtime field
// ---------------------------------------------------------------------------
// `FixedBuffer<u8, 4>` and `FixedBuffer<u8, 8>` are different types. The array
// is inline, so there is no heap allocation and no length check at runtime.

#[derive(Debug, Clone, PartialEq, Eq)]
struct FixedBuffer<T, const N: usize> {
    items: [Option<T>; N],
    len: usize,
}

impl<T, const N: usize> FixedBuffer<T, N> {
    fn new() -> Self {
        Self {
            // `[None; N]` would require `T: Copy`; `from_fn` works for any T.
            items: std::array::from_fn(|_| None),
            len: 0,
        }
    }

    /// Returns the rejected item when the buffer is full.
    fn push(&mut self, item: T) -> Result<(), T> {
        if self.len == N {
            return Err(item);
        }
        self.items[self.len] = Some(item);
        self.len += 1;
        Ok(())
    }

    fn get(&self, index: usize) -> Option<&T> {
        self.items.get(index)?.as_ref()
    }

    fn len(&self) -> usize {
        self.len
    }

    fn is_empty(&self) -> bool {
        self.len == 0
    }

    fn iter(&self) -> impl Iterator<Item = &T> {
        self.items[..self.len].iter().filter_map(Option::as_ref)
    }
}

impl<T, const N: usize> Default for FixedBuffer<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// 2. GATs: an associated type that borrows from `self`
// ---------------------------------------------------------------------------
// Before GATs (generic associated types) you could not write "the view has the
// same lifetime as &self". This is how `serde`/`sqlx` express borrowed rows.

trait Snapshot {
    type View<'a>
    where
        Self: 'a;

    fn snapshot(&self) -> Self::View<'_>;
}

impl<T, const N: usize> Snapshot for FixedBuffer<T, N> {
    type View<'a>
        = &'a [Option<T>]
    where
        Self: 'a;

    fn snapshot(&self) -> Self::View<'_> {
        &self.items
    }
}

// ---------------------------------------------------------------------------
// 3. Higher-ranked trait bounds (HRTB): `for<'a>`
// ---------------------------------------------------------------------------
// `F: for<'a> Fn(&'a str, &'a str) -> &'a str` means "for *every* lifetime".
// The returned reference must come from one of the inputs, so the closure
// cannot return a reference to a local.

fn pick_longer<'a, F>(a: &'a str, b: &'a str, choose: F) -> &'a str
where
    F: for<'x> Fn(&'x str, &'x str) -> &'x str,
{
    choose(a, b)
}

fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

// ---------------------------------------------------------------------------
// 4. Variance: `&'static str` is usable where `&'a str` is expected
// ---------------------------------------------------------------------------
// References are covariant in their lifetime: a longer-lived borrow can always
// stand in for a shorter one. The reverse would be unsound.

fn shorten_static(value: &'static str) -> &'static str {
    value
}

fn coerce_to_short<'a>(value: &'static str) -> &'a str {
    value
}

// ---------------------------------------------------------------------------
// 5. `impl Trait`: argument position vs return position
// ---------------------------------------------------------------------------
// Argument position is sugar for a generic parameter (static dispatch).
// Return position hides the concrete type but keeps it static.

fn evens(limit: u32) -> impl Iterator<Item = u32> {
    (0..limit).filter(|n| n % 2 == 0)
}

fn describe_all(items: impl IntoIterator<Item = impl Display>) -> String {
    items
        .into_iter()
        .map(|item| item.to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

// ---------------------------------------------------------------------------
// 6. Trait objects and object safety
// ---------------------------------------------------------------------------
// `dyn Shape` erases the concrete type. A trait is object-safe when it has no
// generic methods, no `Self`-returning methods, and no associated constants.

trait Shape {
    fn name(&self) -> &'static str;
    fn area(&self) -> f64;
}

struct Circle {
    radius: f64,
}

struct Rect {
    width: f64,
    height: f64,
}

impl Shape for Circle {
    fn name(&self) -> &'static str {
        "circle"
    }

    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
}

impl Shape for Rect {
    fn name(&self) -> &'static str {
        "rectangle"
    }

    fn area(&self) -> f64 {
        self.width * self.height
    }
}

fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    shapes.iter().map(|shape| shape.area()).sum()
}

// ---------------------------------------------------------------------------
// 7. PhantomData: a type parameter that is not stored
// ---------------------------------------------------------------------------
// `Length<Meters>` and `Length<Feet>` are different types, so you cannot add
// them by accident. `PhantomData` tells the compiler the unit is "used" while
// costing zero bytes.

#[derive(Debug, Clone, Copy)]
struct Meters;
#[derive(Debug, Clone, Copy)]
struct Feet;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Length<Unit> {
    value: f64,
    _unit: PhantomData<Unit>,
}

impl<Unit> Length<Unit> {
    fn new(value: f64) -> Self {
        Self {
            value,
            _unit: PhantomData,
        }
    }
}

impl Length<Meters> {
    fn to_feet(self) -> Length<Feet> {
        Length::new(self.value * 3.280_84)
    }
}

// ---------------------------------------------------------------------------
// Demo
// ---------------------------------------------------------------------------

fn main() {
    println!("--- Const generics ---");
    let mut buffer: FixedBuffer<&str, 3> = FixedBuffer::new();
    buffer.push("alpha").expect("room for alpha");
    buffer.push("beta").expect("room for beta");
    buffer.push("gamma").expect("room for gamma");
    println!("full buffer rejects a fourth: {:?}", buffer.push("delta"));
    println!("buffer = {:?}", buffer.iter().collect::<Vec<_>>());
    println!("buffer.get(1) = {:?}", buffer.get(1));
    println!("len = {}, is_empty = {}", buffer.len(), buffer.is_empty());

    println!("\n--- GATs ---");
    let view = buffer.snapshot();
    println!("snapshot length = {} slots", view.len());

    println!("\n--- HRTB ---");
    println!(
        "pick_longer(alpha, beta) = {}",
        pick_longer("alpha", "beta", longer)
    );

    println!("\n--- Variance ---");
    let static_str = shorten_static("lives forever");
    {
        let short = coerce_to_short(static_str);
        println!("short-lived view = {short}");
    }

    println!("\n--- impl Trait ---");
    println!("evens(10) = {:?}", evens(10).collect::<Vec<_>>());
    println!(
        "describe_all = {}",
        describe_all([1, 2, 3].iter().map(|n| n * 10))
    );

    println!("\n--- Trait objects ---");
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle { radius: 2.0 }),
        Box::new(Rect {
            width: 3.0,
            height: 4.0,
        }),
    ];
    for shape in &shapes {
        println!("{} area = {:.2}", shape.name(), shape.area());
    }
    println!("total area = {:.2}", total_area(&shapes));

    println!("\n--- PhantomData ---");
    let distance = Length::<Meters>::new(100.0);
    let in_feet = distance.to_feet();
    println!("{:.1} m = {:.1} ft", distance.value, in_feet.value);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buffer_pushes_and_reads() {
        let mut buffer: FixedBuffer<i32, 4> = FixedBuffer::new();
        assert!(buffer.is_empty());
        buffer.push(10).expect("room");
        buffer.push(20).expect("room");
        assert_eq!(buffer.len(), 2);
        assert_eq!(buffer.get(0), Some(&10));
        assert_eq!(buffer.get(2), None);
    }

    #[test]
    fn buffer_rejects_overflow_without_losing_item() {
        let mut buffer: FixedBuffer<&str, 1> = FixedBuffer::new();
        buffer.push("first").expect("room");
        assert_eq!(buffer.push("second"), Err("second"));
        assert_eq!(buffer.len(), 1);
    }

    #[test]
    fn snapshot_exposes_all_slots() {
        let mut buffer: FixedBuffer<u8, 3> = FixedBuffer::new();
        buffer.push(1).expect("room");
        assert_eq!(buffer.snapshot().len(), 3);
        assert_eq!(buffer.snapshot()[0], Some(1));
    }

    #[test]
    fn hrtb_picks_the_longer_input() {
        assert_eq!(pick_longer("alpha", "beta", longer), "alpha");
        assert_eq!(pick_longer("a", "bb", longer), "bb");
    }

    #[test]
    fn impl_trait_iterator_is_lazy_and_correct() {
        assert_eq!(evens(10).collect::<Vec<_>>(), vec![0, 2, 4, 6, 8]);
    }

    #[test]
    fn impl_trait_argument_accepts_many_iterables() {
        assert_eq!(describe_all([1, 2, 3]), "1, 2, 3");
        assert_eq!(describe_all(vec!["a", "b"]), "a, b");
    }

    #[test]
    fn trait_objects_sum_areas() {
        let shapes: Vec<Box<dyn Shape>> = vec![
            Box::new(Rect {
                width: 2.0,
                height: 3.0,
            }),
            Box::new(Rect {
                width: 1.0,
                height: 1.0,
            }),
        ];
        assert!((total_area(&shapes) - 7.0).abs() < f64::EPSILON);
    }

    #[test]
    fn phantom_data_separates_units() {
        let meters = Length::<Meters>::new(1.0);
        let feet = meters.to_feet();
        assert!((feet.value - 3.280_84).abs() < 1e-9);
    }
}
