# AGENTS.md

## Project

Rust learning repo: a **chronological 47-day course** (Days 01–47), plus a
`guessing_game/` bonus (Book Ch. 2). The course interleaves the Book chapters
with language, engineering, and ecosystem deep dives, and ends with two
capstones (Days 41–42 and 46–47).

## Structure

- `day-XX-name/` — mostly independent Cargo projects (each has `Cargo.toml` +
  `src/main.rs` + `README.md`)
  - `README.md` per day: objectives, pre-read, demo, numbered tasks with
    acceptance criteria, stretch goals, Definition of Done
  - Day 20 adds `src/config.rs` + `src/search.rs` (multi-file minigrep)
  - Days 13, 18, 46, 47 are lib + bin crates (`src/lib.rs` + `src/main.rs`)
  - Day 18 adds `tests/api.rs`, `tests/properties.rs`, `benches/parse.rs`
  - Day 47 adds `tests/api.rs` (in-process `oneshot` router tests)
  - Day 25 is the one **workspace**: root package `day-25-cargo-workspaces` +
    member `core/` (`day-25-core`), with `build.rs` and a `verbose` feature
- `STUDY-GUIDE.md` — Daily Loop, quality gate, 47-day phase table, mastery checklist, 12-week build/checkpoint rhythm, stuck ladder
- `quizzes.md` — daily quiz questions + hidden answer key (Days 01–47, `<details>`), free-response on hard days, checkpoint quizzes A/B/C; Day 39 = appendix (optional)
- `logparse/` — longitudinal project (Phases 1–6 specified in its README; Phase 1 starter in `src/main.rs`, `examples/sample.log`); build days live here, NOT as new `day-XX` dirs
- `scripts/check_progress.sh` — per-day DoD rollup (`--gate` also runs the quality gate); `scripts/export_anki.sh` — quizzes → Anki TSV; `scripts/prepare_book.py` — generates the mdBook source tree for the Pages site (injects Playground widgets via `scripts/playground_manifest.py`); `scripts/check_starters.py` — CI gate compiling every injected starter; `scripts/verify_playground.py` — manual live check against play.rust-lang.org (never in CI)
- `site/` — mdBook config (`book.toml`, `custom.css/js` progress+storage, `playground.js` in-page runner); generated `book-src/` + `book/` are gitignored; deployed by `.github/workflows/pages.yml` to https://enricjake.github.io/30-Days-Rust/
- `.github/workflows/ci.yml` — quality-gate matrix over all `day-*` + `guessing_game` + `logparse` (Day 25 `--workspace`; live servers never started)
- `LICENSE` (MIT), `CONTRIBUTING.md` — repo license + how to add/fix a day
- `docs/CURRICULUM-AUDIT.md` — gap analysis, renumbering map, capstone design, WS1 audit results
- `docs/INTERACTIVE.md` — in-page Playground runner: tiers, persistence schema, fallbacks, self-host path
- `docs/VERIFICATION.md` — recorded quality-gate results for every day
- `docs/STRATEGIC-PLAN.md` — the 12-week restructure plan (WS0–WS6)
- `docs/ERROR-DECODER.md` — E0382/E0502/E0597/E0596/E0277 + Send/Sync + Pin, verified against real rustc output
- `docs/ERROR-JOURNAL.md` — copyable error-journal template (linked from STUDY-GUIDE Daily Loop)
- `docs/CHEAT-SHEET.md` — one-page reference; every item links to its day
- `docs/progress-template.md` — copyable date/streak progress tracker
- `docs/ENVIRONMENT.md` — dev environment notes

## Commands

Run a single day's project:
```
cargo run --manifest-path day-07-structs-methods/Cargo.toml
```

Quality gate (required green for every day):
```
cargo fmt --check --manifest-path <day>/Cargo.toml
cargo clippy --all-targets --manifest-path <day>/Cargo.toml -- -D warnings
cargo test --manifest-path <day>/Cargo.toml
```

Day 25 workspace variants:
```
cargo clippy --workspace --all-targets --manifest-path day-25-cargo-workspaces/Cargo.toml -- -D warnings
cargo test --workspace --manifest-path day-25-cargo-workspaces/Cargo.toml
```

Special cases:
- `logparse/` (longitudinal project): `cargo run --manifest-path logparse/Cargo.toml -- ERROR logparse/examples/sample.log`; stdlib-only through Phase 4, external crates only in Phase 6 spec
- Progress/quiz tooling: `scripts/check_progress.sh` (add `--gate` to also run fmt/clippy/test per day), `scripts/export_anki.sh [out.tsv]`
- Days 19/20 minigrep: `cargo run --manifest-path day-20-minigrep-refactor/Cargo.toml -- <query> <file>`; `IGNORE_CASE=1` enables case-insensitive search
- Days 33/34/43 servers: `cargo run` alone prints a demo and exits; pass `-- --serve` to listen (ports 7878, 7879, 3000)
- Day 47 serves by default: `cargo run --manifest-path day-47-capstone-service/Cargo.toml -- --database /tmp/tasks.db --bind 127.0.0.1:3000`
- Day 18: `cargo test` runs unit + integration + doc + property tests; one test is `#[ignore]`d (run with `-- --ignored`); `cargo bench` runs Criterion
- Day 43: tests use `tower::ServiceExt::oneshot` (no port)
- Days 44/46: create SQLite databases; Day 44 uses a temp file, Day 46 defaults to in-memory for the demo
- Day 47: creates the SQLite file named by `--database`; `Ctrl-C` triggers graceful shutdown
- External crates need network on first build: Days 13, 18, 21, 35–38, 40, 42–47
  (every other day is stdlib-only; Day 25's only dependency is the local `core` member)

No repo-wide workspace (except Day 25's self-contained one), CI, or shared
linter/formatter config exists.

## Conventions

- Rust edition: 2024
- Days are strictly ordered `day-01-…` through `day-47-…`; new material must be
  inserted by renumbering and updating every cross-reference, or appended as a
  new final day — do not leave an out-of-order "recommended after" appendix
- New days follow the pattern `day-XX-kebab-case-name/` with a `src/main.rs` entry point
- Code is educational/explanatory; comments explain Rust concepts
- Each day's `#[cfg(test)]` module has ≥5 tests; no `unwrap()` in non-test code
- Dependencies: stdlib-only except:
  - `day-13-error-engineering` — `thiserror`, `anyhow`
  - `day-18-testing-in-depth` — `proptest`, `criterion` (dev)
  - `day-21-files-paths-io` — `regex`, `chrono`
  - `day-25-cargo-workspaces` — path dependency on `day-25-core`
  - `day-35-async-tokio` — `tokio`
  - `day-36-async-internals` — `tokio`, `futures`
  - `day-37-async-patterns` — `tokio`
  - `day-38-tracing-observability` — `tracing`, `tracing-subscriber`, `tokio`
  - `day-40-serde-json`, `day-42-capstone-build` — `serde`, `serde_json`
  - `day-43-axum-http-service` — `axum`, `tokio`, `serde` (+ dev: `tower`, `http-body-util`, `serde_json`)
  - `day-44-sqlx-persistence` — `sqlx`, `tokio`
  - `day-45-clap-cli` — `clap`, `serde`, `toml`
  - `day-46-capstone-service-design` — `clap`, `serde`, `sqlx`, `thiserror`, `tokio`, `tracing`, `tracing-subscriber`
  - `day-47-capstone-service` — `axum`, `clap`, `serde`, `sqlx`, `thiserror`, `tokio`, `tracing`, `tracing-subscriber` (+ dev: `tower`, `http-body-util`, `serde_json`)
  - `guessing_game` — `rand`
- Build artifacts (`target/`, `Cargo.lock`) are gitignored — never commit them
