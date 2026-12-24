// Day 24 — Macros: `macro_rules!` to Proc Macros
//
// Macros run at compile time and emit code. They are how `println!`, `vec!`,
// `assert_eq!`, `#[derive(Debug)]`, and half of the ecosystem avoid boilerplate.
//
// Three families:
//   1. Declarative (`macro_rules!`)  — pattern matching on token trees. This day.
//   2. Derive macros                 — `#[derive(Serialize)]`; separate proc-macro crate.
//   3. Attribute / function-like     — `#[tokio::main]`, `sqlx::query!`; proc-macro crate.
//
// Proc macros require a crate of type `proc-macro`, which cannot live in the same
// crate as normal code. Day 25 builds a workspace; that is where you would add one.

use std::collections::HashMap;

// ---------------------------------------------------------------------------
// 1. A variadic macro with repetition
// ---------------------------------------------------------------------------
// `$( ... ),*` means "zero or more, separated by commas". `$(,)?` allows an
// optional trailing comma, which is the convention for `vec!`-style macros.

macro_rules! sum_all {
    ($($value:expr),* $(,)?) => {
        0 $(+ $value)*
    };
}

macro_rules! max_of {
    ($first:expr $(, $rest:expr)* $(,)?) => {{
        #[allow(unused_mut)]
        let mut max = $first;
        $(if $rest > max { max = $rest; })*
        max
    }};
}

macro_rules! map {
    ($($key:expr => $value:expr),* $(,)?) => {{
        let mut map = HashMap::new();
        $(map.insert($key, $value);)*
        map
    }};
}

// ---------------------------------------------------------------------------
// 2. Macros that generate items
// ---------------------------------------------------------------------------
// `$name:ident` captures an identifier; `$ty:ty` captures a type. The expansion
// creates a struct plus one getter per field.

macro_rules! make_record {
    ($name:ident { $($field:ident : $ty:ty),* $(,)? }) => {
        #[derive(Debug, Clone, PartialEq)]
        struct $name {
            $($field: $ty),*
        }

        impl $name {
            $(
                fn $field(&self) -> &$ty {
                    &self.$field
                }
            )*
        }
    };
}

macro_rules! impl_display_newtype {
    ($ty:ty) => {
        impl std::fmt::Display for $ty {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{}", self.0)
            }
        }
    };
}

make_record!(Server {
    host: String,
    port: u16,
    secure: bool,
});

struct Port(u16);
impl_display_newtype!(Port);

// ---------------------------------------------------------------------------
// 3. Hygiene
// ---------------------------------------------------------------------------
// Identifiers created inside a macro do not leak into the caller's scope, and
// the caller's identifiers do not collide with the macro's locals.

macro_rules! scoped_answer {
    () => {{
        let answer = 42;
        answer
    }};
}

// ---------------------------------------------------------------------------
// 4. Assertion macro with a custom message
// ---------------------------------------------------------------------------

// `$low:expr..=$high:expr` is rejected by the parser: an `expr` fragment may
// only be followed by `=>`, `,` or `;`. Capture the whole range as one `expr`.

macro_rules! assert_between {
    ($value:expr, $range:expr) => {{
        let value = $value;
        let range = $range;
        assert!(
            range.contains(&value),
            "{value} is not between {} and {}",
            range.start(),
            range.end()
        );
    }};
}

// ---------------------------------------------------------------------------
// 5. Compile-time built-ins
// ---------------------------------------------------------------------------

#[cfg(debug_assertions)]
fn build_flavor() -> &'static str {
    "debug"
}

#[cfg(not(debug_assertions))]
fn build_flavor() -> &'static str {
    "release"
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Point {
    x: i32,
    y: i32,
}

// ---------------------------------------------------------------------------
// Demo
// ---------------------------------------------------------------------------

fn main() {
    println!("--- Repetition ---");
    println!("sum_all!(1, 2, 3, 4) = {}", sum_all!(1, 2, 3, 4));
    println!("max_of!(3, 9, 2, 7) = {}", max_of!(3, 9, 2, 7));
    println!("map! = {:?}", map! {"a" => 1, "b" => 2});

    let port = 8080;
    assert_between!(port, 1..=65535);
    println!("assert_between! accepted port {port}");

    println!("\n--- Item generation ---");
    let server = Server {
        host: String::from("localhost"),
        port: 8080,
        secure: true,
    };
    println!("server = {server:?}");
    println!(
        "host = {}, port = {}, secure = {}",
        server.host(),
        server.port(),
        server.secure()
    );
    println!("Port display = {}", Port(443));

    println!("\n--- Hygiene ---");
    let answer = 7;
    println!(
        "caller answer = {answer}, macro answer = {}",
        scoped_answer!()
    );

    println!("\n--- Compile-time built-ins ---");
    println!("stringify!(1 + 2) = {}", stringify!(1 + 2));
    println!("concat! = {}", concat!("day", "-", "33"));
    println!("crate = {}", env!("CARGO_PKG_NAME"));
    println!("flavor = {}", build_flavor());
    println!(
        "manifest starts with: {}",
        include_str!("../Cargo.toml").lines().next().unwrap_or("")
    );

    println!("\n--- Derives ---");
    let a = Point { x: 1, y: 2 };
    let b = a.clone();
    println!("a = {a:?}, a == b = {}", a == b);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sum_all_handles_zero_and_many() {
        assert_eq!(sum_all!(), 0);
        assert_eq!(sum_all!(1), 1);
        assert_eq!(sum_all!(1, 2, 3, 4, 5), 15);
        assert_eq!(sum_all!(1, 2, 3,), 6);
    }

    #[test]
    fn max_of_returns_largest() {
        assert_eq!(max_of!(3, 9, 2, 7), 9);
        assert_eq!(max_of!(-5), -5);
    }

    #[test]
    fn map_macro_builds_hashmap() {
        let map = map! {"one" => 1, "two" => 2};
        assert_eq!(map.len(), 2);
        assert_eq!(map.get("two"), Some(&2));
    }

    #[test]
    fn generated_record_has_getters() {
        let server = Server {
            host: String::from("example.com"),
            port: 443,
            secure: true,
        };
        assert_eq!(server.host(), "example.com");
        assert_eq!(server.port(), &443);
        assert!(server.secure());
    }

    #[test]
    fn generated_display_works() {
        assert_eq!(Port(8080).to_string(), "8080");
    }

    #[test]
    fn assert_between_accepts_boundaries() {
        assert_between!(1, 1..=3);
        assert_between!(3, 1..=3);
        assert_between!(2, 1..=3);
    }

    #[test]
    #[should_panic(expected = "0 is not between 1 and 3")]
    fn assert_between_rejects_outside() {
        assert_between!(0, 1..=3);
    }

    #[test]
    fn hygiene_keeps_caller_binding() {
        let answer = 7;
        assert_eq!(scoped_answer!(), 42);
        assert_eq!(answer, 7);
    }
}
