# Study Guide — The 47-Day Rust Course

This is the **structured way to do the tasks** in this repo. Follow it in order;
it is designed from *The Rust Programming Language* (the Book),
[Rustlings](https://github.com/rust-lang/rustlings),
[Comprehensive Rust](https://google.github.io/comprehensive-rust/) (Google),
[Exercism's Rust track](https://exercism.org/tracks/rust),
[Let's Get Rusty](https://www.youtube.com/@letsgetrusty), and the
[Tokio tutorial](https://tokio.rs/tokio/tutorial).

The course is now **one linear sequence**: Days 01–47, plus `logparse` build
days (see §4) interleaved after each learning wall. The deep dives are not an
optional appendix — they sit between the Book chapters where they belong, and the
course ends with two capstones. The one deliberate exception is **Day 35
(FFI/WASM)**: a survey relabelled **Appendix (optional)**, off the required
path so it doesn't interrupt production-ecosystem momentum before the
capstones. Do it after Week 10 if you want it; the sequence works without it.

## 1. The big picture

| Phase | Days | Theme | Book / source | You can now… |
|---|---|---|---|---|
| 1 — Foundations | 01–07 | Toolchain, types, functions, ownership, borrowing, slices, structs | Book Ch 1–5 | Write small programs without fighting the borrow checker on every line |
| 2 — Structuring programs | 08–21 | Enums, modules, collections, errors, traits/generics, testing, minigrep, files | Book Ch 6–12 + ecosystem | Organize a multi-file CLI with tests, typed errors, and real file I/O |
| 3 — Advanced Rust | 22–32 | Iterators, Cargo, macros, workspaces, smart pointers, threads, OOP, patterns, modern std, unsafe | Book Ch 13–19 + Cargo Book | Read real crates and reason about concurrency and type-level design |
| 4 — Networked, async & ecosystem | 33–38, 40 (+39 appendix) | TCP servers, async, `Future`/`Pin`, channels, `tracing`, serde | Book Ch 20–21 + crate docs | Build and observe async programs that talk to the outside world |
| 5 — Capstone 1 | 41–42 | Task-tracker design + persistence | synthesis | Ship a tested CLI that persists JSON safely |
| 6 — Production ecosystem | 43–45 | `axum`, `sqlx`, `clap` | crate docs | Build an HTTP API, a SQLite layer, and a production CLI |
| 7 — Capstone 2 | 46–47 | Service design + full HTTP service | synthesis | Compose everything into a tested, observable service |

Each day is a **standalone Cargo project**: `day-XX-name/` with `Cargo.toml`,
`src/main.rs`, and its own `README.md` (lesson + tasks + acceptance criteria).
There is no shared workspace; open/run one day at a time. The single exception is
**Day 33**, which is itself a two-crate workspace (`day-33-cargo-workspaces` +
`core/`) so you can learn workspace mechanics.

### The sequence at a glance

| Days | What happens |
|---|---|
| 01–07 | Language basics; ownership and borrowing are the hard part — slow down here |
| 08–10 | Enums, modules, `Vec`/`String`/`HashMap` |
| 11 | Collections beyond the Book: `VecDeque`, `BTreeMap`, `BinaryHeap`, `Cow` |
| 12–13 | Errors by hand, then `thiserror` + `anyhow` |
| 14–16 | Generics/traits/lifetimes, idiomatic trait impls, advanced type-level Rust |
| 17–18 | Unit tests, then integration/doc/property tests + benchmarks |
| 19–21 | minigrep twice, then real file/path/log I/O with `regex`/`chrono` |
| 22–25 | Iterators, Cargo, macros, workspaces/features/build scripts |
| 26–30 | Smart pointers, threads, shared state, OOP, patterns |
| 31–32 | Modern std/Edition 2024, then unsafe and advanced features |
| 33–35 | Single- and multi-threaded servers, then async with Tokio |
| 36–38 | `Future`/`Pin`/`Stream`, production async patterns, `tracing` |
| 39 | **Appendix (optional)**: FFI/WASM survey — off the required path |
| 40 | Serde |
| 41–42 | **Capstone 1**: design an ADR, then build and test the CLI |
| 43–45 | `axum` HTTP, `sqlx` + SQLite, `clap` CLI |
| 46–47 | **Capstone 2**: service design/data layer, then the full service |

## 2. The Daily Loop (60–90 min)

Do the steps **in order**. Timeboxes keep you from yak-shaving.

1. **Prime — 5 min.** Open the day's `README.md`. Read *Objectives* and
   *Pre-read*. Skim the linked Book section headers only.
2. **Read the source — 15 min.** Read the linked Book chapter, or the crate
   docs/guide when the day is ecosystem-focused. Type (don't paste) at least one
   example from it into a scratch file.
3. **Predict & Run — 10 min.** Read the day's `src/main.rs` *without running it*.
   Write down what you think it prints. Then run it:
   `cargo run --manifest-path day-XX-name/Cargo.toml`. Where were you wrong?
   Wrong predictions are the lesson. On the website, most foundations days
   (Days 01–08, 10, 11, 14–17, 22, 27–32, 39) have an inline **Run this day's
   demo** widget for exactly this step — predict first, then click Run. The
   widget compiles on play.rust-lang.org (single file, no network/filesystem);
   project days (minigrep, servers, capstones) always run locally with cargo.
   See `docs/INTERACTIVE.md`. Your drafts and checkboxes save in the browser;
   export them from the bottom of this page.
4. **Do the Tasks — 30 min.** Work through `## Tasks` in the day's README top to
   bottom. Each task has an **Acceptance** line — you are not done until it passes.
   Implement in `src/main.rs` (or the files the README names).
5. **Break it on purpose — 10 min.** For ownership/borrowing/error days especially:
   uncomment the `// TRY ...` lines, remove a `mut`, clone where a borrow would do,
   use `unwrap()` once — read the compiler error **in full**, then fix it.
   This is how Rust muscle memory forms.
6. **Quality gate — 5 min.** Every day, all three must be green:
   ```sh
   cargo fmt --check --manifest-path day-XX-name/Cargo.toml
   cargo clippy --all-targets --manifest-path day-XX-name/Cargo.toml -- -D warnings
   cargo test --manifest-path day-XX-name/Cargo.toml
   ```
   Fix every warning. No `unwrap()` in non-test code (`expect("reason")`, `?`, or `match`).
7. **Quiz & Reflect — 10 min.** Answer the day's quiz in `quizzes.md` from memory,
   then expand the hidden answer key. Append one line to your notes: *what
   surprised me today?* — and log any error you had to think about in
   [`docs/ERROR-JOURNAL.md`](docs/ERROR-JOURNAL.md) (template + rules there;
   the seven canonical errors are decoded in `docs/ERROR-DECODER.md`).

## 3. Definition of Done (every day)

- [ ] All `## Tasks` acceptance criteria pass
- [ ] `cargo run` output understood (you can explain every line)
- [ ] `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` all green
- [ ] Quiz answered without peeking (≥ 2/3 correct; re-study misses)
- [ ] README tracker checkbox ticked (see `README.md`)

A day is **not** done when the code merely compiles. It is done when you can
delete the file and rewrite the core idea from memory.

## 4. Weekly rhythm

- **Days 1–6, 8–12, …**: learn new material with the Daily Loop.
- **Day 6**: Week-1 evaluation — redo any failed task from Days 01–05.
- **Day 13**: testing checkpoint — re-do the previous week's exercises with tests
  written first.
- **Days 41–42**: Capstone 1. Day 44 = design + scaffold (read its ADR!),
  Day 45 = persistence + polish. No new concepts — synthesis only.
- **Days 43–45**: production block. Do 43 → 44 → 45 in order; each builds
  vocabulary the next one uses.
- **Days 46–47**: Capstone 2. Day 46 = config + data layer; Day 47 = HTTP service.
  Do not start Day 47 until the Day 46 store tests are green.
- **End of each phase**: redo that phase's quizzes in one sitting.
  Anything below 80% → repeat that day's *Break it* step before moving on.

### Build days & consolidation checkpoints (the 12-week rhythm)

New material is only half the sessions. After each learning wall, a build
day extends the longitudinal `logparse` project (specs + tasks in
[`logparse/README.md`](logparse/README.md)) — never restart it, always
extend your previous phase's end-state:

| When | Build / checkpoint | Concrete activities |
|---|---|---|
| After Day 07 (Weeks 1–2) | Build 1 — logparse P1 (args + count) | Phase-1 tasks; sample-log run reproduces 3 `ERROR` matches |
| After Day 29 (Weeks 3–4) | Build 2 — logparse P2 (filters + `Stats`) | `--since`/`--until`, `--level`; stats numbers asserted in tests |
| **After Day 29 / Week 5** | **CHECKPOINT A** (lifetimes) | Re-do failed Day 04–06 tasks *from memory*; review every `ERROR-JOURNAL` entry; redo Days 14–16 quizzes incl. Checkpoint A free-response; complete one skipped Stretch goal; rebuild `logparse` P2 stats from your journal only |
| After Day 33 (Week 6) | Build 3 — logparse P3 (formatters) | Formatter trait; `--format json` lines parse as JSON |
| After Day 22 (Week 7) | Build 4 — logparse P4 (`--watch`) | Tail thread + `Arc<Mutex<Stats>>` + `mpsc` printer; live-append test |
| **After Day 22 / Week 8** | **CHECKPOINT B** (concurrency) | Rebuild Day 15 minigrep from `cargo new` in <1 h; redo Days 27–28 quizzes + Checkpoint B; journal review focused on `Send`/`Sync` entries vs `ERROR-DECODER`; one skipped Stretch |
| After Day 40 (Weeks 9–10) | Build 5 — logparse P5 (`--serve`) | Raw-TCP `/stats` + `/lines?n=`; `curl` acceptance in the phase README |
| **After Day 40 / Week 10** | **CHECKPOINT C** (async) | On paper: convert one blocking piece (`--watch` tail or serve loop) to async — justify *or reject* async with Day 37–37 vocabulary (`poll`/`Pin`/`Waker`, `Send` across `.await`, cancellation safety); redo Days 35–38 quizzes + Checkpoint C; journal review `Pin`/E0277 entries |
| Weeks 11–12 | Days 40, 42–45 then 41, 46–47 | logparse Capstone (Build 6): sqlx persistence, clap/toml config, `tracing`, graceful shutdown — mirrors Days 46–47 architecture |

## 5. Spaced repetition (the mastery multiplier)

Rust's hard parts (lifetimes, `Send`/`Sync`, iterators) need revisits:

- **+1 day**: re-run yesterday's demo from memory (`cargo run`, explain output aloud).
- **+7 days**: redo the phase quiz + one Stretch goal you skipped.
- **+30 days**: rebuild the Day 45 capstone from `cargo new` without looking.
  Then rebuild the Day 47 service from an empty directory.

## 6. Rules that prevent common stalls

1. **One day at a time.** Don't read ahead; ownership needs sleep to sink in.
2. **Compiler first, AI second.** Ask the compiler (`rustc --explain E0XXX`),
   then the Book, then AI. Copy-pasted fixes evaporate; fought-for fixes stick.
3. **Smallest change that answers the error.** Fix one `error` at a time, top-down.
4. **Borrow before you clone.** Every `.clone()` needs a comment-worthy reason
   until Day 18 (smart pointers) — then revisit your old clones.
5. **Tests are the spec.** If a task says "add a test", write the test *first*,
   watch it fail, then implement (Days 17–18 drill this).
6. **Ask for help with artifacts.** A failing `cargo test` output + the smallest
   reproducing snippet gets answers; "it doesn't work" doesn't.

### The "stuck?" escalation ladder (use in this order)

1. **Compiler first.** Re-read the *full* first error (not just the summary
   line). `rustc --explain E0XXX` for the long form; match against
   [`docs/ERROR-DECODER.md`](docs/ERROR-DECODER.md). Fix one error at a time,
   top-down (rule 3).
2. **Book second.** The day's pre-read chapter/section — re-read the exact
   subsection your error names, not the whole chapter.
3. **Rustlings third.** The matching exercise for that day: it isolates the
   same concept with the solution one hint away.
4. **Community fourth.** Rust users forum / Discord, *with artifacts*:
   exact command, full error output, minimal snippet (rule 6).
5. **AI last — with artifacts.** Attach the same command + output + snippet
   and ask for an explanation of the mechanism, not just a fix. Copy-pasted
   fixes evaporate; fought-for fixes stick (rule 2).

**24-hour rule:** before looking at any solution (human or AI), be stuck
genuinely for a day — sleep consolidates ownership/lifetimes more than
another re-read does (rule 1). After 24 hours, use the ladder top-down and
log the error in `docs/ERROR-JOURNAL.md` whatever the outcome.

## 7. Command cheat sheet

```sh
# Run one day (from repo root)
cargo run --manifest-path day-12-generics-traits-lifetimes/Cargo.toml
cargo test --manifest-path day-13-testing/Cargo.toml
cargo test --manifest-path day-13-testing/Cargo.toml -- --nocapture

# Quality gate (replace <day> with the day dir)
cargo fmt --manifest-path <day>/Cargo.toml
cargo clippy --all-targets --manifest-path <day>/Cargo.toml -- -D warnings

# minigrep days (19/20)
cargo run --manifest-path day-14-minigrep/Cargo.toml -- frog /tmp/day19_poem.txt
IGNORE_CASE=1 cargo run --manifest-path day-15-minigrep-refactor/Cargo.toml -- FROG /tmp/day20_poem.txt

# Servers (Days 33, 34, 43) — demos print without serving; pass --serve to listen
cargo run --manifest-path day-24-web-server-single/Cargo.toml -- --serve
cargo run --manifest-path day-41-axum-http-service/Cargo.toml -- --serve

# Ecosystem / capstone commands
cargo test --manifest-path day-30-testing-in-depth/Cargo.toml      # unit + integration + doc + proptest
cargo bench --manifest-path day-30-testing-in-depth/Cargo.toml --no-run
cargo run --manifest-path day-33-cargo-workspaces/Cargo.toml --features verbose
cargo test --workspace --manifest-path day-33-cargo-workspaces/Cargo.toml
RUST_LOG=trace cargo run --manifest-path day-40-tracing-observability/Cargo.toml
cargo run --manifest-path day-47-capstone-service/Cargo.toml -- --database /tmp/tasks.db

# Explain any compiler error code
rustc --explain E0382
```

## 8. Resources (in suggested order per topic)

| Need | Start here |
|---|---|
| Core text, Days 01–40 | [The Rust Book](https://doc.rust-lang.org/book/) |
| Hands-on drills | [Rustlings](https://github.com/rust-lang/rustlings) (do the matching exercise per day) |
| Second perspective + exercises | [Comprehensive Rust](https://google.github.io/comprehensive-rust/) |
| Video explainer | [Let's Get Rusty](https://www.youtube.com/@letsgetrusty) |
| Extra practice problems | [Exercism Rust](https://exercism.org/tracks/rust), [Rust by Example](https://doc.rust-lang.org/rust-by-example/) |
| Idiomatic APIs (Day 28) | [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/) |
| Macros (Day 32) | [The Little Book of Rust Macros](https://veykril.github.io/tlborm/) |
| Cargo & workspaces (Days 23, 25) | [The Cargo Book](https://doc.rust-lang.org/cargo/) |
| Testing (Day 30) | [proptest](https://proptest-rs.github.io/proptest/intro.html), [Criterion](https://bheisler.github.io/criterion.rs/book/criterion_rs.html) |
| Async (Days 35–37) | [Tokio tutorial](https://tokio.rs/tokio/tutorial), [Async Book](https://rust-lang.github.io/async-book/) |
| Serialization (Day 36) | [Serde docs](https://serde.rs/) |
| Web/persistence/observability/CLI (Days 43–45) | [axum](https://docs.rs/axum/latest/axum/), [sqlx](https://github.com/launchbadge/sqlx), [tracing](https://docs.rs/tracing/latest/tracing/), [clap](https://docs.rs/clap/latest/clap/) |
| Edition 2024 (Day 34) | [Edition Guide](https://doc.rust-lang.org/edition-guide/rust-2024/index.html) |
| Reference | [std docs](https://doc.rust-lang.org/std/), [Rustonomicon](https://doc.rust-lang.org/nomicon/) (Days 32, 39 only) |

## 9. How mastery is measured here

You have mastered the repo when, **without references**, you can:

1. Explain ownership, borrowing, and lifetimes with a self-drawn diagram.
2. Build the Day 15 minigrep from `cargo new` in under an hour, tested.
3. Implement the Day 25 thread pool from memory and explain every `Arc`/`Mutex`.
4. Convert a blocking Day 24 handler into Day 37 async and justify the choice.
5. Extend the Day 45 capstone (new subcommand + migration of the JSON store)
   with tests, clippy-clean, on the first try.
6. Implement `FromStr`, `Display`, `From`/`TryFrom`, and one operator trait for a
   domain type, then use it behind `impl Trait` without extra bounds.
7. Write a `macro_rules!` with repetition and a compile-fail case; explain why
   proc macros need their own crate.
8. Convert a single-crate project into a workspace with a feature flag, a
   `build.rs`, and shared `[workspace.dependencies]` (Day 33).
9. Explain `Future::poll`/`Pin`/`Waker`, then build a bounded worker pool with
   `mpsc`, `Semaphore`, `JoinSet`, and a `watch` shutdown signal (Days 36–37).
10. Explain the Day 46 layering (config → store → HTTP), then add a route to
    Day 41's `axum` service, persist it with Day 42's `sqlx`, log it with Day 40's
    `tracing`, and expose it through Day 43's `clap` config — the Day 47 capstone.

Good luck, Rustacean. 🦀
