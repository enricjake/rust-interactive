# Rust Quizzes — one section per day

Answer from memory *before* running code (see `STUDY-GUIDE.md` Daily Loop step 7).
Answer key is at the bottom. Aim for ≥ 2/3 per day.

Days 19/20 (minigrep), 33/34 (web server), and 41/42 (Capstone 1) share one quiz
each because each pair is a single two-part project. Day 39 is an optional appendix
quiz (FFI/WASM survey, off the required path). Checkpoint quizzes A/B/C follow Day 38's
material and consolidate Days 04–16, 27–30, and 35–38 respectively.

---

# Rust Quiz: Day 01 - Hello World

1. What is the standard way to print "Hello, world!" to the console in Rust?
   a) `print("Hello, world!");`
   b) `println!("Hello, world!");`
   c) `std::out.println("Hello, world!");`
   d) `echo "Hello, world!";`

2. Which file extension is used for Rust source files?
   a) `.r`
   b) `.rs`
   c) `.rust`
   d) `.rts`

3. What is the entry point of a Rust program?
   a) `main()` function
   b) `start()` function
   c) `run()` function
   d) `init()` function

---

# Rust Quiz: Day 02 - Variables and Scalar Types

1. In Rust, how do you make a variable mutable?
   a) `variable: mut i32 = 5;`
   b) `mut variable: i32 = 5;`
   c) `let mut variable = 5;`
   d) `let variable mut = 5;`

2. What does shadowing (`let x = 5; let x = x + 1;`) allow that `mut` does not?
   a) Nothing — they are identical.
   b) Changing the value without `mut`.
   c) Rebinding with a *different type*.
   d) Sharing across threads.

3. What is the default integer type when you write `let x = 5;`?
   a) `i8`
   b) `i32`
   c) `i64`
   d) `isize`

---

# Rust Quiz: Day 03 - Functions and Control Flow

1. In Rust, `loop { ... }` differs from `while` mainly because:
   a) `loop` cannot be stopped.
   b) `loop` runs until `break` (which can return a value: `break 42`).
   c) `loop` only works on iterators.
   d) `loop` is a macro.

2. What does this function return? `fn f() -> i32 { 1 + 2 }` (no semicolon)
   a) Nothing — it needs `return`.
   b) `3`, because the final expression without `;` is the return value.
   c) It fails to compile without `return`.
   d) `()`.

3. Which expression produces the numbers 1 through 3?
   a) `for i in 1..3`
   b) `for i in 1..=3`
   c) `for i in [1, 3]`
   d) `for i in 1..3+1`

---

# Rust Quiz: Day 04 - Ownership

1. Which of the following is NOT a rule of ownership in Rust?
   a) Each value in Rust has a variable that's called its owner.
   b) There can only be one owner at a time.
   c) When the owner goes out of scope, the value will be dropped.
   d) Variables can have multiple owners to increase performance.

2. What happens if you try to assign a `String` variable to another variable without cloning it?
   a) It creates a shallow copy, and both variables can be used.
   b) It moves ownership to the new variable, and the old one is no longer valid.
   c) It crashes the program at runtime.
   d) It creates a deep copy automatically.

3. What does "move" mean in the context of Rust ownership?
   a) Moving a file on the disk.
   b) Transferring ownership of a value from one variable to another.
   c) Changing the value of a variable.
   d) Resizing a collection.

**Free-response 4.** A function `consume(s: String) -> String` returns `s`; the caller then prints its original variable. Name the error code, explain in one sentence why it fires, and give two different fixes.

---

# Rust Quiz: Day 05 - References and Borrowing

1. What is a reference in Rust?
   a) A copy of the value.
   b) A pointer to a value without taking ownership.
   c) A way to delete a value from memory.
   d) A global variable.

2. What is the difference between `&T` and `&mut T`?
   a) `&T` is immutable, `&mut T` is mutable.
   b) `&T` is mutable, `&mut T` is immutable.
   c) Both are the same.
   d) `&mut T` is only for integers.

3. Can you have multiple mutable references to the same data at the same time?
   a) Yes, anytime.
   b) No, Rust's borrow checker prevents this to avoid data races.
   c) Only if they are in different scopes.
   d) Only if they are integers.

**Free-response 5.** Two `&mut` borrows in sequence compile, but interleaved they fail with E0502. State the exact condition (in terms of *last use*) that distinguishes the two cases.

---

# Rust Quiz: Day 06 - Slices

1. What is a slice in Rust?
   a) A fixed-size array that owns its data.
   b) A reference to a contiguous sequence of elements in a collection.
   c) A type of integer that represents fractions.
   d) A mutable reference to a string.

2. How do you create a string slice from a `String`?
   a) `string.slice(0, 5)`
   b) `&string[0..5]`
   c) `string[0..5]`
   d) `&(string as &str)`

3. What is the difference between a `String` and a `&str`?
   a) `String` is immutable, `&str` is mutable.
   b) `String` owns its data, `&str` is a borrowed string slice.
   c) `String` is for numbers, `&str` is for text.
   d) There is no difference; they are interchangeable.

**Free-response 6.** Write `first_word` returning `&str` from `&str` input, and explain why returning an owned `String` instead would change the function's contract (cost + caller obligations).

---

# Rust Quiz: Day 07 - Structs and Methods

1. How do you define a struct in Rust?
   a) `function MyStruct { ... }`
   b) `struct MyStruct { ... }`
   c) `class MyStruct { ... }`
   d) `type MyStruct { ... }`

2. Methods (with `self`) are defined in:
   a) A `methods` block.
   b) An `impl` block.
   c) The `main` function.
   d) A `trait` block only.

3. What is a tuple struct?
   a) A struct with named fields that is passed as a tuple.
   b) A struct with positional fields but no field names.
   c) A struct that can only contain tuple values.
   d) A struct used for creating tuples.

---

# Rust Quiz: Day 08 - Enums and Pattern Matching

1. How do you define an enum in Rust with variants?
   a) `enum MyEnum = { Variant1, Variant2 };`
   b) `enum MyEnum { Variant1, Variant2 }`
   c) `enum MyEnum(Variant1, Variant2)`
   d) `enum MyEnum: Variant1 | Variant2`

2. What is the purpose of `match` in Rust?
   a) To compare two values for equality.
   b) To iterate over a collection.
   c) To perform pattern matching and handle different cases exhaustively.
   d) To create a new variable.

3. What makes `match` expressions exhaustive?
   a) They must handle all possible values or use a `_` catch-all pattern.
   b) They must run for at least 10 seconds.
   c) They must return a boolean.
   d) They must use only string patterns.

---

# Rust Quiz: Day 09 - Modules

1. `mod warehouse;` in `main.rs` means:
   a) Import an external crate named warehouse.
   b) Load the module from `src/warehouse.rs` (or `src/warehouse/mod.rs`).
   c) Declare a public struct.
   d) Start a test module.

2. By default, items in a module are:
   a) Public.
   b) Private to the module (use `pub` to expose).
   c) Global.
   d) Deprecated.

3. Which path refers to an item from the crate root?
   a) `super::item`
   b) `self::item`
   c) `crate::item`
   d) `root::item`

---

# Rust Quiz: Day 10 - Collections

1. Which type in Rust is used to store a growable list of values of the same type?
   a) `Array`
   b) `Tuple`
   c) `Vector` (`Vec<T>`)
   d) `List`

2. How do you create a new empty `HashMap` in Rust?
   a) `HashMap()`
   b) `HashMap::new()`
   c) `new HashMap()`
   d) `hashmap!`

3. What method is used to add a key-value pair to a `HashMap`?
   a) `push(key, value)`
   b) `insert(key, value)`
   c) `add(key, value)`
   d) `set(key, value)`

---

# Rust Quiz: Day 11 - Collections & Slice Algorithms

1. Which collection gives O(1) push/pop at **both** ends?
   a) `Vec`
   b) `VecDeque`
   c) `BinaryHeap`
   d) `BTreeMap`

2. Which map keeps its keys sorted?
   a) `HashMap`
   b) `HashSet`
   c) `BTreeMap`
   d) `VecDeque`

3. `BinaryHeap` is by default a:
   a) Min-heap.
   b) Max-heap; wrap values in `Reverse` for a min-heap.
   c) Sorted vector.
   d) Ring buffer.

---

# Rust Quiz: Day 12 - Error Handling

1. `panic!` is for:
   a) Recoverable errors you expect callers to handle.
   b) Unrecoverable errors — the program cannot continue meaningfully.
   c) Printing warnings.
   d) Returning `None`.

2. The `?` operator:
   a) Unwraps and panics on `Err`.
   b) Returns the `Err` early from the function (with `From` conversion) or unwraps `Ok`.
   c) Only works on `Option`.
   d) Catches panics.

3. `Result<T, E>` vs `Option<T>`:
   a) They are interchangeable.
   b) `Result` carries error info (`Err(E)`); `Option` only signals absence (`None`).
   c) `Option` carries error info.
   d) `Result` is only for I/O.

---

# Rust Quiz: Day 13 - Error Engineering

1. Which split is idiomatic?
   a) `thiserror` for applications, `anyhow` for libraries.
   b) `thiserror` for typed library error enums, `anyhow` for application-level context.
   c) `anyhow` for libraries, `thiserror` for applications.
   d) The two crates are interchangeable.

2. `#[from]` on an error variant:
   a) Generates a `From<Source>` impl and wires `source()`.
   b) Only implements `Display`.
   c) Implements `Default`.
   d) Derives `Clone`.

3. `anyhow::Context::context("...")`:
   a) Replaces the original error.
   b) Converts the error to a string only.
   c) Adds a message while preserving the error chain.
   d) Panics.

---

# Rust Quiz: Day 14 - Generics, Traits, Lifetimes

1. Why does `fn largest<T: PartialOrd>(list: &[T]) -> &T` need the `PartialOrd` bound?
   a) To allow indexing.
   b) Because it compares items with `>` — only ordered types support that.
   c) To allocate on the heap.
   d) It doesn't; bounds are decorative.

2. A trait with a default method body:
   a) Is illegal — all trait methods must be implemented.
   b) Lets implementors use the default or override it.
   c) Makes the trait object-safe automatically.
   d) Requires `unsafe`.

3. `fn longest<'a>(x: &'a str, y: &'a str) -> &'a str` — the `'a` means:
   a) The inputs must be `'static`.
   b) The returned reference lives no longer than the shorter-lived input.
   c) The strings are copied.
   d) The function is generic over lifetimes of any length independently.

**Free-response 14.** Write the `longest` signature with explicit lifetimes, then state the elision rule that lets you omit them when there is exactly one input lifetime.

---

# Rust Quiz: Day 15 - Idiomatic Trait Implementations

1. You implement `From<Celsius> for Fahrenheit`. What do you get for free?
   a) Only `From`.
   b) `Into<Fahrenheit> for Celsius`, via the blanket impl.
   c) `TryFrom` in both directions.
   d) Nothing — `Into` must be written separately.

2. `HashMap<String, V>` can be queried with `&str` because `String: Borrow<str>`.
   What must stay consistent for lookups to work?
   a) `Hash` and `Eq` must agree between `String` and `str`.
   b) `Clone` must be implemented.
   c) `Display` must match.
   d) `Default` must be the empty string.

3. How do you overload `+` for a `Point` type?
   a) `#[derive(Add)]`.
   b) `impl Add for Point { type Output = Point; fn add(self, rhs: Point) -> Point { ... } }`.
   c) Define an inherent `fn add(&self, other: &Point)`.
   d) Rust does not allow operator overloading.

**Free-response 15.** Give a concrete case for `TryFrom` over `From` (fallible conversion) and name where the error type lives.

---

# Rust Quiz: Day 16 - Advanced Generics, Lifetimes & Type-Level Rust

1. `for<'a> fn(&'a str) -> &'a str` means the function:
   a) Accepts exactly one specific lifetime.
   b) Works for any lifetime the caller chooses (higher-ranked bound).
   c) Only accepts `'static` references.
   d) Cannot take references.

2. A GAT such as `type Item<'a> where Self: 'a;` lets a trait:
   a) Use const generics.
   b) Be object-safe automatically.
   c) Return items that borrow from `&self` (a lending iterator).
   d) Accept variadic arguments.

3. `PhantomData<T>` is used to:
   a) Store a `T` inline.
   b) Tell the compiler the type logically owns/uses `T` without storing one
      (affects variance, drop check, and auto traits).
   c) Heap-allocate a `T`.
   d) Force `Send`.

**Free-response 16.** In one or two sentences: what problem does a GAT solve that an associated type cannot, using a lending-iterator example?

---

# Rust Quiz: Day 17 - Testing

1. Unit tests in the same file are conventionally placed in:
   a) `mod tests` gated with `#[cfg(test)]`.
   b) A separate `tests/` dir only.
   c) `fn main`.
   d) Doc comments only.

2. `#[should_panic]` means:
   a) The test is ignored.
   b) The test passes only if the code panics.
   c) The test never fails.
   d) The test runs in release mode.

3. To see `println!` output from passing tests, run:
   a) `cargo test -- --nocapture`
   b) `cargo test --quiet`
   c) `cargo run --test`
   d) `cargo test --no-run`

---

# Rust Quiz: Day 18 - Testing in Depth

1. Integration tests in `tests/` can access:
   a) Private items.
   b) Only the crate's public API, as an external crate would.
   c) Every module, including private ones.
   d) Nothing from the crate.

2. `#[ignore]` on a test means it is:
   a) Run twice.
   b) Skipped by default; run it with `-- --ignored`.
   c) Always failing.
   d) Only run in doc tests.

3. `proptest` vs `criterion`:
   a) Both benchmark performance.
   b) `proptest` generates inputs to find invariant failures; `criterion` measures performance.
   c) `proptest` measures performance; `criterion` generates inputs.
   d) Both only run doc tests.

---

# Rust Quiz: Day 19/20 - minigrep

1. Why does `Config::build` take `impl Iterator<Item = String>` instead of `env::args()` directly?
   a) Performance — iterators are faster.
   b) Testability — tests can pass any `Vec<String>.into_iter()` without real CLI args.
   c) It is required by the borrow checker.
   d) No reason; they are identical.

2. Where should the `IGNORE_CASE` env-var check live for testability?
   a) Deep inside `search()`.
   b) In `Config::build` / `main`, so `search` stays a pure function of `(query, contents)`.
   c) In the test module.
   d) Nowhere — env vars can't be read.

3. `main() -> Result<(), Box<dyn Error>>` lets you:
   a) Use `?` in `main` and have Rust print errors via `Debug`.
   b) Ignore all errors.
   c) Return any type.
   d) Avoid importing `std::fs`.

---

# Rust Quiz: Day 21 - Files, Paths, I/O & Log Parsing

1. `Path` and `PathBuf` are analogous to:
   a) `PathBuf` / `String`.
   b) `str` / `String`.
   c) `File` / `TcpStream`.
   d) `OsStr` / `CStr`.

2. `std::fs::read_dir` yields items of type:
   a) `PathBuf`.
   b) `Result<DirEntry, std::io::Error>`.
   c) `String`.
   d) `File`.

3. The crash-safe way to replace a file is:
   a) Open it and overwrite in place.
   b) Truncate it, then write.
   c) Write a temp file in the same directory, then rename it over the target.
   d) Append the new contents.

---

# Rust Quiz: Day 22 - Closures and Iterators

1. A closure that mutates captured state implements:
   a) `Fn`
   b) `FnMut`
   c) `FnOnce`
   d) None — closures can't mutate captures.

2. Iterator adaptors like `map`/`filter` are:
   a) Eager — they run immediately.
   b) Lazy — nothing runs until a consumer like `collect`/`sum` is called.
   c) Only for vectors.
   d) Macros.

3. `move` closures are required when:
   a) The closure is passed to a new thread (`thread::spawn` needs `'static` ownership).
   b) The closure is small.
   c) The closure returns `()`.
   d) Never.

---

# Rust Quiz: Day 23 - Cargo and Crates.io

1. `Cargo.lock` should be committed for:
   a) Libraries, so users get identical deps.
   b) Binaries/applications, for reproducible builds (libraries generally omit it).
   c) Never.
   d) Only for workspaces.

2. Semantic versioning `1.2.3` means:
   a) major.minor.patch — breaking.features.fixes.
   b) year.month.day.
   c) Random numbers.
   d) major.patch.minor.

3. `[profile.release]` with `opt-level`, `lto`, `codegen-units = 1` trades:
   a) Slower builds for a faster/smaller binary.
   b) Nothing.
   c) Correctness for speed.
   d) Binary size for compile speed only.

---

# Rust Quiz: Day 24 - Macros

1. In `macro_rules!`, the pattern `$( $x:expr ),*` matches:
   a) Exactly one expression.
   b) Zero or more comma-separated expressions.
   c) An optional expression.
   d) Expressions without commas.

2. Which fragment specifier matches `1 + 2`?
   a) `ident`
   b) `ty`
   c) `expr`
   d) `pat`

3. A procedural macro crate must:
   a) Set `proc-macro = true` in `Cargo.toml` and may only export macro functions.
   b) Be a normal library crate.
   c) Be a binary crate.
   d) Be a `build.rs` script.

---

# Rust Quiz: Day 25 - Workspaces, Features & Build Scripts

1. `[workspace.dependencies]` plus `dep = { workspace = true }`:
   a) Duplicates the version in every crate.
   b) Declares the dependency once and inherits it in members.
   c) Disables the dependency.
   d) Publishes the dependency.

2. `build.rs` prints `cargo:rustc-env=KEY=VALUE`. How do you read `KEY`?
   a) `std::env::var("KEY")` at runtime.
   b) `env!("KEY")` at compile time.
   c) `option_env!("KEY")` only.
   d) `include_str!("KEY")`.

3. Cargo features should be:
   a) Additive: enabling one must not disable another.
   b) Mutually exclusive.
   c) Nightly-only.
   d) Enabled by default always.

---

# Rust Quiz: Day 26 - Smart Pointers

1. `Box<T>` is primarily for:
   a) Shared ownership across threads.
   b) Single ownership of heap data (e.g., recursive types with known indirection).
   c) Interior mutability.
   d) Reference counting.

2. `Rc<T>` vs `Arc<T>`:
   a) Identical.
   b) `Rc` is single-threaded (non-atomic count); `Arc` is thread-safe (atomic count).
   c) `Arc` is single-threaded.
   d) `Rc` allows mutation.

3. `RefCell<T>` moves borrow checking to:
   a) Compile time.
   b) Runtime (panics on violated rules instead of compile errors).
   c) Link time.
   d) Nowhere — it removes all checks.

---

# Rust Quiz: Day 27 - Threads and Channels

1. `thread::spawn` closures need `move` + `'static` because:
   a) Style preference.
   b) The thread may outlive the spawning scope, so it must own what it uses.
   c) Channels require it.
   d) `join` requires it.

2. `mpsc` stands for:
   a) Multi-producer, single-consumer.
   b) Multi-process single core.
   c) Managed pointer sync channel.
   d) Mutex-protected single channel.

3. Forgetting `join()` on a handle means:
   a) Compile error.
   b) Main may exit before the thread finishes (detached-like behavior).
   c) Deadlock.
   d) Nothing — joins are automatic.

**Free-response 27.** When does `thread::scope` compile where `thread::spawn` cannot? Give the lifetime relationship involved.

---

# Rust Quiz: Day 28 - Shared State

1. `Arc<Mutex<T>>` gives you:
   a) Shared ownership + interior mutability safe across threads.
   b) A faster `Rc`.
   c) Lock-free reads.
   d) Compile-time data-race proofs without runtime cost.

2. `Send` vs `Sync`:
   a) Same thing.
   b) `Send` = safe to move to another thread; `Sync` = safe to share (`&T`) across threads.
   c) `Sync` = safe to move; `Send` = safe to share.
   d) Only for channels.

3. Atomics (`AtomicUsize`) vs `Mutex<usize>` for a counter:
   a) Atomics are lock-free and cheaper for simple ops; `Mutex` is general-purpose.
   b) `Mutex` is always faster.
   c) Atomics can hold any type.
   d) No difference.

**Free-response 28.** `Arc<Mutex<T>>` is shared across threads. The lock returns `Err` on poisoning. What does poisoning mean, and what is the non-test handling?

---

# Rust Quiz: Day 29 - OOP Features

1. Rust's encapsulation is achieved with:
   a) Classes and inheritance.
   b) Modules + privacy (`pub` boundary) — fields private by default.
   c) Getters generated automatically.
   d) `friend` declarations.

2. `dyn Draw` trait objects use:
   a) Static dispatch (monomorphization).
   b) Dynamic dispatch (vtable) — flexible, small runtime cost.
   c) Macros.
   d) Inheritance.

3. Rust has no inheritance; code reuse comes from:
   a) Copy-paste.
   b) Traits + generics + composition.
   c) `extends` keyword.
   d) Virtual base classes.

---

# Rust Quiz: Day 30 - Patterns

1. `let-else` (`let Some(x) = opt else { return; };`) is useful because:
   a) It loops until the pattern matches.
   b) It diverges on mismatch, so `x` is usable afterwards without nesting.
   c) It catches panics.
   d) It works only on integers.

2. A match guard (`Some(x) if x > 0 => ...`) is:
   a) An extra `if` condition evaluated when the pattern matches.
   b) A type ascription.
   c) A lifetime bound.
   d) A macro.

3. The `@` binding (`n @ 1..=5`) lets you:
   a) Ignore a value.
   b) Test a range *and* bind the matched value to `n`.
   c) Mutate the value.
   d) Move out of a borrow.

---

# Rust Quiz: Day 31 - Modern std & Edition 2024

1. `OnceLock` vs `LazyLock`:
   a) `OnceLock` stores its initializer in the `static`.
   b) `LazyLock` keeps the initializer with the static; `OnceLock` needs `get_or_init` at each use site.
   c) They are identical.
   d) `LazyLock` only works on threads.

2. In `let Some(x) = option else { ... };`, the `else` block must:
   a) Evaluate to a value.
   b) Diverge (`return`, `break`, `continue`, or `panic!`).
   c) Be empty.
   d) Return an `Option`.

3. `#[expect(dead_code)]`:
   a) Behaves exactly like `#[allow(dead_code)]`.
   b) Warns if the lint does **not** fire (`unfulfilled_lint_expectations`).
   c) Denies every lint.
   d) Only affects docs.

---

# Rust Quiz: Day 32 - Advanced / Unsafe

1. Every `unsafe` block must uphold:
   a) Nothing — the compiler checks everything anyway.
   b) A documented safety invariant (the `// SAFETY:` contract the programmer verifies).
   c) A test with 100% coverage.
   d) A nightly toolchain.

2. Dereferencing a raw pointer (`*const T` / `*mut T`):
   a) Is always safe.
   b) Requires `unsafe` because validity/alignment/aliasing can't be proven by the compiler.
   c) Is forbidden entirely.
   d) Works only in `const` contexts.

3. The never type `!` means:
   a) A boolean negation operator.
   b) A computation that never returns (e.g., `panic!`, infinite `loop {}`).
   c) A null pointer.
   d) An empty struct.

---

# Rust Quiz: Day 33/34 - Web Server

1. Why is the Day 33 `/sleep` route a problem?
   a) It sleeps too little.
   b) The single thread blocks — all other connections wait.
   c) It uses too much memory.
   d) HTTP forbids sleeping.

2. The Day 34 `ThreadPool` improves this by:
   a) Making each request faster.
   b) Handling connections concurrently on N workers fed by a job queue.
   c) Caching responses.
   d) Using async I/O.

3. Jobs are `Box<dyn FnOnce() + Send + 'static>` because the pool:
   a) Likes verbose types.
   b) Sends owned, one-shot closures across threads (`Send + 'static`) of unknown size (`dyn`, boxed).
   c) Needs copyable jobs.
   d) Requires async jobs.

---

# Rust Quiz: Day 35 - Async

1. An `async fn` returns:
   a) The value directly.
   b) A future — a lazy state machine that does nothing until `.await`ed/polled by a runtime.
   c) A thread handle.
   d) A callback.

2. `tokio::spawn` vs `thread::spawn`:
   a) Identical cost.
   b) `tokio::spawn` schedules a cheap task on the async runtime; blocking calls inside can starve the executor (use `spawn_blocking`).
   c) `tokio::spawn` creates an OS thread per task.
   d) `thread::spawn` runs futures.

3. `tokio::time::timeout(dur, fut)`:
   a) Retries the future.
   b) Returns `Err(Elapsed)` if the future isn't ready in time.
   c) Sleeps for `dur`.
   d) Cancels the runtime.

**Free-response 35.** `tokio::join!` vs spawning into a `JoinSet`: what ordering guarantee does each give, and when do you pick the `JoinSet`?

---

# Rust Quiz: Day 36 - Async Internals

1. A `Future::poll` returning `Poll::Pending` means:
   a) The future is complete.
   b) The future is not done and will wake the task through the `Waker`.
   c) The future panicked.
   d) The future was cancelled.

2. `Pin<&mut T>` guarantees that:
   a) `T` can be moved freely.
   b) The pointee will not move before it is dropped (unless `T: Unpin`).
   c) `T` is heap-allocated.
   d) `T` is `Send`.

3. `async fn` in a trait is not dyn-compatible because:
   a) `async fn` cannot return a value.
   b) Each implementation returns a different anonymous future type; box it for `dyn`.
   c) Traits cannot have methods.
   d) Futures have no lifetimes.

**Free-response 36.** Explain `Pin` in one paragraph: name the bug it prevents, and why moving a polled future breaks the executor's contract.

---

# Rust Quiz: Day 37 - Async Patterns

1. A bounded `mpsc` channel provides:
   a) No limits.
   b) Backpressure: `send` waits when the buffer is full.
   c) Broadcast delivery.
   d) Disk persistence.

2. A `watch` channel:
   a) Queues every value.
   b) Stores only the latest value — ideal for shutdown or config fan-out.
   c) Is a one-shot channel.
   d) Writes to disk.

3. CPU-heavy work inside an async task should use:
   a) More `.await` points.
   b) `tokio::task::spawn_blocking` (or a dedicated thread pool).
   c) A longer timeout.
   d) `select!`.

**Free-response 37.** Sketch graceful shutdown with a `watch` channel: who flips the flag, what workers observe, and what guarantees in-flight work finishes?

---

# Rust Quiz: Day 38 - Observability with tracing

1. Span vs event:
   a) An event is contextual; a span is a point in time.
   b) A span is a contextual unit of work with fields; an event is a point-in-time record inside spans.
   c) They are identical.
   d) Spans only exist in JSON output.

2. `#[instrument]`:
   a) Benchmarks the function.
   b) Creates a span named after the function and records its arguments.
   c) Filters logs.
   d) Serializes the return value.

3. `EnvFilter`:
   a) Filters at compile time.
   b) Filters at runtime by target and level (for example via `RUST_LOG`).
   c) Only enables JSON.
   d) Only controls colors.

**Free-response 38.** A span field vs an event field: which goes where for `request_id` on a per-request span, and write an `EnvFilter` directive tracing only your crate at `debug`.

---

# Rust Quiz: Day 39 - FFI and WASM (Appendix — optional)

1. `extern "C"` on a function means:
   a) It is written in C.
   b) It uses the C ABI (calling convention) so other languages can call it.
   c) It runs faster.
   d) It cannot be called from Rust.

2. `CString` / `CStr` exist because:
   a) Rust strings are UTF-8 without NUL; C strings are NUL-terminated bytes.
   b) C is faster at strings.
   c) Rust has no strings.
   d) JSON requires them.

3. `#[repr(C)]` on a struct:
   a) Optimizes layout.
   b) Guarantees a predictable C-compatible field layout for FFI.
   c) Makes it `Copy`.
   d) Hides it from C.

---

# Rust Quiz: Day 40 - Serde

1. `#[derive(Serialize, Deserialize)]`:
   a) Generates impls converting the type to/from data formats (JSON, etc.).
   b) Pretty-prints with `println!`.
   c) Compresses the struct.
   d) Makes fields public.

2. `#[serde(default)]` on a field means:
   a) The field is skipped always.
   b) Missing values during deserialization fall back to `Default::default()`.
   c) The field must be present.
   d) Serialization is skipped.

3. `serde_json::from_str::<T>(s)` returns:
   a) `T` directly, panicking on error.
   b) `Result<T, serde_json::Error>` — invalid JSON or shape mismatch is `Err`.
   c) `Option<T>`.
   d) A `String`.

---

# Rust Quiz: Day 41/42 - Capstone

1. The Day 41 ADR picks manual arg parsing + line/JSON persistence to:
   a) Avoid all dependencies for the design scaffold, then add `serde_json` deliberately on Day 42.
   b) Make the code longer.
   c) Avoid testing.
   d) Support only one command.

2. Why write a `.bak` backup before saving the store?
   a) Slows down the program.
   b) Crash-safety: a failed write never loses the previous good state.
   c) Version control.
   d) It is required by JSON.

3. A good CLI exit-code convention is:
   a) Always exit 0.
   b) 0 = success, 1 = runtime error, 2 = usage error.
   c) Random codes.
   d) Negative codes.

---

# Rust Quiz: Day 43 - HTTP Services with axum

1. In axum, a body-consuming extractor such as `Json<T>` must be:
   a) The first argument.
   b) The last argument.
   c) Anywhere in the list.
   d) Only used in middleware.

2. Implementing `IntoResponse` for an error type lets you:
   a) Parse JSON automatically.
   b) Map error variants to status codes and bodies in one place.
   c) Open the listening port.
   d) Add logging.

3. `tower::ServiceExt::oneshot` is used to:
   a) Start a server.
   b) Call a router once in tests without binding a port.
   c) Trigger graceful shutdown.
   d) Configure TLS.

---

# Rust Quiz: Day 44 - Persistence with sqlx

1. `query_as::<_, Task>(...)` requires:
   a) `Task: Serialize`.
   b) `Task: FromRow`.
   c) `Task: Clone`.
   d) `Task: Copy`.

2. Dropping a `sqlx` transaction without calling `commit()`:
   a) Commits it.
   b) Rolls it back.
   c) Panics.
   d) Retries it.

3. `sqlite::memory:` with a connection pool:
   a) Shares one database across all connections automatically.
   b) Gives each connection a separate database; use `max_connections(1)` or a shared cache.
   c) Is read-only.
   d) Requires a file path.

---

# Rust Quiz: Day 45 - Production CLIs with clap

1. The testable way to parse clap arguments is:
   a) Spawn the compiled binary.
   b) `Cli::try_parse_from(["taskctl", ...])`.
   c) Read `std::env::args` directly.
   d) Run a shell command.

2. `value_parser!(u8).range(1..=5)`:
   a) Is ignored at runtime.
   b) Rejects out-of-range values at parse time (exit code 2).
   c) Clamps the value silently.
   d) Converts the value to a string.

3. The conventional CLI exit codes are:
   a) 0 = success, 1 = runtime error, 2 = usage error.
   b) 1 = success, 2 = runtime error, 3 = usage error.
   c) Always 0.
   d) 2 = success, 1 = runtime error, 0 = usage error.

---

# Rust Quiz: Day 46 - Capstone 2, Part 1: Service Design

1. Why keep `Store` separate from the HTTP handlers?
   a) It makes the binary larger.
   b) The data layer can be tested without a server and swapped independently.
   c) axum requires it.
   d) It removes the need for tests.

2. `#[arg(long, env = "TASKD_DB", default_value = "tasks.db")]` means:
   a) Only the environment variable is read.
   b) The flag, the environment variable, or the default can supply the value.
   c) The value is hard-coded.
   d) The flag is required.

3. A typed `StoreError::NotFound(id)` in the data layer:
   a) Prints a 404 automatically.
   b) Lets the HTTP layer map it to a status code and JSON body in one place.
   c) Panics.
   d) Is unnecessary.

---

# Rust Quiz: Day 47 - Capstone 2, Part 2: Production Service

1. Why keep `main.rs` thin?
   a) It compiles faster.
   b) It should only wire startup; logic in the library is testable without a process.
   c) axum forbids logic in `main`.
   d) It avoids `Result`.

2. A `tower::ServiceExt::oneshot` test:
   a) Opens a real port.
   b) Calls the router once in-process, with no socket and no sleep.
   c) Starts a background thread.
   d) Requires a database file.

3. Graceful shutdown with `axum::serve(...).with_graceful_shutdown(...)`:
   a) Kills in-flight requests immediately.
   b) Stops accepting new connections and lets in-flight requests finish.
   c) Restarts the process.
   d) Disables Ctrl-C.

---
# Checkpoint A Quiz — After Day 16 — lifetimes consolidation

**Checkpoint A1.** Without looking: a reference is assigned inside a block and used after it (E0597). Give both fixes (scope extension vs owned return) and say which you choose when the caller needs to keep the text.

**Checkpoint A2.** Write `longest` with two inputs and one output, then construct a call site where elision would be ambiguous with a third input. Why must the signature name the lifetime?

---
# Checkpoint B Quiz — After Day 30 — concurrency consolidation

**Checkpoint B1.** `Rc<RefCell<T>>` shared between threads: name *two* independent reasons it fails (Send and Sync analysis), and the one-line type change that fixes both.

**Checkpoint B2.** An `mpsc` receiver is dropped while a producer still sends. What does the producer observe, and why is that the safe outcome?

---
# Checkpoint C Quiz — After Day 38 — async consolidation

**Checkpoint C1.** A future holds `Rc<String>` across an `.await` in a multi-thread runtime. Name the error, the trait involved, and two fixes (type swap vs scope restructure).

**Checkpoint C2.** In three sentences: what `poll` returns, what `Waker` does, and why `Pin` appears in `Pin<Box<dyn Future>>` signatures you met on Days 36–37.

---
# Answer Key
Answers are hidden — expand a day to check (no peeking before you answer from memory).
<details>
<summary>Day 01 answers</summary>

- Day 01: 1-b, 2-b, 3-a

</details>
<details>
<summary>Day 02 answers</summary>

- Day 02: 1-c, 2-c, 3-b

</details>
<details>
<summary>Day 03 answers</summary>

- Day 03: 1-b, 2-b, 3-b

</details>
<details>
<summary>Day 04 answers</summary>

- Day 04: 1-d, 2-b, 3-b
- Day 04 free-response model answer: E0382 (use of moved value): `s` moved into `consume`, so the caller's binding is uninitialized. Fixes: return-and-rebind (`let s = consume(s);`) or pass `&str`/`&String` if the function doesn't need ownership.

</details>
<details>
<summary>Day 05 answers</summary>

- Day 05: 1-b, 2-a, 3-b
- Day 05 free-response model answer: Non-overlapping mutable borrows compile when each borrow's last use precedes the next borrow (NLL ends the lifetime at last use). Interleaving keeps both borrows live simultaneously, violating one-`&mut` exclusivity.

</details>
<details>
<summary>Day 06 answers</summary>

- Day 06: 1-b, 2-b, 3-b
- Day 06 free-response model answer: `fn first_word(s: &str) -> &str { s.split_whitespace().next().unwrap_or("") }` (handle empty via `unwrap_or`, no unwrap needed in prod paths returning default). Owned `String` allocates a copy per call and forces the caller to own/drop it; `&str` borrows with zero cost but ties the result's lifetime to the input.

</details>
<details>
<summary>Day 07 answers</summary>

- Day 07: 1-b, 2-b, 3-b

</details>
<details>
<summary>Day 08 answers</summary>

- Day 08: 1-b, 2-c, 3-a

</details>
<details>
<summary>Day 09 answers</summary>

- Day 09: 1-b, 2-b, 3-c

</details>
<details>
<summary>Day 10 answers</summary>

- Day 10: 1-c, 2-b, 3-b

</details>
<details>
<summary>Day 11 answers</summary>

- Day 11: 1-b, 2-c, 3-b

</details>
<details>
<summary>Day 12 answers</summary>

- Day 12: 1-b, 2-b, 3-b

</details>
<details>
<summary>Day 13 answers</summary>

- Day 13: 1-b, 2-a, 3-c

</details>
<details>
<summary>Day 14 answers</summary>

- Day 14: 1-b, 2-b, 3-b
- Day 14 free-response model answer: `fn longest<'a>(x: &'a str, y: &'a str) -> &'a str`. With one input lifetime, elision assigns it to all outputs — unambiguous, so annotation is optional.

</details>
<details>
<summary>Day 15 answers</summary>

- Day 15: 1-b, 2-a, 3-b
- Day 15 free-response model answer: E.g. `Port::try_from(70000u32) -> Result<Port, PortError>` (>65535 invalid). `From` is infallible by contract; fallible conversions need `TryFrom` with `type Error` carried on the impl.

</details>
<details>
<summary>Day 16 answers</summary>

- Day 16: 1-b, 2-c, 3-b
- Day 16 free-response model answer: An associated type (`type Item`) must be one fixed type, so an iterator cannot yield `&'a T` borrowing from `&mut self` with varying `'a`. A GAT (`type Item<'a> where Self: 'a`) parameterises the associated type by a lifetime, enabling lending iterators.

</details>
<details>
<summary>Day 17 answers</summary>

- Day 17: 1-a, 2-b, 3-a

</details>
<details>
<summary>Day 18 answers</summary>

- Day 18: 1-b, 2-b, 3-b

</details>
<details>
<summary>Day 19/20 answers</summary>

- Day 19/20: 1-b, 2-b, 3-a

</details>
<details>
<summary>Day 21 answers</summary>

- Day 21: 1-b, 2-b, 3-c

</details>
<details>
<summary>Day 22 answers</summary>

- Day 22: 1-b, 2-b, 3-a

</details>
<details>
<summary>Day 23 answers</summary>

- Day 23: 1-b, 2-a, 3-a

</details>
<details>
<summary>Day 24 answers</summary>

- Day 24: 1-b, 2-c, 3-a

</details>
<details>
<summary>Day 25 answers</summary>

- Day 25: 1-b, 2-b, 3-a

</details>
<details>
<summary>Day 26 answers</summary>

- Day 26: 1-b, 2-b, 3-b

</details>
<details>
<summary>Day 27 answers</summary>

- Day 27: 1-b, 2-a, 3-b
- Day 27 free-response model answer: `spawn` requires `'static` closures (handles must own everything long-term). `thread::scope` allows borrowing stack data because the scope guarantees joins before the borrowed data dies — the borrow's lifetime is bounded by the scope.

</details>
<details>
<summary>Day 28 answers</summary>

- Day 28: 1-a, 2-b, 3-a
- Day 28 free-response model answer: A thread panicked while holding the lock, so the data may be inconsistent. Non-test code: match on the result — propagate with `?`-style error handling or recover deliberately (`into_inner()`) with a stated reason; never bare `unwrap()` in prod code.

</details>
<details>
<summary>Day 29 answers</summary>

- Day 29: 1-b, 2-b, 3-b

</details>
<details>
<summary>Day 30 answers</summary>

- Day 30: 1-b, 2-a, 3-b

</details>
<details>
<summary>Day 31 answers</summary>

- Day 31: 1-b, 2-b, 3-b

</details>
<details>
<summary>Day 32 answers</summary>

- Day 32: 1-b, 2-b, 3-b

</details>
<details>
<summary>Day 33/34 answers</summary>

- Day 33/34: 1-b, 2-b, 3-b

</details>
<details>
<summary>Day 35 answers</summary>

- Day 35: 1-b, 2-b, 3-b
- Day 35 free-response model answer: `join!` tuple position is the declaration order regardless of completion order. `JoinSet` yields results in *completion* order, so pick it when tasks are many/dynamic or you process results as they arrive.

</details>
<details>
<summary>Day 36 answers</summary>

- Day 36: 1-b, 2-b, 3-b
- Day 36 free-response model answer: Futures can hold references to their own fields across `.await` points (self-referential). Once polled, moving the future would invalidate those internal references; `Pin` promises no movement after pinning so the `Waker`/`poll` machinery stays sound.

</details>
<details>
<summary>Day 37 answers</summary>

- Day 37: 1-b, 2-b, 3-b
- Day 37 free-response model answer: Main flips the `watch` value on shutdown signal; workers check the flag only at work-unit boundaries (not racing a live work future in `select!`, which would drop/cancel it mid-flight), finish the current unit, then exit; `JoinSet`/handles are awaited so the process waits for those tasks to end (no detached drops) — awaiting alone does not prove in-flight work completed, the boundary discipline does.

</details>
<details>
<summary>Day 38 answers</summary>

- Day 38: 1-b, 2-b, 3-b
- Day 38 free-response model answer: `request_id` is a span field (recorded once, inherited by child events). Directive: `logparse=debug` (crate name = target). Mixing levels: `warn,logparse=debug`.

</details>
<details>
<summary>Day 39 answers</summary>

- Day 39: 1-b, 2-a, 3-b

</details>
<details>
<summary>Day 40 answers</summary>

- Day 40: 1-a, 2-b, 3-b

</details>
<details>
<summary>Day 41/42 answers</summary>

- Day 41/42: 1-a, 2-b, 3-b

</details>
<details>
<summary>Day 43 answers</summary>

- Day 43: 1-b, 2-b, 3-b

</details>
<details>
<summary>Day 44 answers</summary>

- Day 44: 1-b, 2-b, 3-b

</details>
<details>
<summary>Day 45 answers</summary>

- Day 45: 1-b, 2-b, 3-a

</details>
<details>
<summary>Day 46 answers</summary>

- Day 46: 1-b, 2-b, 3-b

</details>
<details>
<summary>Day 47 answers</summary>

- Day 47: 1-b, 2-b, 3-b

</details>

<details>
<summary>Checkpoint A model answers</summary>

- A1 model: extend the owner's scope past every use, or return the owned `String` (choose owned when the caller must outlive the producer — e.g. returning from a function).
- A2 model: `fn longest<'a>(x: &'a str, y: &'a str) -> &'a str`; a third `&'b str` input makes output-lifetime assignment ambiguous — elision only applies with exactly one input lifetime.

</details>

<details>
<summary>Checkpoint B model answers</summary>

- B1 model: `Rc` is `!Send+!Sync` (non-atomic count); `RefCell` is `!Sync` (aliasing without lock). `Arc<Mutex<T>>` fixes both properties at once.
- B2 model: `send` returns `Err(SendError)` once all receivers are gone — the producer fails explicitly instead of blocking forever or panicking.

</details>

<details>
<summary>Checkpoint C model answers</summary>

- C1 model: E0277, `Rc` is `!Send`; fix with `Arc` or narrow the `Rc`'s scope so it never crosses the `.await` point.
- C2 model: `poll` returns `Poll::Ready/ Pending`; on `Pending` the executor registers the `Waker`, which the resource calls to schedule a re-poll; `Pin` guarantees the future won't move while references into it exist.

</details>
