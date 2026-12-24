// Day 26 — Smart Pointers
// Book: The Rust Programming Language, Ch 15 (Box, Deref/Drop, Rc, RefCell,
//       reference cycles with Weak).
// Concepts: `Box<T>` heap allocation + recursive cons list, custom `MyBox`
//           with `Deref`/`Drop`, `Rc<T>` shared ownership + `strong_count`,
//           `RefCell<T>` interior mutability, `Rc<RefCell<T>>` mock
//           messenger (Book Ch 15.5), cycle danger + `Weak` fix.
// Run: `cargo run --manifest-path day-26-smart-pointers/Cargo.toml`
//
// TASKS:
//   1. Box<T> cons list + heap-size demo.
//   2. Custom MyBox with Deref + Drop.
//   3. Rc<T> shared ownership with strong_count.
//   4. RefCell<T> interior mutability.
//   5. Rc<RefCell<T>> mock messenger + Weak cycle warning.

use std::cell::RefCell;
use std::ops::Deref;
use std::rc::{Rc, Weak};

// --- Task 1: Box cons list --------------------------------------------------
/// Recursive list needs indirection: `Box<List>` has a known size, `List`
/// alone would be infinitely sized.
#[derive(Debug, PartialEq)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}

impl List {
    /// Length of the list (pure recursion over borrowed nodes).
    fn len(&self) -> usize {
        match self {
            List::Cons(_, next) => 1 + next.len(),
            List::Nil => 0,
        }
    }
}

/// Build the demo list `1 -> 2 -> 3 -> Nil`.
fn demo_list() -> List {
    List::Cons(
        1,
        Box::new(List::Cons(2, Box::new(List::Cons(3, Box::new(List::Nil))))),
    )
}

// --- Task 2: custom MyBox ----------------------------------------------------
/// Minimal `Box`-like wrapper proving deref coercion + `Drop`.
struct MyBox<T: std::fmt::Debug>(T);

impl<T: std::fmt::Debug> MyBox<T> {
    fn new(value: T) -> Self {
        MyBox(value)
    }
}

impl<T: std::fmt::Debug> Deref for MyBox<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T: std::fmt::Debug> Drop for MyBox<T> {
    fn drop(&mut self) {
        // `Drop::drop` runs deterministically at end of scope.
        println!("Dropping MyBox holding {:?}", self.0);
    }
}

/// Deref coercion: `&MyBox<String>` behaves as `&str` here.
fn greet(name: &str) -> String {
    format!("Hello, {name}!")
}

// --- Task 5a: mock messenger (Book Ch 15.5) -----------------------------------
/// Observer trait the `LimitTracker` notifies.
trait Messenger {
    fn send(&self, msg: &str);
}

/// Test double recording every message via interior mutability.
struct MockMessenger {
    sent_messages: RefCell<Vec<String>>,
}

impl MockMessenger {
    fn new() -> Self {
        MockMessenger {
            sent_messages: RefCell::new(Vec::new()),
        }
    }

    fn message_count(&self) -> usize {
        self.sent_messages.borrow().len()
    }
}

impl Messenger for MockMessenger {
    fn send(&self, msg: &str) {
        // `&self` is shared, yet we mutate — the essence of interior
        // mutability (`borrow_mut` panics on double-borrow at runtime).
        self.sent_messages.borrow_mut().push(String::from(msg));
    }
}

/// Tracks usage against a quota, warning at 75% / 90% / 100%.
struct LimitTracker<'a, T: Messenger> {
    messenger: &'a T,
    value: usize,
    max: usize,
}

impl<'a, T: Messenger> LimitTracker<'a, T> {
    fn new(messenger: &'a T, max: usize) -> Self {
        LimitTracker {
            messenger,
            value: 0,
            max,
        }
    }

    fn set_value(&mut self, value: usize) {
        self.value = value;
        #[allow(clippy::cast_precision_loss)]
        let ratio = self.value as f64 / self.max as f64;
        if ratio >= 1.0 {
            self.messenger.send("Error: over quota!");
        } else if ratio >= 0.9 {
            self.messenger.send("Urgent: above 90% of quota!");
        } else if ratio >= 0.75 {
            self.messenger.send("Warning: above 75% of quota!");
        }
    }
}

// --- Task 5b / 6: cycle warning with Weak ---------------------------------------
/// Tree node: parents held weakly (no ownership), children strongly.
#[derive(Debug)]
struct Node {
    value: i32,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

fn main() {
    println!("=== Day 26 — Smart Pointers (Ch 15) ===\n");

    // --- Task 1: Box ----------------------------------------------------------
    println!("--- Box<T>: cons list on the heap ---");
    let list = demo_list();
    println!("list = {list:?} (len {})", list.len());
    println!(
        "size_of Box<List> = {} bytes (pointer-sized)",
        size_of::<Box<List>>()
    );
    let boxed_five = Box::new(5);
    println!("Box::new(5) derefs to {}", *boxed_five);

    // --- Task 2: MyBox ----------------------------------------------------------
    println!("\n--- MyBox<T>: Deref + Drop ---");
    let owned = MyBox::new(String::from("Rust"));
    // Deref coercion: `&MyBox<String>` -> `&String` -> `&str`.
    println!("{}", greet(&owned));
    println!("explicit deref: {}", *owned);
    // `owned` drops here at end of scope — watch for the Drop message.

    // --- Task 3: Rc ---------------------------------------------------------------
    println!("\n--- Rc<T>: shared ownership ---");
    let shared = Rc::new(String::from("shared-data"));
    println!("count after new: {}", Rc::strong_count(&shared));
    {
        let _clone_a = Rc::clone(&shared);
        println!("count after clone_a: {}", Rc::strong_count(&shared));
        {
            let _clone_b = Rc::clone(&shared);
            println!("count after clone_b: {}", Rc::strong_count(&shared));
        }
        println!("count after clone_b dropped: {}", Rc::strong_count(&shared));
    }
    println!("count after clone_a dropped: {}", Rc::strong_count(&shared));

    // --- Task 4: RefCell ------------------------------------------------------------
    println!("\n--- RefCell<T>: interior mutability ---");
    let cell = RefCell::new(5);
    println!("initial: {}", cell.borrow());
    *cell.borrow_mut() += 10;
    println!("after borrow_mut += 10: {}", cell.borrow());

    // --- Task 5: Rc<RefCell> messenger --------------------------------------------------
    println!("\n--- Rc<RefCell> mock messenger (Book Ch 15.5) ---");
    let mock = MockMessenger::new();
    let mut tracker = LimitTracker::new(&mock, 100);
    tracker.set_value(80); // warning at 75%
    tracker.set_value(95); // urgent at 90%
    tracker.set_value(120); // error over 100%
    println!("sent {} messages:", mock.message_count());
    for msg in mock.sent_messages.borrow().iter() {
        println!("  - {msg}");
    }

    // --- Task 6: Weak breaks cycles -------------------------------------------------------
    println!("\n--- Reference cycles: Weak to the rescue ---");
    let leaf = Rc::new(Node {
        value: 3,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![]),
    });
    let branch = Rc::new(Node {
        value: 5,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![Rc::clone(&leaf)]),
    });
    // Back-link via Weak: does NOT bump `branch`'s strong count.
    *leaf.parent.borrow_mut() = Rc::downgrade(&branch);
    println!(
        "branch strong = {}, weak = {}",
        Rc::strong_count(&branch),
        Rc::weak_count(&branch)
    );
    println!(
        "leaf strong = {}, weak = {}",
        Rc::strong_count(&leaf),
        Rc::weak_count(&leaf)
    );
    match leaf.parent.borrow().upgrade() {
        Some(parent) => println!("leaf's parent value = {}", parent.value),
        None => println!("leaf's parent is gone"),
    }
    println!("branch children count = {}", branch.children.borrow().len());
    println!("If the parent link were Rc (not Weak), leaf <-> branch would");
    println!("leak: strong counts could never reach zero. Weak prevents that.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cons_list_len() {
        assert_eq!(demo_list().len(), 3);
        assert_eq!(List::Nil.len(), 0);
    }

    #[test]
    fn box_derefs_to_value() {
        let b = Box::new(42);
        assert_eq!(*b, 42);
    }

    #[test]
    fn mybox_deref_coercion() {
        let m = MyBox::new(String::from("Rust"));
        assert_eq!(greet(&m), "Hello, Rust!");
        assert_eq!(*m, "Rust");
    }

    #[test]
    fn rc_strong_count_tracks_clones() {
        let a = Rc::new(7);
        assert_eq!(Rc::strong_count(&a), 1);
        let b = Rc::clone(&a);
        assert_eq!(Rc::strong_count(&a), 2);
        drop(b);
        assert_eq!(Rc::strong_count(&a), 1);
    }

    #[test]
    fn refcell_borrow_mut_updates() {
        let cell = RefCell::new(1);
        *cell.borrow_mut() = 99;
        assert_eq!(*cell.borrow(), 99);
    }

    #[test]
    fn messenger_warns_at_75_percent() {
        let mock = MockMessenger::new();
        let mut tracker = LimitTracker::new(&mock, 100);
        tracker.set_value(80);
        assert_eq!(mock.message_count(), 1);
        assert_eq!(
            mock.sent_messages.borrow()[0],
            "Warning: above 75% of quota!"
        );
    }

    #[test]
    fn messenger_errors_over_quota() {
        let mock = MockMessenger::new();
        let mut tracker = LimitTracker::new(&mock, 100);
        tracker.set_value(200);
        assert_eq!(mock.sent_messages.borrow()[0], "Error: over quota!");
    }

    #[test]
    fn weak_parent_does_not_leak_strong_count() {
        let leaf = Rc::new(Node {
            value: 1,
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(vec![]),
        });
        let branch = Rc::new(Node {
            value: 2,
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(vec![Rc::clone(&leaf)]),
        });
        *leaf.parent.borrow_mut() = Rc::downgrade(&branch);
        // Weak link leaves branch's strong count at 1 (owned by `branch`).
        assert_eq!(Rc::strong_count(&branch), 1);
        assert_eq!(Rc::weak_count(&branch), 1);
        assert_eq!(
            leaf.parent.borrow().upgrade().expect("parent lives").value,
            2
        );
    }
}
