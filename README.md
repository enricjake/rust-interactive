# 47 Days of Rust 🦀

[![CI](https://github.com/enricjake/30-Days-Rust/actions/workflows/ci.yml/badge.svg)](https://github.com/enricjake/30-Days-Rust/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Edition 2024](https://img.shields.io/badge/edition-2024-orange.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/)

A chronological Rust course: from `cargo new` to a tested, observable HTTP
service. It follows *The Rust Programming Language* (the Book) closely, then
adds the language, engineering, and ecosystem material a Book-only track
leaves out — ending with **two capstones**. Around the 47 lesson days sits
one longitudinal project, [`logparse`](logparse/README.md), grown one
feature per phase so the daily drills compound into a single artifact.

**Start here:** read [`STUDY-GUIDE.md`](STUDY-GUIDE.md) for the Daily Loop,
the Definition of Done, and how mastery is measured. Each day's lesson +
tasks live in its own `README.md`; quizzes (answers hidden until you expand
them) live in [`quizzes.md`](quizzes.md).

**Interactive site:** <https://enricjake.github.io/30-Days-Rust/> — the same
content rendered as an mdBook (searchable; progress-tracker and quiz
checkboxes persist in your browser). Generated from this repo by
`scripts/prepare_book.py` + `.github/workflows/pages.yml`; not a separate
source of truth.

## 1. Who this is for, and how long it really takes

**You should take this course if** you can write a small program in another
language (variables, loops, functions, files) and want to learn Rust
properly — not just enough to compile. Prior systems programming helps but
is not assumed; the course teaches it.

**Prerequisites:** a machine with `rustup` installed (`rustc`, `cargo`),
60–90 minutes per session, and tolerance for the compiler being your main
teacher. No prior Rust.

**Honest timeline:** the *lesson count* is 47 days. The *calendar* is not.
At one session per study day, with a build day after each learning wall and
three consolidation checkpoints, expect **~12 weeks / ~57 sessions**, i.e.
roughly **3–4 months part-time**. Anyone promising fluent Rust in 30
calendar days is selling something. Deep days (18, 25, 36, 43–47) run
75–120 minutes; split those across two sittings rather than rushing.

Days are standalone Cargo projects (edition 2024). Most are stdlib-only and
run offline; ecosystem days need network on the first build to fetch
crates (see the dependency list in §6).

## 2. The One Big Idea

Rust's reputation — "the borrow checker fights you" — is exactly backwards.
The borrow checker is a *design constraint you negotiate with*, and every
negotiation teaches you something true about your program: who owns this
data, who may look at it, who may change it, and for how long.

This course is built around three moves, repeated at increasing scale:

1. **Predict, then run.** Read the demo without running it. Write down what
   it prints (or which error it produces). Be wrong in writing — that is
   where learning happens (Daily Loop, step 3).
2. **Break it on purpose.** Uncomment the `// TRY …` lines, delete a `mut`,
   move a value and use it again. Read the full compiler error. Fix it.
   Compiler errors are not obstacles to the curriculum; they *are* the
   curriculum (`docs/ERROR-DECODER.md` collects the seven you'll meet most).
3. **Build one thing that compounds.** `logparse` starts as 30 lines that
   count matching log lines and ends as a persisted, observable HTTP
   service. Each phase forces exactly one hard idea onto code you already
   understand, so you never face a blank page and a new concept at once.

If you finish able to do those three moves on code you've never seen, you
know Rust — the days are just where the reps happen.

## 3. Mental models (learn these before the syllabus)

| Model | One-sentence version | Where it pays off |
|---|---|---|
| **Ownership = single owner, move transfers** | Every value has exactly one owner; assigning hands ownership over unless the type is `Copy`. | Days 04–06; every E0382 you will ever see |
| **Borrowing = scoped permission** | `&T` is read-only viewing (shared freely); `&mut T` is exclusive editing (one at a time, and never with readers). | Day 05; E0502; thread safety later |
| **Types are contracts the compiler enforces** | Generics, traits, and enums move runtime questions ("which level is this log line?") to compile time. | Days 08, 14–16, 29 |
| **Errors are values with two roads** | `Result` for expected failure (`?` propagates), `panic!` for impossible states; typed errors (`thiserror`) as APIs grow. | Days 12–13, 37, 46–47 |
| **Async = polling state machines** | `async` blocks compile to futures driven by `poll`/`Waker`; `Pin` promises they don't move once started. | Days 35–37 |

Keep these five in your head and most compiler messages become readable:
ask *which model is this error about?* then open
[`docs/ERROR-DECODER.md`](docs/ERROR-DECODER.md).

## 4. The 12-week map

47 lesson days + 6 `logparse` build phases + 3 consolidation checkpoints
(CHECKPOINTS A/B/C) + the two in-course capstones (Days 41–42, 46–47) ≈
57 sessions. Build days live in [`logparse/README.md`](logparse/README.md)
— never as new `day-XX` directories; the 47-day sequence stays intact.

| Weeks | Sessions | Content | Longitudinal build |
|---|---|---|---|
| 1–2 | Days 01–07 | Toolchain, types, functions, ownership, borrowing, slices, structs | **Build 1 / logparse P1:** parse args, count matching lines |
| 3–4 | Days 08–16 | Enums, modules, collections, errors, traits/generics/lifetimes | **Build 2 / logparse P2:** `--since`/`--until` filters, `Stats` struct |
| 5 | Days 14–16 redo + **CHECKPOINT A** | Lifetimes wall: re-do failed tasks from memory, error-journal review, phase quizzed redo, one skipped Stretch | — (consolidation only) |
| 6 | Days 17–21 | Testing (unit → integration/property/bench), minigrep ×2, files/paths/log I/O | **Build 3 / logparse P3:** plain/JSON formatters behind a trait |
| 7 | Days 22–25 | Iterators, Cargo, macros, workspaces/features/build scripts | **Build 4 / logparse P4:** `--watch` tail with threads + `Arc<Mutex<Stats>>` |
| 8 | Days 26–30 + **CHECKPOINT B** | Smart pointers, threads, shared state, OOP, patterns; checkpoint after Day 30 | (P4 hardening; checkpoint rebuilds minigrep from scratch) |
| 9–10 | Days 31–38 + **CHECKPOINT C** | Modern std/Edition 2024, unsafe, TCP servers, async internals, `tracing`; checkpoint after Day 38 | **Build 5 / logparse P5:** `--serve` HTTP (`/stats`, `/lines?n=`) |
| 11 | Days 40, 42–45 | Serde, Capstone 1 build, `axum`, `sqlx`, `clap` (Day 39 FFI/WASM is appendix-only) | **Build 6 begins:** config file, persistence design |
| 12 | Days 41, 46–47 | Capstone 1 design, Capstone 2 service design + full service | **logparse Capstone:** sqlx `stats.db`, `clap`/toml config, `tracing`, graceful shutdown |

Day 39 (`day-39-ffi-wasm`) is a one-session **appendix survey** (optional).
It is deliberately *off* the required path — it interrupts production-
ecosystem momentum right before the capstones — but the day, its quiz, and
its code all still work if you want the detour after Week 10.

### What you can do after each phase

| After | You can… |
|---|---|
| Phase 1 (Day 07) | Write small programs; explain ownership/borrowing on a whiteboard; predict E0382/E0502 before compiling |
| Phase 2 (Day 21) | Structure a multi-file CLI with enums, typed errors, tests, and real file I/O (minigrep-grade) |
| Phase 3 (Day 32) | Read real crates: iterators, traits, macros, workspaces, smart pointers; reason about threads and shared state |
| Phase 4 (Day 40) | Build async programs and TCP/HTTP servers; observe them with `tracing`; convert blocking code to async with justification |
| Capstone 1 (Day 42) | Ship a tested CLI that persists JSON safely (design ADR → implementation) |
| Phase 6 (Day 45) | Build a production HTTP API (`axum`), a SQLite layer (`sqlx`), and a `clap` CLI with config/env fallbacks |
| Capstone 2 (Day 47) | Compose all of it into a tested, observable service that shuts down gracefully — and extend `logparse` the same way |

### Learning map

```mermaid
flowchart LR
    subgraph W1["Weeks 1-2 · foundations"]
        D1["Days 01-07<br/>ownership, borrowing"]
        B1["Build 1 · logparse P1<br/>args + count"]
    end
    subgraph W2["Weeks 3-5 · structuring + lifetimes wall"]
        D2["Days 08-16<br/>enums → generics → lifetimes"]
        B2["Build 2 · logparse P2<br/>filters + Stats"]
        CA{{"CHECKPOINT A<br/>after Day 16"}}
    end
    subgraph W3["Weeks 6-8 · engineering + concurrency wall"]
        D3["Days 17-25<br/>testing, minigrep, Cargo, macros"]
        D4["Days 26-30<br/>smart pointers, threads, OOP"]
        B3["Build 3 · P3 formatters"]
        B4["Build 4 · P4 --watch"]
        CB{{"CHECKPOINT B<br/>after Day 30"}}
    end
    subgraph W4["Weeks 9-10 · async wall"]
        D5["Days 31-38<br/>unsafe, TCP, async, tracing"]
        B5["Build 5 · P5 --serve"]
        CC{{"CHECKPOINT C<br/>after Day 38"}}
    end
    subgraph W5["Weeks 11-12 · production + capstones"]
        D6["Days 40, 42-45<br/>serde, axum, sqlx, clap"]
        CAP1["Days 41-42<br/>Capstone 1: task CLI"]
        CAP2["Days 46-47<br/>Capstone 2: full service"]
        B6["logparse Capstone<br/>persisted HTTP service"]
    end
    D39["Day 39 FFI/WASM<br/>(appendix, optional)"] -.-> W4
    W1 --> W2 --> W3 --> W4 --> W5
    D1 --> B1 --> D2 --> B2 --> CA --> D3 --> B3 --> D4 --> B4 --> CB --> D5 --> B5 --> CC --> D6 --> CAP1 --> CAP2
    CAP2 -.-> B6
```

The three CHECKPOINTS are the anti-cliff design: after each wall
(lifetimes, concurrency, async), one deliberate session of re-dos,
journal review, and quiz re-sits — no new material. Skipping them is how
learners plateau at "I read it once and understood it".

## 5. How to use this repo

```sh
# Run any day (each is a standalone Cargo project, edition 2024)
cargo run --manifest-path day-07-structs-methods/Cargo.toml

# Quality gate for a day — required green, every day
cargo fmt --check --manifest-path day-14-generics-traits-lifetimes/Cargo.toml
cargo clippy --all-targets --manifest-path day-14-generics-traits-lifetimes/Cargo.toml -- -D warnings
cargo test --manifest-path day-17-testing/Cargo.toml

# Day 25 is a workspace: add --workspace to clippy/test
cargo test --workspace --manifest-path day-25-cargo-workspaces/Cargo.toml

# Whole-course status (fast DoD rollup; --gate also runs the gate per day)
scripts/check_progress.sh

# The longitudinal project
cargo run --manifest-path logparse/Cargo.toml -- ERROR logparse/examples/sample.log

# The final capstone (Days 46–47; serves by default)
cargo run --manifest-path day-47-capstone-service/Cargo.toml -- --database /tmp/tasks.db
```

- **Daily Loop** (60–90 min): Prime → Read → Predict & Run → Tasks → Break
  it → Quality gate → Quiz & Reflect. Full version in `STUDY-GUIDE.md` §2.
- **Servers:** Days 33/34/43 print a demo and exit; pass `-- --serve` to
  listen (ports 7878, 7879, 3000). Day 47 serves by default.
- **Stuck?** Escalation ladder: (1) read the *full* compiler error;
  (2) `rustc --explain E0XXX` / [`docs/ERROR-DECODER.md`](docs/ERROR-DECODER.md);
  (3) the Book chapter for that day; (4) the matching Rustlings exercise;
  (5) community (Rust users forum / Discord) with artifacts — failing
  command + full output + minimal snippet; (6) AI *with those same
  artifacts attached*. Look at solutions only after a genuine 24-hour
  stuck period — and log the error in [`docs/ERROR-JOURNAL.md`](docs/ERROR-JOURNAL.md)
  either way.
- `guessing_game/` is the Book Ch. 2 bonus project (`rand`).
- Progress tooling: `scripts/check_progress.sh` reports Definition-of-Done
  completion per day; copy [`docs/progress-template.md`](docs/progress-template.md)
  for the date/streak tracker.

## 6. Repository structure

```text
30-Days-Rust/
├── README.md               # this guidebook (12-week map + tracker)
├── STUDY-GUIDE.md          # Daily Loop, checkpoints, mastery checklist
├── CONTRIBUTING.md         # how to add/fix a day; quality gate
├── quizzes.md              # daily quizzes (answers hidden in <details>) + checkpoints A/B/C
├── scripts/
│   ├── check_progress.sh   # per-day DoD rollup (+ optional --gate)
│   └── export_anki.sh      # quizzes.md → Anki TSV (front/back/tags)
├── docs/
│   ├── STRATEGIC-PLAN.md   # the restructure plan this layout implements
│   ├── CURRICULUM-AUDIT.md # why the 47 days are ordered this way (+ audits)
│   ├── VERIFICATION.md     # fresh quality-gate results for every day
│   ├── ERROR-DECODER.md    # E0382/E0502/E0597/E0596/E0277, Send/Sync, Pin
│   ├── ERROR-JOURNAL.md    # copyable error-journal template
│   ├── CHEAT-SHEET.md      # one-page reference, every item linked to its day
│   ├── progress-template.md
│   └── ENVIRONMENT.md      # dev-environment notes
├── logparse/               # longitudinal project (Phases 1-6 in its README)
│   ├── Cargo.toml          # stdlib-only through Phase 4
│   ├── examples/sample.log
│   └── src/main.rs         # Phase 1 starter (args, count, print)
├── day-01-hello-world/ … day-47-capstone-service/   # standalone Cargo projects
│   ├── Cargo.toml          # edition 2024; deps only on Days 13,18,21,35–38,40,42–47
│   ├── src/main.rs         # commented lesson demo + #[cfg(test)] tests
│   └── README.md           # objectives, tasks w/ acceptance, DoD
├── day-25-cargo-workspaces/   # the one workspace day (root package + core/ member)
├── day-18-testing-in-depth/   # lib + bin + tests/ + benches/
└── guessing_game/             # Book Ch. 2 extra (rand)
```

External crates by day: 13 (`thiserror`, `anyhow`), 18 (`proptest`,
`criterion` dev), 21 (`regex`, `chrono`), 35–38 (`tokio` + `tracing`…),
40 & 42 (`serde`), 43 (`axum`), 44 (`sqlx`), 45 (`clap`, `toml`),
46–47 (the full stack). Everything else is stdlib-only and offline-safe.
`target/` and `Cargo.lock` are gitignored.

## 7. FAQ

**Is this just the Book?** The Book is the spine (Ch 1–21 map onto Days
01–42 with deep dives interleaved), but roughly a third of the days teach
what the Book omits: testing in depth, workspaces, macros, modern std,
async internals, observability, and the production crate stack
(serde/axum/sqlx/clap). See `docs/CURRICULUM-AUDIT.md` for the gap
analysis that produced the 47.

**Do I need to do the days in order?** Yes, with two exceptions: `logparse`
build phases are *interleaved* with the days (run each build day right
after its wall, per §4), and Day 39 (FFI/WASM) is an optional appendix you
may skip entirely or take after Week 10.

**I fell off at the lifetimes wall. Now what?** You hit the designed
pain point — Week 5 exists for it. Run CHECKPOINT A: re-do failed Days
04–06 from memory, review your error journal, redo the Days 14–16
quizzes, then continue. Falling behind a week is normal; skipping the
checkpoint is how walls become exits.

**Can I use AI to write the task code?** Use it the way the ladder in §5
says: after the compiler, with artifacts attached, for explanations and
refactoring suggestions — not for first-pass code you then claim to
understand. The DoD is "delete the file and rewrite the core from memory".

**Which error am I looking at?** Start with
[`docs/ERROR-DECODER.md`](docs/ERROR-DECODER.md) (E0382 move, E0502 borrow
conflict, E0597 lifetime, E0596 mutability, E0277 trait bounds including
`Send`/`Sync`, and `Pin` confusion) and `rustc --explain <code>`. Log
every error you had to think about in `docs/ERROR-JOURNAL.md`.

**Something's broken — a day won't build/link fails?** Run the quality
gate for that day (§5), then `scripts/check_progress.sh --gate` for the
whole course. `docs/VERIFICATION.md` records the last verified-green run
per day; if your failure is new, open an issue with the failing command
and full output (see `CONTRIBUTING.md`).

## 8. Progress tracker

Tick days off here as their full Definition of Done passes (tasks +
quality gate + quiz ≥ 2/3). `scripts/check_progress.sh` mirrors the
per-day README checkboxes automatically.

### Phase 1 — Foundations (Book Ch 1–5)

- [ ] **Day 01** — Setup, Toolchain, Hello World → [`day-01-hello-world/`](day-01-hello-world/)
- [ ] **Day 02** — Variables, Mutability, Scalar & Compound Types → [`day-02-variables-types/`](day-02-variables-types/)
- [ ] **Day 03** — Functions and Control Flow → [`day-03-functions-control-flow/`](day-03-functions-control-flow/)
- [ ] **Day 04** — Understanding Ownership & Move Semantics → [`day-04-ownership/`](day-04-ownership/)
- [ ] **Day 05** — References and Borrowing → [`day-05-references-borrowing/`](day-05-references-borrowing/)
- [ ] **Day 06** — Slices + Week-1 Evaluation → [`day-06-slices-evaluation/`](day-06-slices-evaluation/)
- [ ] **Day 07** — Structs and Methods → [`day-07-structs-methods/`](day-07-structs-methods/)

### Phase 2 — Structuring Programs (Book Ch 6–12)

- [ ] **Day 08** — Enums and Pattern Matching (`match`) → [`day-08-enums-matching/`](day-08-enums-matching/)
- [ ] **Day 09** — Packages, Crates, and Modules → [`day-09-modules/`](day-09-modules/)
- [ ] **Day 10** — Common Collections (`Vec`, `String`, `HashMap`) → [`day-10-collections/`](day-10-collections/)
- [ ] **Day 11** — Collections & Slice Algorithms (`VecDeque`, `BTreeMap`, `BinaryHeap`) → [`day-11-collections-algorithms/`](day-11-collections-algorithms/)
- [ ] **Day 12** — Error Handling (`Result` vs `panic!`) → [`day-12-error-handling/`](day-12-error-handling/)
- [ ] **Day 13** — Error Engineering (`thiserror` & `anyhow`) → [`day-13-error-engineering/`](day-13-error-engineering/)
- [ ] **Day 14** — Generics, Traits, and Lifetimes → [`day-14-generics-traits-lifetimes/`](day-14-generics-traits-lifetimes/)
- [ ] **Day 15** — Idiomatic Trait Implementations → [`day-15-idiomatic-traits/`](day-15-idiomatic-traits/)
- [ ] **Day 16** — Advanced Generics, Lifetimes & Type-Level Rust → [`day-16-advanced-generics-lifetimes/`](day-16-advanced-generics-lifetimes/)
- [ ] **Day 17** — Writing Automated Tests → [`day-17-testing/`](day-17-testing/)
- [ ] **Day 18** — Testing in Depth (integration, doc, property, bench) → [`day-18-testing-in-depth/`](day-18-testing-in-depth/)
- [ ] **Day 19** — I/O Project: minigrep (Part 1) → [`day-19-minigrep/`](day-19-minigrep/)
- [ ] **Day 20** — I/O Project: minigrep refactor (Part 2) → [`day-20-minigrep-refactor/`](day-20-minigrep-refactor/)
- [ ] **Day 21** — Files, Paths, I/O & Log Parsing → [`day-21-files-paths-io/`](day-21-files-paths-io/)

### Phase 3 — Advanced Rust (Book Ch 13–19)

- [ ] **Day 22** — Functional Features: Closures & Iterators → [`day-22-closures-iterators/`](day-22-closures-iterators/)
- [ ] **Day 23** — More about Cargo and Crates.io → [`day-23-cargo-crates/`](day-23-cargo-crates/)
- [ ] **Day 24** — Macros: `macro_rules!` to Proc Macros → [`day-24-macros/`](day-24-macros/)
- [ ] **Day 25** — Cargo Workspaces, Features & Build Scripts → [`day-25-cargo-workspaces/`](day-25-cargo-workspaces/)
- [ ] **Day 26** — Smart Pointers (`Box`, `Rc`, `RefCell`) → [`day-26-smart-pointers/`](day-26-smart-pointers/)
- [ ] **Day 27** — Fearless Concurrency (Threads, Channels) → [`day-27-concurrency-threads/`](day-27-concurrency-threads/)
- [ ] **Day 28** — Shared-State Concurrency (`Arc`, `Mutex`, atomics) → [`day-28-shared-state/`](day-28-shared-state/)
- [ ] **Day 29** — Object-Oriented Features of Rust → [`day-29-oop-features/`](day-29-oop-features/)
- [ ] **Day 30** — Pattern Matching Deep Dive → [`day-30-patterns-matching/`](day-30-patterns-matching/)
- [ ] **Day 31** — Modern std & Edition 2024 → [`day-31-modern-std-edition/`](day-31-modern-std-edition/)
- [ ] **Day 32** — Advanced Features (Unsafe, Advanced Traits/Types) → [`day-32-advanced-unsafe/`](day-32-advanced-unsafe/)

### Phase 4 — Networked, Async & Ecosystem (Book Ch 20–21 + ecosystem)

- [ ] **Day 33** — Web Server, Single-Threaded (Part 1) → [`day-33-web-server-single/`](day-33-web-server-single/)
- [ ] **Day 34** — Web Server, Multithreaded Pool (Part 2) → [`day-34-web-server-multithread/`](day-34-web-server-multithread/)
- [ ] **Day 35** — Async Rust (`tokio`, `async`/`await`) → [`day-35-async-tokio/`](day-35-async-tokio/)
- [ ] **Day 36** — Async Internals (`Future`, `Pin`, `Stream`) → [`day-36-async-internals/`](day-36-async-internals/)
- [ ] **Day 37** — Async Patterns (channels, shutdown, supervision) → [`day-37-async-patterns/`](day-37-async-patterns/)
- [ ] **Day 38** — Observability with `tracing` → [`day-38-tracing-observability/`](day-38-tracing-observability/)
- [ ] **Day 39** — FFI & WebAssembly intro → [`day-39-ffi-wasm/`](day-39-ffi-wasm/) *(Appendix — optional survey, off the required path; see §4)*
- [ ] **Day 40** — External Crates in Practice (Serde) → [`day-40-serde-json/`](day-40-serde-json/)

### Phase 5 — Capstone 1: CLI Task Tracker

- [ ] **Day 41** — Capstone 1: Task-Tracker Design & Scaffold → [`day-41-capstone-design/`](day-41-capstone-design/)
- [ ] **Day 42** — Capstone 1: Persistence & Polish → [`day-42-capstone-build/`](day-42-capstone-build/)

### Phase 6 — Production Ecosystem

- [ ] **Day 43** — HTTP Services with `axum` → [`day-43-axum-http-service/`](day-43-axum-http-service/)
- [ ] **Day 44** — Persistence with `sqlx` + SQLite → [`day-44-sqlx-persistence/`](day-44-sqlx-persistence/)
- [ ] **Day 45** — Production CLIs with `clap` → [`day-45-clap-cli/`](day-45-clap-cli/)

### Phase 7 — Capstone 2: Production Service

- [ ] **Day 46** — Capstone 2: Service Design & Data Layer → [`day-46-capstone-service-design/`](day-46-capstone-service-design/)
- [ ] **Day 47** — Capstone 2: Production Service → [`day-47-capstone-service/`](day-47-capstone-service/)


### Build days — logparse (see logparse/README.md)

- [ ] **Build 1** — logparse Phase 1: args + count (after Day 07)
- [ ] **Build 2** — logparse Phase 2: filters + Stats (after Day 16)
- [ ] **CHECKPOINT A** — lifetimes consolidation (after Day 16)
- [ ] **Build 3** — logparse Phase 3: formatters + JSON (after Day 25)
- [ ] **Build 4** — logparse Phase 4: `--watch` threads (after Day 30)
- [ ] **CHECKPOINT B** — concurrency consolidation (after Day 30)
- [ ] **Build 5** — logparse Phase 5: `--serve` HTTP (after Day 38)
- [ ] **CHECKPOINT C** — async consolidation (after Day 38)
- [ ] **Build 6 / Capstone** — logparse Phase 6: persisted HTTP service (after Day 47)

## 9. Resources

- [The Rust Programming Language Book](https://doc.rust-lang.org/book/)
- [Rustlings](https://github.com/rust-lang/rustlings) — drills matching each day
- [Comprehensive Rust](https://google.github.io/comprehensive-rust/) — second perspective + exercises
- [Let's Get Rusty](https://www.youtube.com/@letsgetrusty) — video explainers
- [Exercism Rust track](https://exercism.org/tracks/rust) / [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Tokio tutorial](https://tokio.rs/tokio/tutorial) (Days 35–37) · [Serde](https://serde.rs/) (Day 40)
- [axum](https://docs.rs/axum/latest/axum/) (Day 43) · [sqlx](https://github.com/launchbadge/sqlx) (Day 44)
- [tracing](https://docs.rs/tracing/latest/tracing/) (Day 38) · [clap](https://docs.rs/clap/latest/clap/) (Day 45)
- [proptest](https://proptest-rs.github.io/proptest/intro.html) and [Criterion](https://bheisler.github.io/criterion.rs/book/criterion_rs.html) (Day 18)
- Local references: [`docs/CHEAT-SHEET.md`](docs/CHEAT-SHEET.md) (one-pager) ·
  [`docs/ERROR-DECODER.md`](docs/ERROR-DECODER.md) (compiler errors) ·
  [`docs/ERROR-JOURNAL.md`](docs/ERROR-JOURNAL.md) (your error log)

## Environment

- **Device:** Juice · **IDE:** VS Code · **Toolchain:** `rustup` (`rustc`, `cargo`)
- **AI setup:** Continue.dev (OpenRouter, Gemini, Cloudflare Workers AI, OpenCode Zen Free)
- > Use AI for *explanations* and *refactoring suggestions*, not boilerplate.
  > Fighting the borrow checker manually builds the muscle memory (see `docs/ENVIRONMENT.md`).
