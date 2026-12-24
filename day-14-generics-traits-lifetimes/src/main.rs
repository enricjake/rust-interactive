// Day 14 — Generics, Traits, and Lifetimes
//
// The Book Ch. 10. Three ways to reduce duplication while keeping static safety:
// - Generics: abstract over types (`fn foo<T>(x: T)`)
// - Traits: abstract over behavior (`trait Summary { fn summarize(&self) }`)
// - Lifetimes: ensure references are valid (`fn longest<'a>(x: &'a str, y: &'a str) -> &'a str`)

use std::fmt::Display;

// ---------------------------------------------------------------------------
// 1. Generic functions and structs
// ---------------------------------------------------------------------------

// Generic over any type that can be ordered and copied — bound will be added later.
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

// Generic struct — each field can be a different generic type.
#[derive(Debug)]
struct Point<T, U> {
    x: T,
    y: U,
}

impl<T, U> Point<T, U> {
    fn new(x: T, y: U) -> Self {
        Self { x, y }
    }
    // Methods can have their own generics independent of the struct's generics
    fn mixup<V, W>(self, other: Point<V, W>) -> Point<T, W> {
        Point {
            x: self.x,
            y: other.y,
        }
    }
}

// Generic enum (like `Option<T>` and `Result<T, E>` in std)
#[derive(Debug)]
enum Shipment<T> {
    Pending(T),
    Delivered,
}

// ---------------------------------------------------------------------------
// 2. Traits — define shared behavior, implement for types, bound generics
// ---------------------------------------------------------------------------

// Define a trait (like an interface). Types that impl it must provide `summarize`.
trait Summary {
    fn summarize(&self) -> String;

    // Default implementation — implementors can override
    fn preview(&self) -> String {
        format!("(preview) {}", self.summarize())
    }
}

struct NewsArticle {
    headline: String,
    location: String,
}

struct Tweet {
    username: String,
    content: String,
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}, by {} ({})", self.headline, "Staff", self.location)
    }
}

impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("{}: {}", self.username, self.content)
    }
    // Override default
    fn preview(&self) -> String {
        format!(
            "Tweet preview → {}",
            self.content.chars().take(20).collect::<String>()
        )
    }
}

// Trait bounds — function only accepts types that implement Summary
fn notify(item: &impl Summary) {
    println!(" 🔔 Breaking news! {}", item.summarize());
}

// Longer form: generic + `where` clause (identical to `impl Summary` above, more flexible)
fn notify_verbose<T>(item: &T)
where
    T: Summary + Display, // multiple bounds: must impl both
{
    println!(" 🔔 {} — {}", item, item.summarize());
}

// Blanket-adjacent: Display is needed for the verbose version, so impl it for NewsArticle
impl Display for NewsArticle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[Article: {}]", self.headline)
    }
}

// Trait bound to conditionally implement methods
struct Pair<T> {
    x: T,
    y: T,
}

impl<T> Pair<T> {
    fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

// Only available when T is Display + PartialOrd
impl<T: Display + PartialOrd> Pair<T> {
    fn cmp_display(&self) {
        if self.x >= self.y {
            println!(" largest member is x = {}", self.x);
        } else {
            println!(" largest member is y = {}", self.y);
        }
    }
}

// ---------------------------------------------------------------------------
// 3. Lifetimes — ensuring references live long enough (no dangling)
// ---------------------------------------------------------------------------

// `'a` says: returned reference lives as long as the shorter of x and y.
// Without `'a`, the compiler can't know if the return borrows x or y.
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

// Struct that holds a reference — must annotate that the reference cannot outlive the struct.
#[derive(Debug)]
struct Excerpt<'a> {
    part: &'a str,
}

impl<'a> Excerpt<'a> {
    fn level(&self) -> i32 {
        3
    }
    fn announce_and_return_part(&self, announcement: &str) -> &str {
        println!(" Attention please: {}", announcement);
        self.part
    }
}

// The `'static` lifetime — lives for the entire program (e.g., string literals)
fn static_demo() -> &'static str {
    "I am a &'static str — baked into the binary"
}

// Lifetime elision: these three rules let us omit `'a` in simple cases:
// 1. Each input reference gets its own lifetime.
// 2. If one input, its lifetime is assigned to output.
// 3. If &self/&mut self is an input, its lifetime is assigned to output.
// So `fn first_word(s: &str) -> &str` actually means `fn first_word<'a>(s: &'a str) -> &'a str`
fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or(s)
}

fn main() {
    println!("=== Day 14: Generics, Traits, and Lifetimes ===\n");

    // --- Generics ---
    println!("--- Generics ---");
    let numbers = vec![34, 50, 25, 100, 65];
    println!(" largest in {:?} is {}", numbers, largest(&numbers));
    let chars = vec!['y', 'm', 'a', 'q'];
    println!(" largest in {:?} is '{}'", chars, largest(&chars));

    let p1 = Point::new(5, 4.0);
    let p2 = Point::new("hello", 'c');
    println!(" points: {:?}, {:?}", p1, p2);
    let p3 = p1.mixup(p2);
    println!(" mixup → {:?} (x from p1, y from p2)", p3);

    let pending: Shipment<String> = Shipment::Pending("keyboard".to_string());
    let done: Shipment<String> = Shipment::Delivered;
    println!(" shipments: {:?}, {:?}", pending, done);
    println!();

    // --- Traits ---
    println!("--- Traits ---");
    let article = NewsArticle {
        headline: "Rust 2024 Edition Released".to_string(),
        location: "Worldwide".to_string(),
    };
    let tweet = Tweet {
        username: "@rustacean".to_string(),
        content: "Learning generics, traits, and lifetimes today! 🦀".to_string(),
    };
    println!(" article summary: {}", article.summarize());
    println!(" article preview (default): {}", article.preview());
    println!(" tweet summary: {}", tweet.summarize());
    println!(" tweet preview (overridden): {}", tweet.preview());

    notify(&article);
    notify(&tweet);
    notify_verbose(&article); // needs Display, which NewsArticle has

    let pair = Pair::new(10, 20);
    pair.cmp_display();
    // let pair2 = Pair::new(String::from("a"), String::from("b"));
    // pair2.cmp_display(); // works: String is Display + PartialOrd
    println!();

    // --- Lifetimes ---
    println!("--- Lifetimes ---");
    let s1 = String::from("long string is long");
    let s2 = String::from("xyz");
    let result = longest(&s1, &s2);
    println!(" longest(\"{s1}\", \"{s2}\") = \"{result}\"");

    // `'a` is the lifetime of the *shorter* borrow — this block shows why scopes matter
    let s3 = String::from("abcd");
    {
        let s4 = String::from("xyz");
        let r = longest(&s3, &s4);
        println!(" longest inside inner scope: \"{r}\"");
        // `r` cannot outlive `s4` — compiler would reject using `r` after this block
    }

    let novel = String::from("Call me Ishmael. Some years ago...");
    let first = novel.split('.').next().expect("no '.' ");
    let excerpt = Excerpt { part: first };
    println!(" excerpt: {:?}, level {}", excerpt.part, excerpt.level());
    println!(
        " announce returns: \"{}\"",
        excerpt.announce_and_return_part("Reading excerpt")
    );

    println!(" static str: \"{}\"", static_demo());
    println!(
        " first_word(\"hello world\") = \"{}\"",
        first_word("hello world")
    );
    println!(" first_word elision works because of lifetime elision rules");

    println!();

    // --- Monomorphization note ---
    println!("--- Monomorphization ---");
    // At compile time, Rust generates a concrete copy of each generic for the types used:
    // `largest::<i32>` and `largest::<char>` become two separate functions in the binary.
    // Zero runtime cost — unlike virtual dispatch, but larger binary.
    println!(" Generics are zero-cost: compiler monomorphizes each instantiation.");
    println!(
        " Traits give you two choices: static dispatch (generics, fast) vs dynamic (dyn Trait, flexible)."
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn largest_finds_max_int() {
        assert_eq!(*largest(&[34, 50, 25, 100, 65]), 100);
        assert_eq!(*largest(&[1]), 1);
    }

    #[test]
    fn largest_works_for_chars() {
        assert_eq!(*largest(&['y', 'm', 'a', 'q']), 'y');
    }

    #[test]
    fn longest_picks_longer_slice() {
        assert_eq!(longest("long string is long", "xyz"), "long string is long");
        assert_eq!(longest("a", "abcd"), "abcd");
    }

    #[test]
    fn longest_tie_returns_second() {
        // `longest` uses `>` so equal lengths fall through to `y`.
        assert_eq!(longest("abc", "xyz"), "xyz");
    }

    #[test]
    fn first_word_cases() {
        assert_eq!(first_word("hello world"), "hello");
        assert_eq!(first_word("single"), "single");
        assert_eq!(first_word(""), "");
    }

    #[test]
    fn point_mixup_takes_x_and_y() {
        let p1 = Point::new(5, 4.0);
        let p2 = Point::new("hello", 'c');
        let p3 = p1.mixup(p2);
        assert_eq!(p3.x, 5);
        assert_eq!(p3.y, 'c');
    }

    #[test]
    fn summaries_and_previews() {
        let article = NewsArticle {
            headline: String::from("Rust 2024 Edition Released"),
            location: String::from("Worldwide"),
        };
        assert!(article.summarize().contains("Rust 2024 Edition Released"));
        assert!(article.preview().contains("Rust 2024 Edition Released"));

        let tweet = Tweet {
            username: String::from("@rustacean"),
            content: String::from("Learning generics!"),
        };
        assert_eq!(tweet.summarize(), "@rustacean: Learning generics!");
        assert!(tweet.preview().contains("Learning generics!"));
    }

    #[test]
    fn excerpt_level_and_announce() {
        let novel = String::from("Call me Ishmael. Some years ago...");
        let first = novel.split('.').next().unwrap_or(&novel);
        let excerpt = Excerpt { part: first };
        assert_eq!(excerpt.level(), 3);
        assert_eq!(
            excerpt.announce_and_return_part("Reading excerpt"),
            "Call me Ishmael"
        );
    }

    #[test]
    fn static_demo_returns_static_str() {
        assert_eq!(static_demo(), "I am a &'static str — baked into the binary");
    }
}
