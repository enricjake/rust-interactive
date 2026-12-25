# Day 26 — Collections & Slice Algorithms

Part II — Beyond the Book · Prerequisite: Day 10 (collections) · Time: ~75 min

> **Part II — Beyond the Book.** You should already know: Day 10 (collections). New words are defined as they appear.
> Try-it boxes run in this page; the full project runs on your machine (commands below).

### Warm-up (runs in this page)
```rust,playground
use std::collections::VecDeque;
fn main() {
    let mut q = VecDeque::new();
    q.push_back("middle");
    q.push_front("first");
    q.push_back("last");
    for item in &q { println!("{item}"); }
}
```
**Predict:** Which line prints first? **What happens:** `first`, `middle`, `last` — VecDeque adds and removes efficiently at both ends, unlike Vec where inserting at the front shifts everything.

## Objectives

- Use `VecDeque` for FIFO and ring-buffer workloads (`push_front`, `rotate_left`, `make_contiguous`).
- Build a priority queue with `BinaryHeap` and flip it to a min-heap with `Reverse`.
- Query ordered data with `BTreeMap::range` and explain when it beats `HashMap`.
- Do set algebra with `HashSet` (`intersection`, `union`, `difference`).
- Return `Cow<'_, str>` so callers borrow when possible and allocate only on change.
- Replace hand-written loops with `chunks`, `windows`, `sort_by_key`, `binary_search_by_key`,
  `dedup`, `retain`, and `drain`.

## Pre-read

- `std::collections` overview: <https://doc.rust-lang.org/std/collections/index.html>
- `VecDeque`: <https://doc.rust-lang.org/std/collections/struct.VecDeque.html>
- `BinaryHeap`: <https://doc.rust-lang.org/std/collections/struct.BinaryHeap.html>
- `BTreeMap`: <https://doc.rust-lang.org/std/collections/struct.BTreeMap.html>
- `Cow`: <https://doc.rust-lang.org/std/borrow/enum.Cow.html>
- Slice methods: <https://doc.rust-lang.org/std/primitive.slice.html>

## Demo

`cargo run --manifest-path day-26-collections-algorithms/Cargo.toml` prints:

1. `--- VecDeque ---`: a queue built with `push_back` + `push_front`, two items
   drained FIFO, `rotate_left`, and `make_contiguous`.
2. `--- BinaryHeap ---`: `k_smallest(3)` over `[7,2,9,4,1,8]` → `[1,2,4]`.
3. `--- BTreeMap ---`: insertion order `ada,bob,cy,dee` iterates sorted; `b..=d`
   returns only `bob` and `cy`.
4. `--- HashSet ---`: intersection `["async","rust"]`, union size `4`.
5. `--- Cow ---`: `"  HELLO  "` becomes owned `"hello"`, `"  already-clean  "`
   stays borrowed.
6. `--- Slices ---`: moving averages, chunk lengths, binary search hit/miss,
   `sort` + `dedup`, `retain`, and `drain`.

## Tasks

### 1. Fixed-capacity ring buffer

Steps: write `struct RingBuffer<T> { inner: VecDeque<T>, capacity: usize }` with
`push` that pops the front when full, plus `iter()` and `len()`.

Acceptance: pushing `1,2,3` into capacity `2` leaves `[2,3]`; a test asserts the
eviction order.

### 2. Stable priority queue

Steps: define `struct Job { priority: u8, seq: u64, name: String }`; implement
`Ord` so higher priority wins and equal priorities are ordered by `seq` (FIFO).
Push three jobs and pop them in `main`.

Acceptance: a test asserts the pop order is `high, mid-a, mid-b, low` for two
equal-priority jobs inserted in order.

### 3. `BTreeMap` range count

Steps: write `fn count_in_range(map: &BTreeMap<u32, String>, low: u32, high: u32) -> usize`
using `.range(low..=high).count()`; call it with a gap in the keys.

Acceptance: keys `1,2,5,8` and range `2..=5` count `2`; a test covers an empty range.

### 4. Set difference and symmetry

Steps: add `fn only_in_left` and `fn symmetric_difference` returning sorted `Vec<String>`;
use `difference` and `symmetric_difference`.

Acceptance: left `{a,b,c}`, right `{b,c,d}` → only-left `["a"]`,
symmetric `["a","d"]`; both tested.

### 5. `Cow` with Unicode

Steps: change `normalize` to uppercase instead of lowercase, but only allocate
when the trimmed input contains a lowercase character. Test `"  MiXeD  "` and
`" 123  "`.

Acceptance: `" 123 "` is `Cow::Borrowed`, `"  MiXeD  "` is `Cow::Owned("  MIXED  ")`
(or the trimmed variant you chose — document the choice); both tested.

## Stretch

- Implement `k_largest` by reusing `k_smallest` and a `Reverse` wrapper.
- Replace `batch_lengths` with an iterator that yields `&[u32]` slices and compare
  allocation counts with `Vec<usize>`.
- Benchmark `HashMap` vs `BTreeMap` lookups on 100k keys with `Instant`.
- Read the `VecDeque` docs on `make_contiguous` and explain when it costs O(n).

## Definition of Done checklist

- [ ] `cargo run --manifest-path day-26-collections-algorithms/Cargo.toml` shows all six sections
- [ ] `cargo fmt --check --manifest-path day-26-collections-algorithms/Cargo.toml` clean
- [ ] `cargo clippy --all-targets --manifest-path day-26-collections-algorithms/Cargo.toml -- -D warnings` zero warnings
- [ ] `cargo test --manifest-path day-26-collections-algorithms/Cargo.toml` all green (≥ 9 tests)
- [ ] Quiz 11 in `quizzes.md` answered (`VecDeque`, `BinaryHeap`, `BTreeMap`, `Cow`)

## Resources

- `std::collections`: <https://doc.rust-lang.org/std/collections/index.html>
- `BinaryHeap` + `Reverse`: <https://doc.rust-lang.org/std/cmp/struct.Reverse.html>
- `BTreeMap` range queries: <https://doc.rust-lang.org/std/collections/struct.BTreeMap.html#method.range>
- `Cow` (clone-on-write): <https://doc.rust-lang.org/std/borrow/enum.Cow.html>
- Slice patterns: <https://doc.rust-lang.org/rust-by-example/flow_control/match/destructuring/destructure_slice.html>
