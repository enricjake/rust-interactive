# Day 18 — Smart Pointers (Book Ch 15)
You will learn three special pointer types. Each one follows a pointer to a value, and each adds one extra job. Time: about 90 minutes. Try-it boxes run in this page — no install needed. The last section takes the same ideas to your own computer.

## Words you'll learn
| Word | What it means | Tiny example |
|---|---|---|
| pointer | A value that holds the location of another value. You "follow" it to reach the real value | `*boxed` follows a `Box` |
| heap | The part of memory where a program asks for space while it runs, and hands it back later | where `Box` puts its value |
| `Box<T>` | A smart pointer that owns one value stored on the heap. `<T>` means "of type T" | `Box::new(5)` |
| deref (`*x`) | Follows a pointer to the value inside it | `*boxed` is `5` |
| Deref / deref coercion | Deref is a promise that a type can be treated like the value inside it. Coercion means Rust quietly converts `&MyBox<String>` to `&str` when a function asks for `&str` | `greet(&my_box)` |
| Drop | Cleanup code that runs automatically when a value goes out of scope and is thrown away | a printed "dropping" line |
| `Rc<T>` | A smart pointer that lets several owners share one value (single thread only). The count of owners is the strong count | `Rc::clone(&a)` |
| strong count | How many `Rc` owners currently point at the value. At zero, the value is cleaned up | `Rc::strong_count(&a)` |
| `Weak<T>` | A pointer that does not own. It does not raise the strong count, and it can be upgraded only while the owner lives | `Rc::downgrade(&a)` |
| `RefCell<T>` | A box that checks borrowing rules at runtime (while the program runs) instead of at compile time. A **guard** is the temporary permission slip you get from `borrow()` or `borrow_mut()` | `cell.borrow()` |
| interior mutability | Changing a value through a shared reference, using `RefCell`. Safe only if the runtime checks never overlap | `*cell.borrow_mut() += 10` |
| cycle | Two values that own each other in a ring. The counts never reach zero, so memory leaks (is never handed back) | A owns B, B owns A |

## Lesson
### 1. `Box` puts a value on the heap
A plain variable usually lives on the stack, the memory area for short-lived local values. A `Box` instead stores its value on the heap. The `Box` itself is a small pointer. `*boxed` follows that pointer to the value inside.

`Box` is useful when a value is big, or when a type would otherwise contain itself. A list that contains the next list needs a `Box` in between the two links.

```rust,playground
fn main() {
    let boxed = Box::new(5);
    println!("{}", *boxed);
    let text = Box::new(String::from("Rust"));
    println!("{}", text.len());
}
```
**Predict:** What two lines print?
**What happens:** It prints `5`, then `4`. `*boxed` follows the pointer to `5`. `text.len()` works because `Box<String>` acts like the `String` inside it. When `text` goes out of scope, the heap space is freed automatically.

### 2. A custom box with Deref and Drop
You can build your own smart pointer. `struct MyBox<T>(T)` wraps a value. Implementing the Deref trait tells Rust: "treat `&MyBox<T>` like `&T`". That quiet conversion is deref coercion.

The local project also adds Drop: cleanup code that runs by itself at the end of a scope. In this tiny box we show only Deref, to keep it readable.

```rust,playground
use std::ops::Deref;
struct MyBox<T>(T);
impl<T> Deref for MyBox<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
fn greet(name: &str) -> String {
    format!("Hello, {name}!")
}
fn main() {
    let mine = MyBox(String::from("Rust"));
    println!("{}", greet(&mine));
    println!("{}", *mine);
}
```
**Predict:** What two lines print?
**What happens:** It prints `Hello, Rust!`, then `Rust`. `greet` asked for `&str`. Rust used Deref twice: `&MyBox<String>` became `&String`, then `&str`. `*mine` follows the pointer to the `String`.

### 3. `Rc` shares one value among many owners
Sometimes a value needs more than one owner. `Rc<T>` lets several owners share the same value. `Rc::clone(&a)` does not copy the value; it makes a new owner pointer and raises the strong count by one.

When an owner goes out of scope, the count drops by one. At zero, the value is cleaned up. `Rc` works in one thread only; Day 20 shows the multi-thread cousin, `Arc`.

```rust,playground
use std::rc::Rc;
fn main() {
    let a = Rc::new(String::from("shared"));
    println!("{}", Rc::strong_count(&a));
    {
        let _b = Rc::clone(&a);
        println!("{}", Rc::strong_count(&a));
    }
    println!("{}", Rc::strong_count(&a));
}
```
**Predict:** What three counts print?
**What happens:** It prints `1`, then `2`, then `1`. One owner, then two owners inside the inner block, then back to one when `_b` went out of scope.

### 4. `RefCell` checks the borrowing rules at runtime
Normally Rust checks borrowing rules while compiling. `RefCell<T>` moves that check to runtime, while the program runs. `borrow()` gives a read-only guard. `borrow_mut()` gives a guard that may change the value.

If two mutable guards overlap, or a read guard overlaps a mutable guard, the program panics (stops with an error). Used carefully, this lets you change a value through a shared reference. That is interior mutability, and it is why the local messenger can record messages through `&self`.

```rust,playground
use std::cell::RefCell;
fn main() {
    let cell = RefCell::new(5);
    println!("{}", cell.borrow());
    *cell.borrow_mut() += 10;
    println!("{}", cell.borrow());
}
```
**Predict:** What two numbers print?
**What happens:** It prints `5`, then `15`. The read guard printed 5 and was dropped. The mutable guard added 10. Then a fresh read guard printed 15.

### 5. `Weak` points without owning
If two `Rc` values own each other in a ring — a cycle — each strong count stays at one forever. The values leak: their memory is never handed back.

`Rc::downgrade(&a)` makes a `Weak` pointer to the same value. A `Weak` does not raise the strong count. Call `upgrade()` to get a real `Rc` back, but only while at least one strong owner still lives.

```rust,playground
use std::rc::Rc;
fn main() {
    let owner = Rc::new(7);
    let bookmark = Rc::downgrade(&owner);
    println!("strong {} weak {}", Rc::strong_count(&owner), Rc::weak_count(&owner));
    match bookmark.upgrade() {
        Some(value) => println!("value {}", *value),
        None => println!("gone"),
    }
}
```
**Predict:** What counts print? Does the upgrade succeed?
**What happens:** It prints `strong 1 weak 1`, then `value 7`. The bookmark did not keep the value alive by itself. In the local project, a child points back to its parent with `Weak`, breaking the cycle.

## Your turn
**1. Box a word.** Replace `TODO` with the word `Rust`, so the box holds that word.

```rust,playground
fn main() {
    let boxed = Box::new(String::from("TODO"));
    println!("{}", *boxed);
}
```
**Check:** When finished, the output is exactly:
```text
Rust
```

**2. Add ten through a shared reference.** The function receives `&RefCell<i32>`, a shared reference to the cell. Use `borrow_mut()` to add 10. Replace the comment line with that one statement.

```rust,playground,tests
use std::cell::RefCell;
fn add_ten(cell: &RefCell<i32>) {
    *cell.borrow_mut() += 10;
}
fn main() {
    let cell = RefCell::new(5);
    add_ten(&cell);
    println!("{}", cell.borrow());
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn adds_ten() {
        let cell = RefCell::new(1);
        add_ten(&cell);
        assert_eq!(*cell.borrow(), 11);
    }
}
```
**Check:** When finished, `main` prints `15`, and the test passes.

## Take it to your machine
On your own computer, run the full project in `src/main.rs` with:

```sh
cargo run --manifest-path day-18-smart-pointers/Cargo.toml
cargo test --manifest-path day-18-smart-pointers/Cargo.toml
cargo fmt --check --manifest-path day-18-smart-pointers/Cargo.toml
cargo clippy --all-targets --manifest-path day-18-smart-pointers/Cargo.toml -- -D warnings
```

Old tasks, condensed. Work in `src/main.rs`:
1. `Box` cons list: `enum List { Cons(i32, Box<List>), Nil }` with a `len()` method. Done when the demo list `1 → 2 → 3` has length 3.
2. `MyBox` with Deref and Drop. Done when `greet(&MyBox(String::from("Rust")))` gives `Hello, Rust!` and the drop line prints at the end of the scope.
3. `Rc` shared ownership: clone in nested scopes and print the strong count at each level. Done when the test sees `1 → 2 → 1`.
4. `RefCell` interior mutability: `borrow()` reads, `borrow_mut()` changes. Done when the demo goes `5 → 15`.
5. `Rc<RefCell>` messenger plus `Weak` tree: the mock messenger records warnings at 75%, 90%, and over quota; a child node's parent link is `Weak`. Done when the test sees strong count 1, weak count 1, and the parent value upgrades correctly.

Same pointers, bigger project: the page boxes showed each type alone; your machine runs the list, the messenger, and the tree together.

## Recap
- Now you can put a value on the heap with `Box` and follow it with `*`.
- Now you can explain Deref and deref coercion with your own `MyBox`.
- Now you can share one value with `Rc` and read its strong count.
- Now you can change a value through a shared reference with `RefCell`.
- Now you can break an ownership cycle by using `Weak` for the back link.

## Definition of Done
- [ ] I ran every Try-it box in the Lesson and predicted before looking.
- [ ] I finished both Your turn exercises and matched the Check output.
- [ ] `cargo fmt --check --manifest-path day-18-smart-pointers/Cargo.toml` is clean.
- [ ] `cargo clippy --all-targets --manifest-path day-18-smart-pointers/Cargo.toml -- -D warnings` shows no warnings, and `cargo test --manifest-path day-18-smart-pointers/Cargo.toml` passes.
- [ ] I answered the Day 18 quiz in `quizzes.md`.
- [ ] I marked Day 18 in my progress tracker.

## Resources
- Book Ch 15 (Smart Pointers): <https://doc.rust-lang.org/book/ch15-00-smart-pointers.html> — follow this chapter in the same order as this lesson.
- Explanations and examples are written for this course and follow *The Rust Programming Language* (Steve Klabnik & Carol Nichols), freely available under CC BY-SA 4.0 — see the link above.
- `std::rc`: <https://doc.rust-lang.org/std/rc/index.html>
- `std::cell`: <https://doc.rust-lang.org/std/cell/index.html>

## Stretch (optional)
- Build a deliberate `Rc` cycle with two strong links and watch the strong count never reach zero.
- Traverse a tree whose children are stored in `RefCell<Vec<Rc<Node>>>`, and print the values in order.
