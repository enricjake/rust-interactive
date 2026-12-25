# Day 21 — Hiding Data and Drawing Different Things (Book Ch 17)

This lesson shows how to hide a value's insides, how to put different kinds of things in one list, and how to let an object change stage. It takes about 60 minutes. Try-it boxes run in this page — no install needed. The last section takes the same ideas to your own computer.

## Words you'll learn

| Word | What it means | Tiny example |
|---|---|---|
| encapsulation | Hiding the insides of a value and offering named actions instead | A score box only lets you add a score |
| private field | Data inside a value that code outside its home cannot touch directly | `list` with no `pub` in front of it |
| `pub` (public) | Allowed to use from outside | `pub fn average(&self)` |
| invariant | A promise that must stay true, such as "the average matches the list" | The average is recomputed after every change |
| trait | A named list of actions a type promises to provide | `trait Draw` promises a `draw` action |
| trait object | A value used through a trait, without knowing its exact type | A screen entry that can draw, whatever it is |
| `dyn` | Short for "dynamic": decide which action runs when the program runs | `Box<dyn Draw>` |
| `Box` | A box that stores a value elsewhere and gives back a handle to it | `Box::new(Button { .. })` |
| state machine | Steps an object moves through, one at a time, in a fixed order | Draft, then Pending Review, then Published |
| inheritance | A classic object-oriented idea where a child type copies actions from a parent type | Rust does not use this; see Lesson 4 |

## Lesson

### 1. Hide the insides, offer actions

Encapsulation means hiding the insides of a value. The fields are private, so other code cannot reach in and break the promise. Instead, the code offers actions. Here the promise is that the average always matches the list of scores. Every action that changes the list recomputes the average. Calls like `scores.add(20)` change the value through an action, not by touching the list directly.

`pub` means public: allowed from outside. A field or action without `pub` stays private. In this one-file try-it, `main` lives in the same file, so the point is the habit: change the value only through its actions.

```rust,playground
struct Scores {
    list: Vec<i32>,
    average: f64,
}

impl Scores {
    fn new() -> Self {
        Self { list: Vec::new(), average: 0.0 }
    }
    fn add(&mut self, value: i32) {
        self.list.push(value);
        let total: i32 = self.list.iter().sum();
        self.average = total as f64 / self.list.len() as f64;
    }
    fn average(&self) -> f64 {
        self.average
    }
}

fn main() {
    let mut scores = Scores::new();
    scores.add(10);
    scores.add(20);
    scores.add(30);
    println!("average = {}", scores.average());
}
```

**Predict:** What is the average of 10, 20, and 30?
**What happens:** It prints `average = 20`. The list and the average both live inside `Scores`. Only `add` changes them, and `add` recomputes the average each time, so the two can never disagree.

### 2. Different things, one list: trait objects

A trait is a promise: "every type with this trait can do these actions." `Draw` promises a `draw` action that returns text. A button and a select box are different types, but both can promise `Draw`.

`dyn` means dynamic: the exact type is decided when the program runs. `Box<dyn Draw>` is a boxed trait object: a handle to some value that can draw. A `Vec` of those handles can hold a button next to a select box, because the list only asks for the promised `draw` action.

```rust,playground
trait Draw {
    fn draw(&self) -> String;
}

struct Button { label: String }
struct SelectBox { options: Vec<String> }

impl Draw for Button {
    fn draw(&self) -> String {
        format!("[Button: {}]", self.label)
    }
}
impl Draw for SelectBox {
    fn draw(&self) -> String {
        format!("<Select: {}>", self.options.join(" | "))
    }
}

fn main() {
    let screen: Vec<Box<dyn Draw>> = vec![
        Box::new(Button { label: "OK".to_string() }),
        Box::new(SelectBox { options: vec!["yes".to_string(), "no".to_string()] }),
    ];
    for item in &screen {
        println!("{}", item.draw());
    }
}
```

**Predict:** What two lines print, and in what order?
**What happens:** It prints `[Button: OK]` then `<Select: yes | no>`. Each boxed item remembers its real type, so `draw` runs the matching version for that item.

### 3. An object that changes stage

A state machine moves through stages in a fixed order. Each stage decides where the next action leads. A blog post starts as a draft. Asking for a review moves it to pending review. Approving there moves it to published. Approving a draft does nothing, because a draft has nowhere to go.

The post's text exists from the start, but it is only shown once the post is published. Until then, `visible_text` returns an empty string. This small version uses an enum for the stage. The version on your own computer uses trait objects for the stages; the moving rules read the same way.

```rust,playground
#[derive(Clone, Copy, PartialEq)]
enum Stage { Draft, PendingReview, Published }

struct Post {
    stage: Stage,
    text: String,
}

impl Post {
    fn new(text: &str) -> Self {
        Self { stage: Stage::Draft, text: text.to_string() }
    }
    fn request_review(&mut self) {
        if self.stage == Stage::Draft {
            self.stage = Stage::PendingReview;
        }
    }
    fn approve(&mut self) {
        if self.stage == Stage::PendingReview {
            self.stage = Stage::Published;
        }
    }
    fn visible_text(&self) -> &str {
        if self.stage == Stage::Published { &self.text } else { "" }
    }
}

fn main() {
    let mut post = Post::new("hello readers");
    println!("draft shows: '{}'", post.visible_text());
    post.request_review();
    post.approve();
    println!("published shows: '{}'", post.visible_text());
}
```

**Predict:** What does the first line show? What does the second line show?
**What happens:** The first line is `draft shows: ''` because a draft shows no text. After review and approval, the second line is `published shows: 'hello readers'`.

### 4. Build with parts instead of inheritance

Inheritance is the classic idea where a child type copies actions from a parent type and adds its own. Rust has no inheritance. Instead, Rust puts one value inside another value. This is called composition: building a bigger thing out of parts.

A car has an engine part inside it. The car does not copy the engine's actions; it asks its engine part for the power. The same habit works for traits: a type can promise an action while holding a part that does the real work.

```rust,playground
struct Engine {
    power: u32,
}

struct Car {
    engine: Engine,
}

impl Car {
    fn describe(&self) -> String {
        format!("car with {} horsepower", self.engine.power)
    }
}

fn main() {
    let car = Car { engine: Engine { power: 120 } };
    println!("{}", car.describe());
}
```

**Predict:** What does the car print?
**What happens:** It prints `car with 120 horsepower`. The car holds an engine part instead of inheriting from an engine type, and asks that part for its power.

## Your turn

1. Add a third kind of screen item. In the starter, `TextField` already promises `Draw` but returns the placeholder `TODO`. Replace the placeholder so it returns `[Text: <text>]`, then run.
   **Check:** After your change, the output is exactly:
   ```text
   [Button: OK]
   <Select: yes | no>
   [Text: hello]
   ```
2. Let a draft be approved only after review. In the starter, `approve` does nothing yet. Fill it in so it moves `PendingReview` to `Published` and leaves every other stage unchanged.
   **Check:** After your change, the output is exactly:
   ```text
   stage after approve on draft: Draft
   stage after approve on pending: Published
   ```

```rust,playground
trait Draw {
    fn draw(&self) -> String;
}

struct Button { label: String }
struct SelectBox { options: Vec<String> }
struct TextField { text: String }

impl Draw for Button {
    fn draw(&self) -> String { format!("[Button: {}]", self.label) }
}
impl Draw for SelectBox {
    fn draw(&self) -> String { format!("<Select: {}>", self.options.join(" | ")) }
}
impl Draw for TextField {
    fn draw(&self) -> String {
        "TODO".to_string()
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Stage { Draft, PendingReview, Published }

fn approve(on: Stage) -> Stage {
    // TODO: PendingReview -> Published; any other stage stays as it is.
    on
}

fn main() {
    let screen: Vec<Box<dyn Draw>> = vec![
        Box::new(Button { label: "OK".to_string() }),
        Box::new(SelectBox { options: vec!["yes".to_string(), "no".to_string()] }),
        Box::new(TextField { text: "hello".to_string() }),
    ];
    for item in &screen {
        println!("{}", item.draw());
    }
    println!("stage after approve on draft: {:?}", approve(Stage::Draft));
    println!("stage after approve on pending: {:?}", approve(Stage::PendingReview));
}
```

## Take it to your machine

The same ideas, at full size, live in this day's project in `src/main.rs`. Run it on your own computer:

```sh
cargo run --manifest-path day-21-oop-features/Cargo.toml
cargo test --manifest-path day-21-oop-features/Cargo.toml
```

The local tasks, condensed:

1. Encapsulation: keep `AveragedCollection`'s list and cached average consistent through `add` and `remove`; removing from empty returns `None`. Acceptance: the `averaged_collection` tests pass.
2. Trait objects: implement `Draw` for `Button` and `SelectBox`, store both in one `Screen`, and render them. Acceptance: `screen_renders_all_widgets` passes.
3. State pattern: implement the three stages so a post's content appears only once published, and approving a draft does nothing. Acceptance: `post_hides_content_until_published` and `post_approve_draft_is_noop` pass.
4. Comparison: read the Rust-versus-classic-OOP notes in the demo and add one entry of your own. Acceptance: `oop_comparison_known_topics` passes.

Now open `src/main.rs` and find each idea from this page at full size.

## Recap

- Now you can hide data behind actions so a promise, called an invariant, always holds.
- Now you can store different types in one list using trait objects with `Box<dyn Trait>`.
- Now you can model stages with a state machine and gate what each stage allows.
- Now you can build bigger types from parts (composition) instead of inheritance.

## Definition of Done

- [ ] I ran every try-it box on this page.
- [ ] I completed both "Your turn" exercises and matched the expected output.
- [ ] `cargo run --manifest-path day-21-oop-features/Cargo.toml` renders the screen and publishes the post.
- [ ] `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` are all green for this day.
- [ ] I answered the Day 21 quiz questions in `quizzes.md`.
- [ ] I filled in today's row of my progress tracker.

## Resources

- Book Ch 17: <https://doc.rust-lang.org/book/ch17-00-oop.html>
- Explanations and examples are written for this course and follow *The Rust Programming Language* (Steve Klabnik & Carol Nichols), freely available under CC BY-SA 4.0 — see the link above.
- `std::boxed::Box` docs: <https://doc.rust-lang.org/std/boxed/struct.Box.html>

## Stretch (optional)

- Add a third widget, such as a text field, without changing the `Screen` type.
- Rebuild the post stages using generic types instead of trait objects, and compare how the code reads.
- Write a manual `Default` implementation instead of deriving one, and note the difference.
