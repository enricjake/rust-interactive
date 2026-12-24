# Error Decoder — the compiler errors you will actually hit

Every snippet below was compiled with `rustc 1.98.0 --edition 2024` and the
quoted first error line is real output, not paraphrase. Read a full error
top-to-bottom before fixing anything: the first `error[Exxxx]` line, the
labelled span, then the `help:` note. (`rustc --explain E0382` prints the
long-form explanation for any code.)

Use with [`ERROR-JOURNAL.md`](ERROR-JOURNAL.md): after you fix an error the
hard way, log it — that log is your personal error decoder.

---

## E0382 — borrow/use of moved value

```text
error[E0382]: borrow of moved value: `s`
  |               -                           -             ^ value borrowed here after move
  |               |                           |
  |               |                           value moved here
  |               move occurs because `s` has type `String`, which does not implement the `Copy` trait
help: consider cloning the value if the performance cost is acceptable
```

**Minimal case:** `let t = s; println!("{s}");` where `s: String`.

**Why Rust rejects it:** assignment *transferred* ownership (move). The old
binding is uninitialized; using it would be use-after-free. `Copy` types
(`i32`, `&T`, tuples of `Copy`) are copied instead — `String` is not `Copy`.

**Canonical fix:** borrow instead of move (`let t = &s;`), move the *last*
use to the end, or `.clone()` when you genuinely need two owners.
Reorder code so the moved value's old owner never reads it again.

**Taught on:** Day 04 (ownership), Day 05 (borrowing as the alternative).

## E0502 — cannot borrow as mutable and immutable at once

```text
error[E0502]: cannot borrow `s` as immutable because it is also borrowed as mutable
  |                                               ------        ^^             - mutable borrow later used here
  |                                               |             immutable borrow occurs here
  |                                               mutable borrow occurs here
```

**Why Rust rejects it:** aliasing rules: any number of `&s`, *or* one
`&mut s`, never both while both are live (Day 05). The `&mut` is "later used
here", so its lifetime extends across the immutable borrow — NLL cannot end
it early.

**Canonical fix:** end the mutable borrow (scope it in a block or finish
using it), restructure so one borrow completes before the other starts, or
collect what you need into owned values first. `split_at_mut` (Day 06/11)
is the sanctioned escape hatch for disjoint mutable borrows of one slice.

**Taught on:** Day 05 (borrowing rules), Day 06 (slices), Day 27–28 (why
this structure also prevents data races).

## E0597 — borrowed value does not live long enough

```text
error[E0597]: `b` does not live long enough
  |                         -                       ^^  -            - borrow later used here
  |                         |                       |   |
  |                         |                       |   `b` dropped here while still borrowed
  |                         |
  |                         borrowed value does not live long enough
```

**Minimal case:** `let a; { let b = String::from("hi"); a = &b; } use(a)`.

**Why Rust rejects it:** `b` is dropped at the end of its block, but the
borrow `a` is used after that point. Dangling reference — the exact bug
lifetimes exist to prevent.

**Canonical fix:** extend `b`'s scope so it outlives every use of `a`, or
return/clone the owned value (`a = b`) instead of a reference. In function
signatures the sibling error is E0106 (missing lifetime specifier): elision
could not infer which input the output borrows from — name the lifetime
explicitly (`fn longest<'a>(x: &'a str, y: &'a str) -> &'a str`).

**Taught on:** Day 06 (slice lifetimes), Day 14 (lifetime elision/rules),
Day 16 (HRTB, variance).

## E0596 — cannot borrow as mutable, not declared mutable

```text
error[E0596]: cannot borrow `s` as mutable, as it is not declared as mutable
  |                                           ^^^^^^ cannot borrow as mutable
help: consider changing this to be mutable
  |               +++  (on `let s` → `let mut s`)
```

**Why Rust rejects it:** mutation is opt-in at the binding. `let m = &mut s`
requires `s` itself to be `mut` — a `&mut` cannot smuggle mutability past
an immutable owner. (The inverse, E0384 "cannot assign twice to immutable
variable", is the same idea for assignment.)

**Canonical fix:** thread `mut` through *every* layer that needs it:
binding (`let mut s`), function parameter (`mut` in `fn(&mut self)`
signatures vs `&mut self` receivers), and interior-mutability types
(`RefCell`, `Mutex`) when the `mut` genuinely cannot reach the binding —
Days 26/28. If everything needs `mut`, prefer `&mut` parameters over
owned `mut` values where the API allows it.

**Taught on:** Day 02 (mutability), Day 05 (`&mut`), Day 15 (`self` receivers).

## E0277 — trait bound not satisfied (`Send` is the classic case)

```text
error[E0277]: `Rc<{integer}>` cannot be sent between threads safely
  |                                                          --------- ^^^^^^^^^^ `Rc<{integer}>` cannot be sent between threads safely
  = help: the trait `Send` is not implemented for `Rc<{integer}>`
note: required by a bound in `need_send`
  |                                  ^^^^ required by this bound in `need_send`
```

**Why Rust rejects it:** some API requires `T: Send` (e.g. `thread::spawn`,
futures crossing `.await` points on multi-thread runtimes) and your type
doesn't qualify. `Rc<T>` is `!Send`/`!Sync` by design: its refcount is not
atomic, so two threads could race the count. `Cell`/`RefCell` are likewise
`!Sync`.

**Canonical fix:** match the pointer to the threading model — `Arc<T>`
instead of `Rc<T>` (Day 28), `Mutex<T>` instead of `RefCell<T>` across
threads. If the bound is `Sync` and you get E0277 for `&T`, the pointee
type is the problem, not the reference. Only implement `unsafe impl Send`
by hand when you can state the safety argument in a comment (Day 32).

**Taught on:** Day 27 (threads), Day 28 (`Arc`/`Mutex`), Day 35–36 (`Send`
futures across `.await`).

## `Send` / `Sync` confusion (the vocabulary behind E0277)

- **`Send`:** a value can be *moved* to another thread. (`String`, `i32`,
  `Arc<T: Send+Sync>` are `Send`; `Rc<T>`, `RefCell<T>` are not.)
- **`Sync`:** a value can be *shared by reference* across threads
  (`&T` is `Send` iff `T` is `Sync`).
- Futures are `Send` when everything held across an `.await` point is
  `Send` — holding `Rc` or `RefCell` across `.await` is the #1 async
  E0277 in the wild (Day 36).
- Fix order: (1) swap `Rc`→`Arc`, `RefCell`→`Mutex`; (2) scope the
  `!Send` value so it never crosses a thread/`await` boundary; (3) only
  then consider `unsafe impl Send` with a written justification.

**Taught on:** Day 28 (shared state), Day 36 (async internals), Day 37
(supervision/shutdown types).

## `Pin` confusion (why your future "cannot be unpinned")

```text
error[E0277]: `dyn Future<Output = ()> + Send` cannot be unpinned
    |                           ^^^^^^^ the trait `Unpin` is not implemented for `dyn Future<Output = ()> + Send`
    = note: consider using the `pin!` macro
            consider using `Box::pin` if you need to access the pinned value outside of the current scope
```

**Why it happens:** `Pin<P>` promises the pointee will not move while
pinned (futures may hold references to their own fields across `.await`).
`Pin::get_mut()` needs `T: Unpin` because handing out `&mut T` would let
callers move the value. `dyn Future` is not `Unpin`, so `get_mut` refuses.

**Canonical fix:** don't fight it — drive the pinned value instead of
mutating through it: `Box::pin(fut).await`, `pin!(fut)` on the stack,
`fut.as_mut().poll(cx)`. Reach for `get_mut`/`get_unchecked_mut` only when
you own the type, it is `Unpin` (or you can prove structural pinning =
Day 36), and the safety comment carries the argument.

**Taught on:** Day 36 (`Future`/`Pin`/`Poll`), Day 37 (shutdown patterns).
