# Day 07 — Structs and methods (Book Ch 5)

By the end, you can group related data into a struct and attach methods to it so the data and its behavior travel together. Time: ~70 minutes. Try-it boxes run in this page — no install needed. The last section takes the same ideas to your own computer.

## Words you'll learn

| Word | What it means | Tiny example |
| --- | --- | --- |
| struct | a custom type grouping several fields | `struct Point { x: i32 }` |
| field | one piece of data inside a struct | `x`, `weight`, `name` |
| method | a function that works on a struct instance | `fn area(&self)` |
| associated function | a function on the type itself, called with `::` | `Point::new(1, 2)` |
| instance | one actual value of a struct type | `let p = Point { x: 1 };` |
| dot notation | access fields or methods with `.` | `p.x`, `p.area()` |

## Lesson

### 1. Define a struct with fields

A struct groups several related values under one name. Each named value inside is a field.

```rust,playground
struct Package {
    name: String,
    weight_kg: f64,
    expedited: bool,
}

fn main() {
    let pkg = Package {
        name: String::from("Keyboard"),
        weight_kg: 0.9,
        expedited: true,
    };
    println!("{} weighs {} kg", pkg.name, pkg.weight_kg);
}
```

**Predict:** What prints?

**What happens:** It prints `Keyboard weighs 0.9 kg`. Each field holds one piece of data about the package.

### 2. A method reads data with `&self`

A method is a function defined inside `impl` that takes `&self`, meaning it can read the struct's fields without taking ownership.

```rust,playground
struct Package {
    name: String,
    weight_kg: f64,
    expedited: bool,
}

impl Package {
    fn shipping_cost(&self) -> f64 {
        let mut cost = self.weight_kg * 2.5;
        if self.expedited {
            cost += 15.0;
        }
        cost
    }
}

fn main() {
    let pkg = Package {
        name: String::from("Keyboard"),
        weight_kg: 0.9,
        expedited: true,
    };
    println!("cost: ${}", pkg.shipping_cost());
}
```

**Predict:** What cost prints?

**What happens:** It prints `cost: $17.25`. `0.9 * 2.5 = 2.25`, plus `15` for expedited shipping.

### 3. Associated functions with `::`

Some functions belong to the type itself rather than an instance. Call them with `Type::name(...)`. They often construct new instances.

```rust,playground
struct Point {
    x: i32,
    y: i32,
}

impl Point {
    fn origin() -> Point {
        Point { x: 0, y: 0 }
    }
}

fn main() {
    let p = Point::origin();
    println!("({}, {})", p.x, p.y);
}
```

**Predict:** What prints?

**What happens:** It prints `(0, 0)`. `Point::origin()` is an associated function that builds a new point at the origin.

### 4. Tuple structs

A tuple struct is like a tuple with a name: unnamed fields in order.

```rust,playground
struct Color(i32, i32, i32);

fn main() {
    let red = Color(255, 0, 0);
    println!("red = {}", red.0);
}
```

**Predict:** What number prints?

**What happens:** It prints `255`. Tuple struct fields are accessed with `.0`, `.1`, `.2`.

## Your turn

1. Add a `Volume` struct with fields `length`, `width`, `height` (all `f64`) and a `volume()` method that returns their product. Done when `volume()` returns `24.0` for `2.0 * 3.0 * 4.0`.

```rust,playground
struct Volume {
    length: f64,
    width: f64,
    height: f64,
}

impl Volume {
    fn volume(&self) -> f64 {
        self.length * self.width * self.height
    }
}

fn main() {
    let boxed = Volume { length: 2.0, width: 3.0, height: 4.0 };
    println!("{}", boxed.volume());
}
```

**Check:** After your fix, the output is exactly:
```
24
```

2. Write a `distance()` associated function that takes two points and returns the sum of their coordinates.

```rust,playground
struct Point { x: i32, y: i32 }

impl Point {
    fn distance(p1: Point, p2: Point) -> i32 {
        p1.x + p1.y + p2.x + p2.y
    }
}

fn main() {
    let a = Point { x: 1, y: 2 };
    let b = Point { x: 3, y: 4 };
    println!("{}", Point::distance(a, b));
}
```

**Check:** After your fix, the output is exactly:
```
10
```

## Take it to your machine

The boxes above ran in your browser with text typed in code. On your machine, the same structs and methods run in `src/main.rs`.

```sh
cargo run --manifest-path day-07-structs-methods/Cargo.toml
cargo test --manifest-path day-07-structs-methods/Cargo.toml
cargo fmt --check --manifest-path day-07-structs-methods/Cargo.toml
cargo clippy --all-targets --manifest-path day-07-structs-methods/Cargo.toml -- -D warnings
```

Now do these steps in `src/main.rs`:

1. Add a `Volume` struct with `length`, `width`, `height` fields and a `volume()` method. Done when the shipping cost test still passes.
2. Add a `distance()` associated function to `Point`. Done when `cargo test` shows the distance tests green.
3. Add one test checking `Volume` volume for a box of size 1x2x3. Done when `cargo test` passes.

## Recap

- Now you can define a struct with named fields.
- Now you can write methods with `&self` that read fields.
- Now you can write associated functions called with `Type::name()`.
- Now you can access tuple-struct fields with `.0`, `.1`, `.2`.

## Definition of Done

- [ ] Every Try-it box runs; the last one shows a compile error, as expected
- [ ] Both Your turn exercises print their Check outputs
- [ ] `cargo run --manifest-path day-07-structs-methods/Cargo.toml` prints the full demo
- [ ] `cargo fmt --check`, `cargo clippy`, and `cargo test` are green for this day
- [ ] Day 07 quiz in `quizzes.md` answered
- [ ] Day 07 checked off in your progress tracker

## Resources

- Book Ch 5 (Structs): <https://doc.rust-lang.org/book/ch05-01-defining-structs.html> — Read this section; the lesson follows the same order.
- Explanations and examples are written for this course and follow *The Rust Programming Language* (Steve Klabnik & Carol Nichols), freely available under CC BY-SA 4.0 — see the link above.
- Book Ch 5.3 (Method Syntax): <https://doc.rust-lang.org/book/ch05-03-method-syntax.html>

## Stretch (optional)

- Add a `new` associated function to `Package` that takes name, weight, and expedited.
- Build a `Rectangle` struct and add an `area()` method.
