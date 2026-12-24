# Cheat Sheet — one page

Print this. Every line links to the day that teaches it properly.
Canonical errors: [`ERROR-DECODER.md`](ERROR-DECODER.md).

## Ownership & borrowing

- One owner per value; assignment *moves* non-`Copy` types (E0382) — [Day 04](../day-04-ownership/) · [Day 05](../day-05-references-borrowing/)
- `&T`: many readers · `&mut T`: one writer, no readers (E0502) — [Day 05](../day-05-references-borrowing/)
- `mut` lives on the *binding* and every layer taking `&mut`/`&mut self` (E0596) — [Day 02](../day-02-variables-types/) · [Day 15](../day-15-idiomatic-traits/)
- Slices borrow without copying: `&str`, `&[T]`; return `&[T]`, accept `&[T]` — [Day 06](../day-06-slices-evaluation/) · [Day 11](../day-11-collections-algorithms/)
- Lifetimes name *which* input an output borrows from; elision covers 0/1-input cases (E0597/E0106) — [Day 14](../day-14-generics-traits-lifetimes/) · [Day 16](../day-16-advanced-generics-lifetimes/)

## Trait selection

| Need | Trait / shape | Day |
|---|---|---|
| Print a type | `Display` (`{}`) vs `Debug` (`{:?}`) | [Day 15](../day-15-idiomatic-traits/) |
| Parse from text | `FromStr` (`"x".parse::<T>()`) | [Day 15](../day-15-idiomatic-traits/) |
| Infallible conversion | `From`/`Into` — cannot fail, ever | [Day 15](../day-15-idiomatic-traits/) |
| Fallible conversion | `TryFrom` (`type Error = …`) | [Day 15](../day-15-idiomatic-traits/) |
| Borrow as a view | `AsRef`/`Borrow` (accept `&str`, pass `String`) | [Day 15](../day-15-idiomatic-traits/) |
| Behaviour on many types | trait + generics, or `dyn Trait` for erasure | [Day 14](../day-14-generics-traits-lifetimes/) · [Day 29](../day-29-oop-features/) |
| Per-type associated output | associated types; GATs for lifetime-varying output | [Day 16](../day-16-advanced-generics-lifetimes/) |
| Shared state across threads | `Arc<T>` + `Mutex<T>` (never `Rc`/`RefCell`: `!Send`/`!Sync`, E0277) | [Day 28](../day-28-shared-state/) |

## Error-handling decision tree

```text
Can this fail in normal operation?
├─ No  → value/Option; panic! only for programmer-impossible states … Day 12
└─ Yes → Result<_, E> with `?`
         ├─ Library/API boundary → typed error enum (thiserror) … Day 13, Day 46
         ├─ Binary/app boundary  → anyhow Context, one main … Day 13
         └─ Inside tests         → unwrap/expect are fine
```

- `Option` = absence · `Result` = failure with a reason — matching on the
  wrong one is most "it doesn't compile" bugs — [Day 12](../day-12-error-handling/)
- No `unwrap()` in non-test code. ever. — repo rule, [CONTRIBUTING.md](../CONTRIBUTING.md)

## Async vocabulary

| Term | Meaning in one line | Day |
|---|---|---|
| `Future` / `poll` | State machine; `poll` → `Ready(v)` or `Pending` | [Day 36](../day-36-async-internals/) |
| `Pin` | "Won't move again" promise; futures may borrow their own fields | [Day 36](../day-36-async-internals/) |
| `Waker` | Callback handle: "call me again, I'm ready to poll" | [Day 36](../day-36-async-internals/) |
| `Send` future | All state held across `.await` is `Send` — no `Rc`/`RefCell` across awaits (E0277) | [Day 36](../day-36-async-internals/) |
| `join!` | Concurrent, tuple order = declaration order | [Day 35](../day-35-async-tokio/) |
| `JoinSet` | Spawn many, harvest in *completion* order | [Day 35](../day-35-async-tokio/) |
| `mpsc` / `watch` | Message queue / latest-value broadcast (shutdown flags) | [Day 37](../day-37-async-patterns/) |
| cancellation safety | Dropping a future mid-`.await` loses that operation's progress | [Day 37](../day-37-async-patterns/) |
| `tracing` span | Named context with fields; events inside inherit them; `EnvFilter` per target | [Day 38](../day-38-tracing-observability/) |

## Quality gate (every day, no exceptions)

```sh
cargo fmt --check --manifest-path <day>/Cargo.toml
cargo clippy --all-targets --manifest-path <day>/Cargo.toml -- -D warnings
cargo test --manifest-path <day>/Cargo.toml   # Day 25: add --workspace
```
