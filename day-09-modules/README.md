# Day 09 — Modules and organization (Book Ch 7)

By the end, you can group code into modules with `mod`, expose only what should be public with `pub`, and bring names into scope with `use`. Time: ~70 minutes. Try-it boxes run in this page — no install needed. The last section takes the same ideas to your own computer.

## Words you'll learn

| Word | What it means | Tiny example |
| --- | --- | --- |
| module | a named group of code inside a file | `mod garden { ... }` |
| pub | marks an item visible outside its module | `pub fn serve_order()` |
| private | visible only inside its module (the default) | `amount` |
| crate | the whole compiled program or library | `crate::garden` |
| path | the route to an item | `crate::garden::Vegetable` |
| use | brings a path into scope for short names | `use crate::garden::Vegetable;` |

## Lesson

### 1. Group code in a module with `mod`

A module is a named group of items. Here `garden` holds a struct. Items inside are private by default.

```rust,playground
mod garden {
    pub struct Vegetable {
        pub name: String,
        amount: u32, // private: only garden can see it
    }

    impl Vegetable {
        pub fn new(name: &str, amount: u32) -> Vegetable {
            Vegetable { name: name.to_string(), amount }
        }
    }
}

fn main() {
    let mut veg = garden::Vegetable::new("tomato", 5);
    veg.name = String::from("potato");
    println!("veg = {}", veg.name);
}
```

**Predict:** Can `main` change `name`?

**What happens:** It prints `veg = potato`. `name` is `pub`, so outside code may read and write it; `amount` stays private.

### 2. Reach nested items with paths

Modules can nest. Write the full route: `crate` means "the top of this program".

```rust,playground
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {
            println!("added to waitlist");
        }
    }
}

fn main() {
    crate::front_of_house::hosting::add_to_waitlist();
}
```

**Predict:** What prints?

**What happens:** It prints `added to waitlist`. The path walked `crate` → `front_of_house` → `hosting` → the function.

### 3. Shorten long paths with `use`

Writing a long path everywhere is tiring. `use` brings the item into scope once so you can use the short name.

```rust,playground
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {
            println!("added to waitlist");
        }
    }
}

use front_of_house::hosting;

fn main() {
    hosting::add_to_waitlist();
}
```

**Predict:** Does the call still work?

**What happens:** It prints `added to waitlist`. After `use front_of_house::hosting;`, `hosting` alone names the module.

### 4. Privacy defaults to hidden

Try to read a private field from outside its module: the compiler refuses. This code reads `amount`, which is not `pub`.

```rust,playground,compile_fail
mod garden {
    pub struct Vegetable {
        pub name: String,
        amount: u32,
    }
    pub fn sprout() -> Vegetable {
        Vegetable { name: String::from("fern"), amount: 1 }
    }
}

fn main() {
    let v = garden::sprout();
    println!("{}", v.amount);
}
```

**Predict:** Will this compile?

**What happens:** No output — the compiler stops with error E0603: field `amount` is private. Make it `pub` (or add a public getter) to fix it.

## Your turn

1. Add a `pub fn harvest()` to the `garden` module that prints `"harvested"`, and call it from `main` with the full path.

```rust,playground
mod garden {
    pub struct Vegetable {
        pub name: String,
    }
    // TODO: add pub fn harvest() that prints "harvested"
}

fn main() {
    let v = garden::Vegetable { name: String::from("pea") };
    println!("{}", v.name);
    // TODO: call garden::harvest();
}
```

**Check:** After your fix, the output is exactly:
```
pea
harvested
```

2. Bring `Vegetable` into scope with `use`, so `main` can write `Vegetable { ... }` without the `garden::` prefix.

```rust,playground
mod garden {
    pub struct Vegetable {
        pub name: String,
    }
}

fn main() {
    // TODO: add `use garden::Vegetable;` above main, then use the short name
    let v = garden::Vegetable { name: String::from("bean") };
    println!("{}", v.name);
}
```

**Check:** After your fix, the output is exactly `bean`.

## Take it to your machine

The boxes above used inline `mod` blocks so they fit in one page. On your machine, the same modules live in separate files — `mod warehouse;` loads `src/warehouse.rs`.

```sh
cargo run --manifest-path day-09-modules/Cargo.toml
cargo test --manifest-path day-09-modules/Cargo.toml
cargo fmt --check --manifest-path day-09-modules/Cargo.toml
cargo clippy --all-targets --manifest-path day-09-modules/Cargo.toml -- -D warnings
```

Now do these steps in `src/main.rs` (with `src/front_of_house.rs` and `src/warehouse.rs`):

1. Read the file-based modules: `mod front_of_house;` and `mod warehouse;` load real files. Done when you can say which items are pub and which are private.
2. Paths: switch one `use` from absolute (`crate::warehouse::...`) to relative (`use warehouse::...`). Done when the demo output is unchanged.
3. `use ... as`: keep the alias `use warehouse::inventory as inv;` and use `inv::Package` in `main`. Done when the manifest prints with `{:06}` tracking numbers.
4. Garden module: add a second public method and one more private field to `Vegetable`. Done when `cargo test` still passes and the private field is invisible to `main`.

## Recap

- Now you can group related code with `mod` and open it up with `pub`.
- Now you can reach items through paths like `crate::garden::Vegetable`.
- Now you can shorten paths with `use`.
- Now you know items are private by default and the compiler enforces it.

## Definition of Done

- [ ] Every Try-it box runs; the compile-fail box shows E0603 as expected
- [ ] Both Your turn exercises print their Check outputs
- [ ] `cargo run --manifest-path day-09-modules/Cargo.toml` prints the full demo
- [ ] `cargo fmt --check`, `cargo clippy`, and `cargo test` are green for this day
- [ ] Day 09 quiz in `quizzes.md` answered
- [ ] Day 09 checked off in your progress tracker

## Resources

- Book Ch 7 (Managing Growing Projects with Packages, Crates, and Modules): <https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html> — Read this section; the lesson follows the same order.
- Explanations and examples are written for this course and follow *The Rust Programming Language* (Steve Klabnik & Carol Nichols), freely available under CC BY-SA 4.0 — see the link above.
- Book Ch 7.2 (Defining Modules to Control Scope and Privacy): <https://doc.rust-lang.org/book/ch07-02-defining-modules-to-control-scope-and-privacy.html>

## Stretch (optional)

- Move the `garden` module into its own file and load it with `mod garden;`.
- Add a nested module inside `warehouse` and reach it with a two-step path.
