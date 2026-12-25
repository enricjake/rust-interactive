// Day 21 — Object-Oriented Features in Rust
//
// The Book Ch. 17. Encapsulation (`pub` struct + private fields),
// trait objects (`dyn Draw`, GUI `Screen` example), the state pattern
// blog `Post` (Draft → PendingReview → Published via boxed state
// trait objects), and a Rust-vs-classic-OOP comparison.
//
// Run: `cargo run --manifest-path day-21-oop-features/Cargo.toml`
//
// TASKS:
// 1. Encapsulate an averaging collection (private fields, validated API).
// 2. Build a `Draw` trait-object GUI (`Screen` holds `Vec<Box<dyn Draw>>`).
// 3. Model a blog `Post` state machine with the state pattern.
// 4. Compare Rust traits/generics against classical inheritance.

use std::fmt::Display;

// ---------------------------------------------------------------------------
// TASK 1: Encapsulation — fields are private, the API enforces invariants.
// ---------------------------------------------------------------------------

/// Running average over added integers.
/// The `list` and `average` fields are private: callers can only mutate
/// through `add` / `remove`, which keep the cached average consistent.
#[derive(Debug, Default)]
pub struct AveragedCollection {
    list: Vec<i32>,
    average: f64,
}

impl AveragedCollection {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, value: i32) {
        self.list.push(value);
        self.update_average();
    }

    /// Removes the first element (Book's example uses `pop`-style removal).
    /// Returns `None` when empty instead of panicking.
    pub fn remove(&mut self) -> Option<i32> {
        let result = if self.list.is_empty() {
            None
        } else {
            Some(self.list.remove(0))
        };
        self.update_average();
        result
    }

    #[must_use]
    pub fn average(&self) -> f64 {
        self.average
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.list.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    fn update_average(&mut self) {
        if self.list.is_empty() {
            self.average = 0.0;
        } else {
            let total: i32 = self.list.iter().sum();
            self.average = f64::from(total) / self.list.len() as f64;
        }
    }
}

// ---------------------------------------------------------------------------
// TASK 2: Trait objects — `Screen` renders heterogeneous `dyn Draw` widgets.
// Static dispatch (generics) would require one concrete type; `dyn Draw`
// enables a mixed list at the cost of a vtable indirection.
// ---------------------------------------------------------------------------

/// Every widget that can be drawn on a `Screen`.
pub trait Draw {
    fn draw(&self) -> String;
}

pub struct Button {
    pub label: String,
    pub width: u32,
}

impl Draw for Button {
    fn draw(&self) -> String {
        format!("[Button: {} ({}px)]", self.label, self.width)
    }
}

pub struct SelectBox {
    pub options: Vec<String>,
}

impl Draw for SelectBox {
    fn draw(&self) -> String {
        format!("<Select: {}>", self.options.join(" | "))
    }
}

/// Holds widgets of *different* concrete types behind one trait object type.
pub struct Screen {
    pub components: Vec<Box<dyn Draw>>,
}

impl Screen {
    #[must_use]
    pub fn new() -> Self {
        Self {
            components: Vec::new(),
        }
    }

    /// Render every component in order; pure output for easy testing.
    #[must_use]
    pub fn render(&self) -> Vec<String> {
        self.components.iter().map(|c| c.draw()).collect()
    }

    pub fn run(&self) {
        for line in self.render() {
            println!(" {line}");
        }
    }
}

impl Default for Screen {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// TASK 3: State pattern — blog Post (Draft → PendingReview → Published).
// Follows The Book: `Post` holds `Option<Box<dyn State>>`; each state
// decides what `request_review` / `approve` transitions to, and `content`
// is only visible when published.
// ---------------------------------------------------------------------------

trait State {
    fn request_review(self: Box<Self>) -> Box<dyn State>;
    fn approve(self: Box<Self>) -> Box<dyn State>;
    fn content<'a>(&self, _post: &'a Post) -> &'a str {
        ""
    }
    fn name(&self) -> &'static str;
}

struct Draft {}
struct PendingReview {}
struct Published {}

impl State for Draft {
    fn request_review(self: Box<Self>) -> Box<dyn State> {
        Box::new(PendingReview {})
    }
    fn approve(self: Box<Self>) -> Box<dyn State> {
        self // approving a draft is a no-op
    }
    fn name(&self) -> &'static str {
        "Draft"
    }
}

impl State for PendingReview {
    fn request_review(self: Box<Self>) -> Box<dyn State> {
        self
    }
    fn approve(self: Box<Self>) -> Box<dyn State> {
        Box::new(Published {})
    }
    fn name(&self) -> &'static str {
        "PendingReview"
    }
}

impl State for Published {
    fn request_review(self: Box<Self>) -> Box<dyn State> {
        self
    }
    fn approve(self: Box<Self>) -> Box<dyn State> {
        self
    }
    fn content<'a>(&self, post: &'a Post) -> &'a str {
        &post.content
    }
    fn name(&self) -> &'static str {
        "Published"
    }
}

pub struct Post {
    state: Option<Box<dyn State>>,
    content: String,
}

impl Post {
    #[must_use]
    pub fn new() -> Self {
        Self {
            state: Some(Box::new(Draft {})),
            content: String::new(),
        }
    }

    pub fn add_text(&mut self, text: &str) {
        self.content.push_str(text);
    }

    #[must_use]
    pub fn state_name(&self) -> &'static str {
        match self.state.as_ref() {
            Some(s) => s.name(),
            None => "Unknown",
        }
    }

    pub fn request_review(&mut self) {
        if let Some(s) = self.state.take() {
            self.state = Some(s.request_review());
        }
    }

    pub fn approve(&mut self) {
        if let Some(s) = self.state.take() {
            self.state = Some(s.approve());
        }
    }

    #[must_use]
    pub fn content(&self) -> &str {
        match self.state.as_ref() {
            Some(s) => s.content(self),
            None => "",
        }
    }
}

impl Default for Post {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// TASK 4: Rust-vs-OOP comparison (also demonstrated in `main`).
// ---------------------------------------------------------------------------

/// One-line summary used by the demo and tested below.
#[must_use]
pub fn oop_comparison(topic: &str) -> String {
    match topic {
        "inheritance" => {
            "Rust has no inheritance; prefer composition + traits + generics.".to_string()
        }
        "polymorphism" => {
            "Static (generics, monomorphized) or dynamic (dyn Trait) dispatch.".to_string()
        }
        "encapsulation" => "Privacy via modules: `pub` API with private fields.".to_string(),
        _ => format!("No comparison entry for '{topic}'; see Book Ch. 17."),
    }
}

impl Display for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Button({})", self.label)
    }
}

fn main() {
    println!("=== Day 21: OOP Features in Rust ===\n");

    // TASK 1.
    println!("--- Task 1: Encapsulation (AveragedCollection) ---");
    let mut avg = AveragedCollection::new();
    for v in [10, 20, 30] {
        avg.add(v);
    }
    println!(" after adding [10, 20, 30]: average = {:.2}", avg.average());
    let removed = avg.remove();
    match removed {
        Some(v) => println!(" removed {v}; new average = {:.2}", avg.average()),
        None => println!(" nothing to remove"),
    }
    // `avg.list` would NOT compile here — fields are private to this module's
    // type... (same file can see them, but external crates cannot).
    println!();

    // TASK 2.
    println!("--- Task 2: Trait objects (Screen + dyn Draw) ---");
    let screen = Screen {
        components: vec![
            Box::new(Button {
                label: "OK".to_string(),
                width: 80,
            }),
            Box::new(SelectBox {
                options: vec!["yes".to_string(), "no".to_string()],
            }),
        ],
    };
    screen.run();
    println!();

    // TASK 3.
    println!("--- Task 3: State pattern (Post) ---");
    let mut post = Post::new();
    post.add_text("I ate a salad for lunch today");
    println!(" state={} content='{}'", post.state_name(), post.content());
    post.request_review();
    println!(" state={} content='{}'", post.state_name(), post.content());
    post.approve();
    println!(" state={} content='{}'", post.state_name(), post.content());
    println!();

    // TASK 4.
    println!("--- Task 4: Rust vs classic OOP ---");
    for topic in ["encapsulation", "inheritance", "polymorphism"] {
        println!(" {topic}: {}", oop_comparison(topic));
    }
    println!(" Rule of thumb: composition + traits over inheritance hierarchies.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn averaged_collection_tracks_average() {
        let mut a = AveragedCollection::new();
        assert!(a.is_empty());
        a.add(10);
        a.add(20);
        a.add(30);
        assert_eq!(a.len(), 3);
        assert!((a.average() - 20.0).abs() < f64::EPSILON);
    }

    #[test]
    fn averaged_collection_remove_updates() {
        let mut a = AveragedCollection::new();
        assert_eq!(a.remove(), None);
        a.add(4);
        a.add(6);
        assert_eq!(a.remove(), Some(4));
        assert!((a.average() - 6.0).abs() < f64::EPSILON);
    }

    #[test]
    fn screen_renders_all_widgets() {
        let screen = Screen {
            components: vec![
                Box::new(Button {
                    label: "OK".to_string(),
                    width: 80,
                }),
                Box::new(SelectBox {
                    options: vec!["a".to_string(), "b".to_string()],
                }),
            ],
        };
        let rendered = screen.render();
        assert_eq!(rendered.len(), 2);
        assert!(rendered[0].contains("OK"));
        assert!(rendered[1].contains('a'));
    }

    #[test]
    fn post_hides_content_until_published() {
        let mut post = Post::new();
        post.add_text("secret draft");
        assert_eq!(post.state_name(), "Draft");
        assert_eq!(post.content(), "");
        post.request_review();
        assert_eq!(post.state_name(), "PendingReview");
        assert_eq!(post.content(), "");
        post.approve();
        assert_eq!(post.state_name(), "Published");
        assert_eq!(post.content(), "secret draft");
    }

    #[test]
    fn post_approve_draft_is_noop() {
        let mut post = Post::new();
        post.add_text("hi");
        post.approve(); // Draft::approve returns self
        assert_eq!(post.state_name(), "Draft");
        assert_eq!(post.content(), "");
    }

    #[test]
    fn oop_comparison_known_topics() {
        assert!(oop_comparison("inheritance").contains("no inheritance"));
        assert!(oop_comparison("polymorphism").contains("dispatch"));
        assert!(oop_comparison("encapsulation").contains("Privacy"));
        assert!(oop_comparison("unknown").contains("No comparison"));
    }
}
