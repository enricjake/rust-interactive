# Day 10 — Collections: Vec, String, HashMap (Book Ch 8)

By the end, you can grow a list with `Vec`, build text with `String`, and look values up by key with `HashMap`. Time: ~75 minutes. Try-it boxes run in this page — no install needed. The last section takes the same ideas to your own computer.

## Words you'll learn

| Word | What it means | Tiny example |
| --- | --- | --- |
| Vec | a list that can grow, one type only | `let mut v: Vec<i32> = Vec::new();` |
| push | add one value to the end of a Vec | `v.push(5);` |
| String | text that you can grow and change | `let mut s = String::new();` |
| HashMap | a lookup table: keys to values | `let mut m = HashMap::new();` |
| key | the thing you look a value up with | `"apple"` |
| value | what the key points at | `3` |
| iterate | visit each item one at a time | `for x in &v { ... }` |

## Lesson

### 1. A Vec grows with `push`

A `Vec` is a list that starts empty and grows. `push` adds one value at the end.

```rust,playground
fn main() {
    let mut nums: Vec<i32> = Vec::new();
    nums.push(5);
    nums.push(10);
    nums.push(15);
    println!("{:?}", nums);
    println!("len = {}", nums.len());
}
```

**Predict:** What two lines print?

**What happens:** It prints `[5, 10, 15]` then `len = 3`. Each `push` made the Vec one longer.

### 2. Reading values out of a Vec

You can read one value with indexing `v[0]`, or visit every value with a `for` loop. Indexing panics on an out-of-range index, so `get` is safer for unknown input.

```rust,playground
fn main() {
    let nums = vec![5, 10, 15];
    println!("first = {}", nums[0]);
    for n in &nums {
        println!("{n}");
    }
}
```

**Predict:** How many lines print?

**What happens:** `first = 5` prints, then `5`, `10`, `15` — one line per element from the loop.

### 3. A String is text you can change

`String` is heap-owned text. `push_str` appends more text; `+` joins two strings into a new one.

```rust,playground
fn main() {
    let mut s = String::from("Rust");
    s.push_str(" is fun");
    println!("{s}");
}
```

**Predict:** What prints?

**What happens:** It prints `Rust is fun`. `push_str` added the words onto the end of `s`.

### 4. HashMap maps keys to values

A `HashMap` stores key–value pairs. `insert` adds a pair; `get` looks a value up by key and returns an `Option`.

```rust,playground
use std::collections::HashMap;

fn main() {
    let mut stock = HashMap::new();
    stock.insert("apples", 3);
    stock.insert("pears", 0);
    println!("apples = {:?}", stock.get("apples"));
    println!("pears  = {:?}", stock.get("pears"));
}
```

**Predict:** What two lines print?

**What happens:** It prints `apples = Some(3)` and `pears = Some(0)`. `get` returns `Some(value)` when the key exists.

## Your turn

1. Sum a Vec of scores. Fill in the TODO so the total prints.

```rust,playground
fn main() {
    let scores = vec![10, 20, 30];
    // TODO: add every score into total
    let mut total = 0;
    println!("total = {total}");
}
```

**Check:** After your fix, the output is exactly:
```
total = 60
```

2. Count words with a HashMap. Each word maps to how many times it appeared.

```rust,playground
use std::collections::HashMap;

fn main() {
    let words = vec!["a", "b", "a"];
    let mut counts: HashMap<&str, i32> = HashMap::new();
    // TODO: for each word, add 1 to counts[word]
    println!("a = {:?}", counts.get("a"));
    println!("b = {:?}", counts.get("b"));
}
```

**Check:** After your fix, the output is exactly:
```
a = Some(2)
b = Some(1)
```

## Take it to your machine

The boxes above ran in your browser with typed-in code. On your machine, the same Vec, String, and HashMap code runs in `src/main.rs`.

```sh
cargo run --manifest-path day-10-collections/Cargo.toml
cargo test --manifest-path day-10-collections/Cargo.toml
cargo fmt --check --manifest-path day-10-collections/Cargo.toml
cargo clippy --all-targets --manifest-path day-10-collections/Cargo.toml -- -D warnings
```

Now do these steps in `src/main.rs`:

1. Vectors: extend `demo_vectors` with a `for` loop that prints each number. Done when the demo output shows all three numbers.
2. Strings: add a `demo_strings` step that joins two `String`s with `+` and prints the result. Done when the run shows the joined text.
3. HashMaps: add a word-count demo counting how often each word appears in a list. Done when `cargo test` passes the count test.
4. Combined: write a function that takes a `Vec<String>` and returns a `HashMap<String, usize>` of word counts. Done when the combined demo prints counts for every word.

## Recap

- Now you can grow a list with `Vec::new()` and `push`.
- Now you can read Vec values by index and by loop.
- Now you can build text with `String` and `push_str`.
- Now you can store and look up key–value pairs with `HashMap`.

## Definition of Done

- [ ] Every Try-it box runs; the last one shows a compile error, as expected
- [ ] Both Your turn exercises print their Check outputs
- [ ] `cargo run --manifest-path day-10-collections/Cargo.toml` prints the full demo
- [ ] `cargo fmt --check`, `cargo clippy`, and `cargo test` are green for this day
- [ ] Day 10 quiz in `quizzes.md` answered
- [ ] Day 10 checked off in your progress tracker

## Resources

- Book Ch 8 (Common Collections): <https://doc.rust-lang.org/book/ch08-00-common-collections.html> — Read this section; the lesson follows the same order.
- Explanations and examples are written for this course and follow *The Rust Programming Language* (Steve Klabnik & Carol Nichols), freely available under CC BY-SA 4.0 — see the link above.
- Book Ch 8.1 (Storing Lists of Values with Vectors): <https://doc.rust-lang.org/book/ch08-01-vectors.html>

## Stretch (optional)

- Make the HashMap word counter case-insensitive by lowercasing every word first.
- Sort a Vec of numbers with `sort()` and print the result.
