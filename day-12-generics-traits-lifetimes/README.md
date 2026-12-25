# Day 12 — Generics, traits, and lifetimes (Book Ch 10)

By the end, you can write one function that works for many types, describe shared behaviour with a trait, and tell the compiler how long a borrowed value must live. Time: ~80 minutes. Try-it boxes run in this page — no install needed. The last section takes the same ideas to your own computer.

## Words you'll learn

| Word | What it means | Tiny example |
| --- | --- | --- |
| generic | code that works for any type, written `<T>` | `fn f<T>(x: T)` |
| trait | a list of abilities a type promises to have | `trait Summary { fn summarize(&self) -> String; }` |
| implement | give a type the trait's abilities | `impl Summary for Tweet { ... }` |
| trait bound | a rule saying a generic must have a trait | `T: PartialOrd` |
| lifetime | a name for how long a borrow stays alive | `'a` in `fn f<'a>(x: &'a str)` |
| monomorphize | the compiler stamps out one copy per type used | generics cost nothing at runtime |

## Lesson

### 1. One function, many types

A generic function is written once with `<T>` and works for every type that fits the rules. The rule `T: PartialOrd` means T values can be compared with `<` and `>`.

```rust,playground
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut best = &list[0];
    for item in list {
        if item > best {
            best = item;
        }
    }
    best
}

fn main() {
    println!("{}", largest(&[3, 9, 4]));
    println!("{}", largest(&['a', 'z', 'm']));
}
```

**Predict:** What two values print?

**What happens:** It prints `9` then `z`. The same function body handled numbers and characters, because both can be compared.

### 2. A trait is a promise of abilities

A trait lists method signatures. Any type that implements the trait must fill in those methods. Different types can then share one behaviour.

```rust,playground
trait Summary {
    fn summarize(&self) -> String;
}

struct Tweet { username: String }

impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("@{}: read more...", self.username)
    }
}

fn main() {
    let t = Tweet { username: String::from("horse_ebooks") };
    println!("{}", t.summarize());
}
```

**Predict:** What prints?

**What happens:** It prints `@horse_ebooks: read more...`. `Tweet` promised a `summarize`, so the method exists on it.

### 3. Accept anything that has the trait

A function can accept any type that implements a trait, using `&impl Summary`. It does not care whether it receives a Tweet or a news article.

```rust,playground
trait Summary {
    fn summarize(&self) -> String;
}

struct Tweet { username: String }

impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("@{}", self.username)
    }
}

fn notify(item: &impl Summary) {
    println!("Breaking! {}", item.summarize());
}

fn main() {
    notify(&Tweet { username: String::from("rustlang") });
}
```

**Predict:** What prints?

**What happens:** It prints `Breaking! @rustlang`. `notify` works for every type that implements `Summary`, not just `Tweet`.

### 4. Lifetimes name how long borrows live

When a function returns a borrow, the compiler wants to know how long that borrow lasts. A lifetime name like `'a` ties the output borrow to the input borrows.

```rust,playground
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

fn main() {
    let s1 = String::from("long string");
    let result = longest(s1.as_str(), "xyz");
    println!("longest = {result}");
}
```

**Predict:** Which string wins?

**What happens:** It prints `longest = long string`. The returned borrow is guaranteed valid as long as both inputs are.

## Your turn

1. Make the `Point` struct generic over one type `T` and print both coordinates.

```rust,playground
struct Point<T> {
    x: T,
    y: T,
}

fn main() {
    let p = Point { x: 1, y: 2 };
    println!("({}, {})", p.x, p.y);
}
```

**Check:** After your fix, the output is exactly `(1, 2)`.

2. Implement `Summary` for a second type and call `notify` on it.

```rust,playground
trait Summary {
    fn summarize(&self) -> String;
}

struct Article { title: String }

impl Summary for Article {
    fn summarize(&self) -> String {
        // TODO: return the article's title
        String::new()
    }
}

fn notify(item: &impl Summary) {
    println!("Breaking! {}", item.summarize());
}

fn main() {
    notify(&Article { title: String::from("Rust lands edition 2024") });
}
```

**Check:** After your fix, the output is exactly `Breaking! Rust lands edition 2024`.

## Take it to your machine

The boxes above ran in your browser. On your machine, the same generic, trait, and lifetime code runs in `src/main.rs`.

```sh
cargo run --manifest-path day-12-generics-traits-lifetimes/Cargo.toml
cargo test --manifest-path day-12-generics-traits-lifetimes/Cargo.toml
cargo fmt --check --manifest-path day-12-generics-traits-lifetimes/Cargo.toml
cargo clippy --all-targets --manifest-path day-12-generics-traits-lifetimes/Cargo.toml -- -D warnings
```

Now do these steps in `src/main.rs`:

1. `largest`: add a test for an empty list returning `None` instead of `unwrap`-panicking. Done when `cargo test` passes.
2. Traits: give `NewsArticle` its own `Summary` impl and call `notify` on both types. Done when both summaries print.
3. Trait bounds: rewrite `notify` as `fn notify<T: Summary>(item: &T)` and confirm the demo still prints. Done when `cargo clippy` is green.
4. Lifetimes: change `longest` so it takes three strings and returns the longest. Done when the lifetime tests pass.

## Recap

- Now you can write a generic function that works for many comparable types.
- Now you can define a trait and implement it for your own types.
- Now you can accept "any type with this trait" using `&impl Trait`.
- Now you can name borrows with lifetimes so the compiler knows how long they last.

## Definition of Done

- [ ] Every Try-it box runs; the last one shows a compile error, as expected
- [ ] Both Your turn exercises print their Check outputs
- [ ] `cargo run --manifest-path day-12-generics-traits-lifetimes/Cargo.toml` prints the full demo
- [ ] `cargo fmt --check`, `cargo clippy`, and `cargo test` are green for this day
- [ ] Day 12 quiz in `quizzes.md` answered
- [ ] Day 12 checked off in your progress tracker

## Resources

- Book Ch 10 (Generic Types, Traits, and Lifetimes): <https://doc.rust-lang.org/book/ch10-00-generics.html> — Read this section; the lesson follows the same order.
- Explanations and examples are written for this course and follow *The Rust Programming Language* (Steve Klabnik & Carol Nichols), freely available under CC BY-SA 4.0 — see the link above.
- Book Ch 10.2 (Traits: Defining Shared Behavior): <https://doc.rust-lang.org/book/ch10-02-traits.html>

## Stretch (optional)

- Add a default method body to `Summary` and let one impl use it unchanged.
- Write a `Pair<T>` with a `max()` method that only exists when `T: PartialOrd`.
