# Day 23 — A Gentle Tour of Advanced Rust and `unsafe` (Book Ch 19)

This lesson is a survey: you will meet a few advanced tools, see what each one is for, and use the safe versions of them. It takes about 75 minutes. Try-it boxes run in this page — no install needed. The last section takes the same ideas to your own computer.

## Words you'll learn

| Word | What it means | Tiny example |
|---|---|---|
| `unsafe` | A block or function where you promise the rules yourself; the compiler steps back | `unsafe { *ptr }` |
| raw pointer | An address stored as a value, with no promise that it points at anything real | `*const u8` in a comment |
| borrow | A temporary loan of a value, with rules about sharing and changing | Two loans that can both change a list are not allowed |
| FFI | Calling code written in another language, usually C, from Rust | Declaring a C function in Rust |
| `extern "C"` | A promise to use the C calling style, so another language can call the function | `extern "C" fn inc(x: u32) -> u32` |
| `static mut` | A global value that any code can change; unsafe because nothing stops races | Avoid it; use an atomic instead |
| atomic | A shared value that can be read and changed safely, one step at a time | `AtomicUsize` counting events |
| never type `!` | A type that means "this code never returns a value at all" | A function that always stops the program |
| newtype | A new named type wrapping one value, so two meanings cannot be mixed | `Metres(f64)` versus `Seconds(f64)` |
| associated type | A type chosen by each implementation of a trait | Each iterator-like type picks its item type |
| supertrait | A trait that requires another trait first, then builds on it | A print trait that requires `Display` |

## Lesson

### 1. The safe tools already do the hard job

A slice is a view over a run of values in one list, like "items 2 to 5". `split_at_mut` cuts that view into two separate views at one point. "Safe" means the compiler checks the rules for you: the two views cannot overlap, and both sides of the cut stay inside the original list.

The full project rebuilds this same cut by hand with raw pointers (addresses stored as values, with no safety promise). That hand-built version lives inside an `unsafe` block on your own computer. Here you use the safe built-in version, which is what real code should reach for first.

```rust,playground
fn main() {
    let mut values = [1, 2, 3, 4, 5, 6];
    let (left, right) = values.split_at_mut(3);
    left[0] = 10;
    right[0] = 40;
    println!("left = {:?}", left);
    println!("right = {:?}", right);
    println!("whole = {:?}", values);
}
```

**Predict:** After both changes, what does the whole array print?
**What happens:** It prints `whole = [10, 2, 3, 40, 5, 6]`. The two views touch different parts, so changing each part changes the one original array, with no overlap possible.

### 2. One tiny raw pointer, behind a safe wrapper

`unsafe` is a block where you, the programmer, promise the rules instead of the compiler checking them. A raw pointer is just an address stored as a value. Reading through a raw pointer is allowed only inside `unsafe`, because the address might point at nothing.

A safe wrapper does the checking first, then uses `unsafe` for one small step. Here the wrapper takes a slice (a view over bytes), returns `None` for an empty slice, and only then reads the first byte through a raw pointer. Callers get a plain safe function; the promise is kept on their behalf.

```rust,playground
fn first_byte(bytes: &[u8]) -> Option<u8> {
    if bytes.is_empty() {
        return None;
    }
    // SAFETY: the slice is non-empty and alive for this call,
    // so its first byte really exists and can be read.
    unsafe { Some(*bytes.as_ptr()) }
}

fn main() {
    println!("{:?}", first_byte(&[65, 66, 67]));
    println!("{:?}", first_byte(&[]));
}
```

**Predict:** What do the two lines print?
**What happens:** They print `Some(65)` and `None`. The empty case never reaches the `unsafe` read, so the pointer is only ever used when a real byte is there.

### 3. Advanced types in brief: newtypes that cannot be mixed up

A newtype is a new named type that wraps one value. `Metres` and `Seconds` both wrap a number, but they are different types. The compiler refuses to swap them, so a distance can never be passed where a time belongs by mistake.

The never type `!` is a type that means "never returns". A function marked `-> !` always stops the program, so the code after it never runs. An associated type is a type picked by each implementation of a trait, and a supertrait is a trait that requires another trait first. The full project demos each of these; here, the newtype is the idea to carry away.

```rust,playground
struct Metres(f64);
struct Seconds(f64);

impl Metres {
    fn speed_over(self, time: Seconds) -> f64 {
        if time.0 == 0.0 {
            f64::INFINITY
        } else {
            self.0 / time.0
        }
    }
}

fn main() {
    let distance = Metres(100.0);
    let time = Seconds(10.0);
    println!("speed = {} m/s", distance.speed_over(time));
}
```

**Predict:** What speed prints? Could `Seconds` be passed as the distance instead?
**What happens:** It prints `speed = 10 m/s`. Passing `Seconds` where `Metres` belongs would not compile, because the two newtypes are different types even though both hold a number.

### 4. Count globally with atomics, not `static mut`

A `static mut` is a global value that any code can change. If two threads (separate paths of running code) touch it at the same time, the result is undefined behaviour: the program can do anything, including crash mysteriously. Nothing in the compiler stops this, so `static mut` is a bad habit.

An atomic is a shared value with safe built-in rules for being read and changed one step at a time. `AtomicUsize` counts whole numbers safely, even from many threads. This day's project uses atomics everywhere and keeps `static mut` out of the code entirely.

```rust,playground
use std::sync::atomic::{AtomicUsize, Ordering};

static EVENT_COUNT: AtomicUsize = AtomicUsize::new(0);

fn record_event() -> usize {
    EVENT_COUNT.fetch_add(1, Ordering::SeqCst) + 1
}

fn main() {
    record_event();
    record_event();
    println!("events = {}", EVENT_COUNT.load(Ordering::SeqCst));
}
```

**Predict:** What number prints after two recorded events?
**What happens:** It prints `events = 2`. Each `fetch_add` changes the count in one safe step and hands back the old value, so the count is never caught halfway.

### 5. What `unsafe` does not fix

A borrow is a temporary loan of a value. The rules say a value can have many shared loans at once, or one changing loan, but not two changing loans at the same time. This try-it box is expected to fail: one list gets two changing loans at once, even inside an `unsafe` block.

`unsafe` does not turn off these borrowing rules for ordinary references. It only allows specific extra operations, like reading raw pointers, where you take over the promise yourself. Breaking a borrow rule stays an error, `unsafe` or not. Predicting the failure is the point of this box.

```rust,playground,compile_fail
fn main() {
    let mut values = vec![1, 2, 3];
    // Two changing loans of the same list at once.
    // The second loan is the problem, and `unsafe` does not allow it.
    let first = &mut values[0];
    unsafe {
        let second = &mut values[1];
        println!("{first} and {second}");
    }
}
```

**Predict:** Does adding `unsafe` around the second loan make this compile?
**What happens:** No. The compiler still rejects it, because two changing loans of one list at once break the borrowing rules, and `unsafe` never switches those rules off for safe references.

## Your turn

1. Finish the safe wrapper. In the starter, `first_byte` returns `None` for every input. Change it so an empty slice still returns `None`, but a non-empty slice returns its first byte, reading it through a raw pointer inside an `unsafe` block with a `// SAFETY:` comment above it.
   **Check:** After your change, the output is exactly:
   ```text
   Some(65)
   None
   ```
2. Finish the newtype speed. In the starter, `speed_over` returns the placeholder `0`. Change it so it divides the metres by the seconds, returning `f64::INFINITY` when the seconds are zero.
   **Check:** After your change, the output is exactly:
   ```text
   speed = 10 m/s
   speed = inf m/s
   ```

```rust,playground
struct Metres(f64);
struct Seconds(f64);

fn first_byte(bytes: &[u8]) -> Option<u8> {
    let _ = bytes;
    None
}

impl Metres {
    fn speed_over(self, _time: Seconds) -> f64 {
        0.0
    }
}

fn main() {
    println!("{:?}", first_byte(&[65, 66, 67]));
    println!("{:?}", first_byte(&[]));
    let distance = Metres(100.0);
    println!("speed = {} m/s", distance.speed_over(Seconds(10.0)));
    let still = Metres(100.0);
    println!("speed = {} m/s", still.speed_over(Seconds(0.0)));
}
```

## Take it to your machine

The same survey, at full size, lives in this day's project in `src/main.rs`. Run it on your own computer:

```sh
cargo run --manifest-path day-23-advanced-unsafe/Cargo.toml
cargo test --manifest-path day-23-advanced-unsafe/Cargo.toml
```

The local tasks, condensed:

1. Split a list in two with raw pointers behind a checked safe function. Acceptance: the `split_` tests pass, and every `unsafe` block carries a `// SAFETY:` comment.
2. Wrap an `unsafe` byte-reading function in a safe checked wrapper. Acceptance: `safe_first_byte_reads` passes.
3. Call a function using the C calling style (`extern "C"`), including a real foreign C function behind a safe wrapper. Acceptance: `c_inc_saturates` and the `abs` wrapper tests pass.
4. Count events with an atomic instead of a mutable global. Acceptance: no `static mut` appears in `src/`.
5. Survey the never type, newtypes, associated types, default type parameters, and supertraits. Acceptance: `newtype_speed`, `legs_iterator_sums`, `add_offset_both_impls`, and `outline_uses_display` pass.

Now open `src/main.rs`, read each `// SAFETY:` comment, and check that the promise it makes is really kept.

## Recap

- Now you can reach for safe built-in tools, like `split_at_mut`, before considering `unsafe`.
- Now you can explain what `unsafe` and a raw pointer are, and why raw-pointer reads belong behind a checked safe wrapper.
- Now you can use newtypes so two meanings with the same inner value cannot be mixed up.
- Now you can count shared values with atomics instead of a mutable global.
- Now you know `unsafe` does not switch off the borrowing rules.

## Definition of Done

- [ ] I ran every try-it box on this page, including the one expected to fail.
- [ ] I completed both "Your turn" exercises and matched the expected output.
- [ ] `cargo run --manifest-path day-23-advanced-unsafe/Cargo.toml` completes.
- [ ] `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` are all green for this day.
- [ ] No `static mut` appears in this day's `src/` code.
- [ ] I answered the Day 23 quiz questions in `quizzes.md`.
- [ ] I filled in today's row of my progress tracker.

## Resources

- Book Ch 19: <https://doc.rust-lang.org/book/ch19-00-advanced-features.html>
- Explanations and examples are written for this course and follow *The Rust Programming Language* (Steve Klabnik & Carol Nichols), freely available under CC BY-SA 4.0 — see the link above.
- `std::sync::atomic` docs: <https://doc.rust-lang.org/std/sync/atomic/index.html>

## Stretch (optional)

- Build a tiny box type that behaves like a pointer using the dereference trait, and test it.
- Write a small macro (a rule that writes code for you) that builds test data, and note what it saves you from repeating.
- Audit the project with clippy's undocumented-`unsafe` warning turned on, and fix anything it flags.
