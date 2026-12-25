# Day 16 — Closures and Iterators (Book Ch 13)
You will write small pieces of code that remember values, and you will work through lists one value at a time. Time: about 75 minutes. Try-it boxes run in this page — no install needed. The last section takes the same ideas to your own computer.

## Words you'll learn
| Word | What it means | Tiny example |
|---|---|---|
| closure | A small piece of code saved in a variable, like a tiny function you can call later | `let double = \|x\| x * 2;` |
| capture | A closure "remembers" a variable from nearby code and uses it when called | `base` in `\|x\| x + base` |
| borrow | Use a value without taking ownership of it. Ownership means "the one owner who must clean it up" | reading `base` |
| Fn / FnMut / FnOnce | Three kinds of closure ability. A **trait** is a set of abilities a type promises. `Fn` only reads, `FnMut` may change captured values, `FnOnce` may use up a captured value so it can be called only once | read / change / use once |
| iterator | An object that gives values one at a time, then says "no more" | `0..3` gives 0, 1, 2 |
| adapter | An iterator method that picks, changes, or skips values and returns a new iterator | `.map(...)`, `.filter(...)` |
| lazy | No real work happens until someone asks for a value | `.filter(...)` alone does nothing yet |
| collect | Gather all values from an iterator into one list. A `Vec` is a list that can grow | `.collect::<Vec<_>>()` |
| Option, Some, None | `Option` means "a value, or no value". `Some(v)` holds a value. `None` means no value | `Some(5)`, `None` |
| move closure | A closure written with the word `move`. It takes ownership of captured values instead of borrowing them | `move \|\| x + 1` |

## Lesson
### 1. A closure remembers a number by reading it
A closure is code between two `|` marks. Here `|x| x + base` takes `x` and adds `base`.

`base` is not passed in. The closure captures it, which means it remembers the value from the code around it. It only reads `base`, so the same closure can be called many times.

```rust,playground
fn main() {
    let base = 10;
    let add_base = |x: i32| x + base;
    println!("{}", add_base(5));
    println!("{}", add_base(1));
}
```
**Predict:** What two numbers print?
**What happens:** It prints `15`, then `11`. The closure read `base` (10) each time. Nothing changed, so this kind is called `Fn`.

### 2. A closure can change what it remembers
A closure may also change a captured variable. That captured variable must be declared with `let mut`. The closure variable itself also needs `let mut` so you are allowed to call it.

This kind is called `FnMut`. A third kind, `FnOnce`, uses up a captured value, so it can be called only once.

```rust,playground
fn main() {
    let mut tally = 0;
    let mut bump = || {
        tally += 1;
        tally
    };
    println!("{}", bump());
    println!("{}", bump());
}
```
**Predict:** What numbers print, in order?
**What happens:** It prints `1`, then `2`. Each call changed `tally` and returned the new value.

### 3. Iterators give values one at a time
An iterator is a machine that hands out values one by one. Adapters sit between the start and the end. `.filter(...)` keeps only some values. `.map(...)` changes each kept value.

Adapters are lazy. `sum()` at the end is what asks for values and adds them up.

```rust,playground
fn main() {
    let nums = [1, 2, 3, 4];
    let total: i32 = nums
        .iter()
        .filter(|n| *n % 2 == 0)
        .map(|n| n * n)
        .sum();
    println!("{total}");
}
```
**Predict:** Which numbers survive the filter? What is the total?
**What happens:** Only 2 and 4 survive. They become 4 and 16. The sum is `20`.

### 4. A fallback that runs only when needed
`Option` holds `Some(value)` or `None`. The method `unwrap_or_else(...)` takes a closure. If there is a `Some`, it uses that value and does not call the closure. If there is `None`, it calls the closure to make a fallback value.

The shirt store in the local code uses this idea: use the customer's colour preference, or count the shirts only when there is no preference.

```rust,playground
fn main() {
    let no_choice: Option<&str> = None;
    let colour = no_choice.unwrap_or_else(|| "Blue");
    println!("{colour}");
    let choice: Option<&str> = Some("Red");
    println!("{}", choice.unwrap_or_else(|| "Blue"));
}
```
**Predict:** What two colour words print?
**What happens:** It prints `Blue`, then `Red`. The fallback closure ran only for `None`.

### 5. Make your own iterator
Sometimes the built-in sources are not enough. You can make your own iterator by writing a struct (a record of fields) and promising two things: what type of value it gives, and how `next()` works.

`next()` returns `Some(value)` for each value, then `None` when done. `collect()` keeps calling `next()` until it gets `None`.

```rust,playground
struct Counter { count: u32 }
impl Iterator for Counter {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.count < 5 {
            self.count += 1;
            Some(self.count)
        } else {
            None
        }
    }
}
fn main() {
    let values: Vec<u32> = Counter { count: 0 }.collect();
    println!("{values:?}");
}
```
**Predict:** What list prints?
**What happens:** It prints `[1, 2, 3, 4, 5]`. `next()` counted up to 5, then returned `None` to stop.

## Your turn
**1. Squares of the even numbers.** Change the chain in this starter. Keep only even numbers with `.filter(...)`, then square them with `.map(...)`, then sum with `.sum()`.

```rust,playground
fn main() {
    let nums = [1, 2, 3, 4];
    // TODO: add .filter(...) for evens, and change .map(...) to square.
    let total: i32 = nums.iter().map(|n| n).sum();
    println!("{total}");
}
```
**Check:** When finished, the output is exactly:
```text
20
```

**2. Double every number and sum.** Read the `sum_doubled` chain (`.iter()`, `.map(...)` to double, `.sum()`), predict the test outputs, then write a similar `sum_tripled` with its own test.

```rust,playground,tests
fn sum_doubled(nums: &[i32]) -> i32 {
    nums.iter().map(|n| n * 2).sum()
}
fn main() {
    println!("{}", sum_doubled(&[1, 2, 3]));
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn doubles_and_sums() {
        assert_eq!(sum_doubled(&[1, 2, 3]), 12);
    }
    #[test]
    fn empty_is_zero() {
        assert_eq!(sum_doubled(&[]), 0);
    }
}
```
**Check:** When finished, `main` prints `12`, and both tests pass.

## Take it to your machine
On your own computer, Cargo (the Rust build tool) runs the full project in `src/main.rs`. Run it with:

```sh
cargo run --manifest-path day-16-closures-iterators/Cargo.toml
cargo test --manifest-path day-16-closures-iterators/Cargo.toml
cargo fmt --check --manifest-path day-16-closures-iterators/Cargo.toml
cargo clippy --all-targets --manifest-path day-16-closures-iterators/Cargo.toml -- -D warnings
```

Old tasks, condensed. Work in `src/main.rs`:
1. Shirt store: `giveaway` uses `unwrap_or_else(|| self.most_stocked())`. Done when `giveaway(None)` picks Blue for `[Blue, Red, Blue]`.
2. `Fn` / `FnMut` / `FnOnce` helpers: `call_twice_f`, `call_twice_f_mut`, `call_once_f_once`. Done when the `FnMut` test gives `(5, 10)`.
3. `move` closure: send a `String` into a thread with `thread::spawn(move || ...)`, then `join` it. Done when the output says `thread says: hello from main`.
4. Iterator pipeline: `sum_even_squares` and `filter_map_collect`. Done when `[1, 2, 3, 4]` gives sum `20`.
5. Custom `Counter` iterator yielding 1 to 5. Done when it composes with zip/skip/map/filter/sum to give `18`.

Same code, bigger project: the page boxes showed one idea at a time; your machine runs all five together.

## Recap
- Now you can write a closure that reads or changes a captured value.
- Now you can explain `Fn`, `FnMut`, and `FnOnce` in plain words.
- Now you can chain lazy adapters and finish with `collect()` or `sum()`.
- Now you can use `unwrap_or_else` so a fallback runs only for `None`.
- Now you can build a custom iterator with `next()`.

## Definition of Done
- [ ] I ran every Try-it box in the Lesson and predicted before looking.
- [ ] I finished both Your turn exercises and matched the Check output.
- [ ] `cargo fmt --check --manifest-path day-16-closures-iterators/Cargo.toml` is clean.
- [ ] `cargo clippy --all-targets --manifest-path day-16-closures-iterators/Cargo.toml -- -D warnings` shows no warnings, and `cargo test --manifest-path day-16-closures-iterators/Cargo.toml` passes.
- [ ] I answered the Day 16 quiz in `quizzes.md`.
- [ ] I marked Day 16 in my progress tracker.

## Resources
- Book Ch 13 (Closures and Iterators): <https://doc.rust-lang.org/book/ch13-00-functional-features.html> — follow this chapter in the same order as this lesson.
- Explanations and examples are written for this course and follow *The Rust Programming Language* (Steve Klabnik & Carol Nichols), freely available under CC BY-SA 4.0 — see the link above.
- `std::iter::Iterator`: <https://doc.rust-lang.org/std/iter/trait.Iterator.html>
- Book Ch 13.1 (Closures): <https://doc.rust-lang.org/book/ch13-01-closures.html>

## Stretch (optional)
- Give `Counter` a `DoubleEndedIterator` ability, so it can also count down from the back.
- Rewrite `most_stocked` with `.fold(...)`, which combines values one at a time into a running total.
