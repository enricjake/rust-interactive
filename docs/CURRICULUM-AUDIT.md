# Curriculum Audit — From 30 Days to a Complete 47-Day Course

**Date:** 2026-12-04 · **Auditor:** OpenCode · **Scope:** every `day-*/README.md`,
`src/`, `Cargo.toml`, `STUDY-GUIDE.md`, `quizzes.md`, `docs/`.

## 1. Verdict

The original 30 days were a **solid Book-first foundation**. Days 01–30 mapped
cleanly onto *The Rust Programming Language* Ch 1–21 plus a first pass at async,
serde, and a capstone. As a guided tour of the Book it was complete and unusually
well-instrumented (objectives → pre-read → demo → tasks with acceptance criteria →
stretch → DoD → quiz).

It was **not sufficient as a full Rust course**. Three structural gaps remained:

1. **Language gaps.** Macros, advanced traits/conversions, advanced types,
   GATs/HRTB/variance, const generics, and modern std (`OnceLock`, `LazyLock`,
   `Cow`, let-chains) were either absent or mentioned in one line.
2. **Engineering gaps.** Integration/doc/property tests, benchmarks, workspaces,
   features, build scripts, CI, and dependency auditing were missing. The old
   Day 17 tested only unit tests inside one file; the old Day 23 described Cargo
   but never built a workspace.
3. **Ecosystem gaps.** The course shipped a CLI and a TCP server, but never used
   the crates real Rust services are built from: `thiserror`/`anyhow`, `clap`,
   `regex`, `tracing`, `axum`, `sqlx`, `proptest`, `criterion`.

Fifteen deep-dive days were written to close those gaps. The course was then
**renumbered into one chronological sequence of 47 days**, with the new material
interleaved at the point where it is needed, and a **two-day capstone (46–47)**
added at the end. Nothing was left as an optional appendix.

## 2. What the original repo did well

| Strength | Evidence |
|---|---|
| Book coverage 1:1 | Every chapter 1–21 had a day; pre-read links were accurate. |
| Task-driven | Each day has 5–6 numbered tasks with explicit acceptance criteria. |
| Compiler-error pedagogy | Tasks ask you to predict `E0382`, `E0597`, `E0277` before compiling. |
| Quality gate | `fmt` + `clippy -D warnings` + `test` is enforced per day. |
| Spaced repetition | `STUDY-GUIDE.md` §5 (+1 / +7 / +30 days) is genuinely good practice. |
| Progressive domain | The shipping/warehouse/log domain recurs, so examples build on each other. |
| Honest scope notes | The old Days 19–30 explicitly said what was *not* covered. |

## 3. Final coverage matrix vs the Book

| Book | Final days | Depth | Notes |
|---|---|---|---|
| 1–3 Getting started, types, control flow | 01–03 | Good | — |
| 4 Ownership, references, slices | 04–06 | Good | — |
| 5 Structs | 07 | Good | — |
| 6 Enums / `match` | 08 | Good | — |
| 7 Modules | 09 | Good | — |
| 8 Collections | 10–11 | Good | Day 11 adds `VecDeque`, `BTreeMap`, `HashSet`, `BinaryHeap`, `Cow`, slice algorithms |
| 9 Errors | 12–13 | Good | Day 13 adds `thiserror`/`anyhow` and source chains |
| 10 Generics/traits/lifetimes | 14–16 | Deep | Day 15 conversions/operators; Day 16 GATs, HRTB, variance, const generics, object safety |
| 11 Testing | 17–18 | Deep | Day 18 integration/doc/property tests + Criterion benches |
| 12 minigrep | 19–21 | Good | Day 21 adds `Path`/`PathBuf`, buffered I/O, atomic writes, `regex`/`chrono` |
| 13 Closures/iterators | 22 | Good | — |
| 14 Cargo | 23–25 | Deep | Day 24 macros; Day 25 workspace, features, `build.rs`, profiles |
| 15 Smart pointers | 26 | Good | — |
| 16 Concurrency | 27–28 | Good | — |
| 17 OOP / trait objects | 29 | Good | — |
| 18 Patterns | 30 | Good | — |
| 19.1 `unsafe` | 32 | Good | `MaybeUninit`/`NonNull`/Miri remain stretch |
| 19.2 Advanced traits | 15, 32 | Good | Associated types, supertraits, operator traits |
| 19.3 Advanced types | 16, 32 | Good | `PhantomData`, type aliases, never type |
| 19.4 Macros | 24 | Deep | `macro_rules!` authoring + proc-macro model |
| 19.5 Advanced features | 32 | Good | — |
| 20 Web server | 33–34 | Good | — |
| 21 Capstone | 41–42 | Good | Capstone 1: design + persistence |
| Async (not in the Book) | 35–38 | Deep | Tokio, `Future`/`Pin`/`Stream`, channels/shutdown, `tracing` |
| Ecosystem (not in the Book) | 40, 43–45 | Deep | serde, `axum`, `sqlx`, `clap` |
| Service synthesis (new) | 46–47 | Capstone | Config → store → HTTP, tested in-process |

## 4. Gap analysis by category

### 4.1 Language completeness — **high severity**

| Missing | Why it matters | Final day |
|---|---|---|
| `From`/`Into`/`TryFrom`/`FromStr`, `AsRef`, `Borrow`, `Default`, `Display`, operator traits | This *is* idiomatic Rust API design; every crate uses it | **15** |
| GATs, HRTB (`for<'a>`), variance, const generics, `impl Trait`, object safety, `PhantomData` | Required to read `serde`, `axum`, `sqlx`, `tokio` signatures | **16** |
| `macro_rules!`, repetition, hygiene, `derive`/attribute/function-like proc macros | You cannot read half the ecosystem without macros | **24** |
| `VecDeque`, `BinaryHeap`, `BTreeMap`, `HashSet`, `Cow`, slice algorithms | The Book's collection chapter is deliberately shallow | **11** |
| `Path`/`PathBuf`, `read_dir`, buffered I/O, atomic writes | Every real CLI touches the filesystem | **21** |
| `OnceLock`, `LazyLock`, `Cow`, `Box<str>`, let-chains, `#[expect]`, Edition 2024 changes | The repo targets edition 2024 but never taught it | **31** |
| `Future`, `Pin`, `Poll`, `Stream`, async traits, cancellation safety | Day 35 uses `async` without explaining the machinery | **36** |

### 4.2 Engineering — **high severity**

| Missing | Why it matters | Final day |
|---|---|---|
| `thiserror` + `anyhow`, `source()` chains, context at boundaries | Hand-rolled errors do not scale past one crate | **13** |
| Integration tests (`tests/`), doc tests, `proptest`, `criterion`, coverage | Unit tests alone hide API and invariant bugs | **18** |
| Workspaces, `[workspace.dependencies]`, features, `build.rs`, profiles, MSRV, CI | The difference between a script and a project | **25** |
| `tracing` spans/fields, structured logs, `EnvFilter` | `println!` debugging does not survive production | **38** |

### 4.3 Ecosystem — **medium-high severity**

| Missing | Why it matters | Final day |
|---|---|---|
| `regex` + `chrono` | Log/text processing is the most common Rust scripting task | **21** |
| `axum` routing/extractors/state/middleware/graceful shutdown | The standard async HTTP stack | **43** |
| `sqlx` + SQLite: pool, migrations, CRUD, transactions | Persistence is the next step after Capstone 1's JSON file | **44** |
| `clap` derive, subcommands, validation, env/config, completions | Capstone 1 parses args by hand; real CLIs do not | **45** |
| Service synthesis | Proves the ecosystem days compose | **46–47** |

### 4.4 Deliberately out of scope (documented here, not in the course)

Embedded/`no_std`, GUI (egui/Tauri), game dev (Bevy), gRPC, message queues,
blockchain, advanced WASM, `unsafe` soundness proofs/Miri, and database engines
other than SQLite. These are specialisations, not core Rust.

## 5. What changed

### 5.1 The 15 deep dives

| Final day | Title | Old day | Deps |
|---|---|---|---|
| 11 | Collections & Slice Algorithms | 34 | std |
| 13 | Error Engineering with `thiserror` & `anyhow` | 36 | `thiserror`, `anyhow` |
| 15 | Idiomatic Trait Implementations | 31 | std |
| 16 | Advanced Generics, Lifetimes & Type-Level Rust | 32 | std |
| 18 | Testing in Depth | 37 | `proptest`, `criterion` (dev) |
| 21 | Files, Paths, I/O & Log Parsing | 35 | `regex`, `chrono` |
| 24 | Macros: `macro_rules!` to Proc Macros | 33 | std |
| 25 | Cargo Workspaces, Features & Build Scripts | 38 | workspace |
| 31 | Modern std & Edition 2024 | 39 | std |
| 36 | Async Internals: `Future`, `Pin`, `Stream` | 40 | `tokio`, `futures` |
| 37 | Async Patterns: Channels, Shutdown, Supervision | 41 | `tokio` |
| 38 | Observability with `tracing` | 44 | `tracing`, `tracing-subscriber` |
| 43 | HTTP Services with `axum` | 42 | `axum`, `tokio`, `serde` |
| 44 | Persistence with `sqlx` + SQLite | 43 | `sqlx`, `tokio` |
| 45 | Production CLIs with `clap` | 45 | `clap`, `serde`, `toml` |

### 5.2 The chronological renumbering

The original days were shifted to make room for the deep dives:

| Original | Final | Original | Final |
|---|---|---|---|
| 01–10 | 01–10 | 21 | 29 |
| 11 | 12 | 22 | 30 |
| 12 | 14 | 23 | 32 |
| 13 | 17 | 24 | 33 |
| 14 | 19 | 25 | 34 |
| 15 | 20 | 26 | 35 |
| 16 | 22 | 27 | 39 |
| 17 | 23 | 28 | 40 |
| 18 | 26 | 29 | 41 |
| 19 | 27 | 30 | 42 |
| 20 | 28 | | |

All directory names, `Cargo.toml` package names, `use` paths, README commands,
tracker links, quiz sections, and answer-key entries were updated together.
Each day now has exactly one position in the sequence; there are no
"recommended after" asides.

### 5.3 Capstone 2 (new, Days 46–47)

Capstone 1 (Days 41–42) is the Book-style task-tracker CLI. Capstone 2 is the
production-service synthesis that the ecosystem block was building toward:

- **Day 46 — Service design & data layer.** Typed `Config` (`clap` + env +
  defaults), domain `Task`, typed `StoreError`, SQLite `Store` with schema and
  CRUD, `tracing` initialization, and data-layer tests against in-memory SQLite.
- **Day 47 — Production service.** `main.rs` wires config → tracing → store →
  `axum::serve` with graceful shutdown. The router exposes `/health` and
  `/tasks` CRUD, maps `StoreError` to HTTP status + JSON via `IntoResponse`,
  logs every request (method, path, status, elapsed), and is tested in-process
  with `tower::ServiceExt::oneshot` — no port, no sleep.

This replaces the earlier idea of a "self-directed, optional" synthesis. The
pieces are still isolated in Days 43–45; Days 46–47 put them together.

## 6. How the course was verified

Every day was checked with the repo's own quality gate:

```sh
cargo fmt --check --manifest-path day-XX-name/Cargo.toml
cargo clippy --all-targets --manifest-path day-XX-name/Cargo.toml -- -D warnings
cargo test --manifest-path day-XX-name/Cargo.toml
```

Plus `cargo run` for each demo path, a live `curl` run for the HTTP days, and
`cargo bench --no-run` for Day 18. Days with external crates need network on the
first build (see `docs/ENVIRONMENT.md`). Results are recorded in
`docs/VERIFICATION.md`.

## 7. Remaining risks

- **Time budget.** Deep days run 75–120 min; the Daily Loop assumes 60–90.
  `STUDY-GUIDE.md` calls this out and recommends splitting a deep day across two
  sittings if needed.
- **Crate drift.** Versions are pinned to the major versions available at audit
  time; `Cargo.lock` is gitignored, so a future `cargo build` may pull newer
  minor versions. The code avoids unstable APIs.
- **Async is still hard.** Day 36 explains the machinery but does not build an
  executor from scratch; that remains a stretch goal, not a requirement.
- **No database other than SQLite.** Deliberate: SQLite is the only one that
  runs with zero setup in this repo.
- **Renumbering churn.** The renumber touched every day directory. The quality
  gate and a repository-wide stale-reference sweep were run afterward; see
  `docs/VERIFICATION.md`.

## 8. WS1 audits — 2026-12-24 (strategic-plan implementation)

- **1.2 README depth audit.** Scripted check of all 47 `day-*/README.md`
  files: Objectives, Pre-read, Demo, ≥4 Tasks each with Acceptance,
  Stretch, Definition of Done, Resources — **47/47 pass**. The two thinnest
  days (35, 40) were expanded with verbatim predicted-output blocks from
  real demo runs plus a fifth task each.
- **1.3 Path/link verification.** 337 `--manifest-path` references and 99
  relative Markdown links across 61 Markdown files checked against disk:
  **0 broken** (8 documented placeholders like `day-XX-name` excluded).
- **1.4 Quiz audit.** All 132 MCQ answers (44 sections × 3) independently
  re-derived from question text and compared to the key: **132/132
  correct**, despite the key's heavy `b` skew. Structure clean (3 per
  section; 19/20, 33/34, 41/42 shared). One imprecision found and fixed:
  the Day 37 free-response model answer now states the work-boundary
  discipline explicitly (awaiting handles proves tasks *ended*; the
  boundary check is what proves in-flight work *finished*).

## 9. WS6.4 fresh-eyes review — sign-off 2026-12-24

Read the rewritten `README.md` end-to-end as a learner who has never seen
the repo, then re-checked every cross-reference it makes (§ numbering,
tracker vs STUDY-GUIDE phases, server ports vs AGENTS.md, `logparse`
phase commands vs `logparse/README.md` acceptance lines and
`examples/sample.log` contents — 12 lines, 3 `ERROR`, matches Phase 2's
stated numbers).

Fixes applied during this review:

- Removed a duplicate Day 39 tracker entry; Day 39 is labelled
  "Appendix — optional" consistently in README (§4, tracker), STUDY-GUIDE
  (intro, sequence table, phase table), and `quizzes.md` (heading + intro).
- Free-response quiz questions were initially all inserted before the
  Answer Key (separator-regex miss); relocated into their day sections
  and re-verified positions + Anki export (150 cards: 132 MCQ + 12 FR +
  6 checkpoint).
- Vale lint over the new prose: 1 real error fixed (phrasal adjective);
  remaining vale "errors" are false positives — `!` inside Rust code spans
  (`join!`, `pin!`) tripping the exclamation counter, and the proper noun
  "Comprehensive Rust" tripping the banned-word rule. Warnings are
  stylistic (straight quotes match the pre-existing repo voice).

**Sign-off:** README + STUDY-GUIDE + `logparse/README.md` form a coherent
clone→Day 01→capstone path with no stale pointers (338 manifest-paths +
99 links, 0 broken). CI is written and YAML-valid (49-project matrix) but
**not yet run** — no commit/push has been made (per user instruction to
finalize all improvements before committing); the README CI badge will
first render green after the initial push. Reviewer: OpenCode agent,
2026-12-24.
