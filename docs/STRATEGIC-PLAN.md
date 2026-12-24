# Strategic Plan — Optimal Rust Learning Repo

**For:** coding agents executing this plan.
**Repo:** `rust-interactive` — currently a 47-day chronological course. This plan
restructures it into a **12-week / ~57-session course** built around one
longitudinal project.

**Read `AGENTS.md` first** for repo conventions: days are standalone Cargo
projects (edition 2024), quality gate = `cargo fmt --check` +
`cargo clippy --all-targets -- -D warnings` + `cargo test`, `target/` and
`Cargo.lock` are gitignored, no `unwrap()` in non-test code, educational
comments explain *why*.

---

## 1. Why this design (research basis)

Sources: the Rust Book ecosystem, Rustlings, Google Comprehensive Rust,
Codecrafters-style project pedagogy, OOPSLA 2023 study on ownership
misconceptions, practitioner retrospectives ("four months of Rust",
"Starting Rust in 2025").

- **The Rust curve is spiky**: easy start → ownership wall → lifetimes wall →
  async + `Send`/`Sync` wall. Rigid daily pacing causes cliff-falls; the
  course needs consolidation days after each wall.
- **Reading alone produces copy-paste zombies.** Narrative + drills + a
  project you care about, in rotation, is what retains.
- **Projects must be small, finishable, and force exactly one hard idea.**
  Scope containment ("what I will NOT build") is what prevents abandoned
  projects.
- **Compiler errors are the real curriculum.** Learners live inside rustc
  output; error-reading must be taught explicitly.
- **Realistic timeline is ~3–4 months part-time.** "47 days" is a lesson
  count, not a calendar.

## 2. The design

Keep all 47 lesson days (the syllabus is already good). Restructure the
*container*:

- **47 lesson days** (concepts, drills, quizzes — unchanged pedagogy)
- **+10 build days** (project-only sessions, no new concepts) inserted after
  each learning wall
- **1 longitudinal project** (`logparse`) grown across all phases
- **3 consolidation checkpoints** explicitly after lifetimes, concurrency,
  and async walls
- **Error journal** as a first-class artifact

Total: ~57 sessions over ~12 weeks at 60–90 min each.

### Weekly map

| Weeks | Sessions | Content | Build day after |
|---|---|---|---|
| 1–2 | Days 01–07 + Build 1 | Syntax → ownership → borrowing → structs | CLI calculator/number-guessing |
| 3–4 | Days 08–16 + Build 2 | Enums → traits → generics → lifetimes | Todo CLI with JSON persistence |
| 5 | Days 14–16 consolidation + **CHECKPOINT A** | Lifetimes wall: re-do failed tasks, error journal review | — |
| 6 | Days 17–21 + Build 3 | Testing → minigrep ×2 → files | minigrep clone |
| 7 | Days 22–25 + Build 4 | Iterators → Cargo → macros → workspaces | Extend minigrep → log-analysis tool |
| 8 | Days 26–30 + Build 5 + **CHECKPOINT B** | Smart pointers → threads → shared state → OOP → patterns | Parallel file hasher / work-stealing toy |
| 9–10 | Days 31–38 + Build 6 + **CHECKPOINT C** | Modern std → unsafe → TCP → async internals → tracing | TCP chat → async echo → HTTP fetcher |
| 11 | Days 40, 42–45 + Build 7 | Serde → capstone-build → axum → sqlx → clap (Day 39 FFI/WASM moves to appendix) | REST API + SQLite |
| 12 | Days 41, 46–47 | Capstone design + full service | `logparse` capstone: HTTP service |

Day 39 (`day-39-ffi-wasm`) moves to an **appendix** — it's a survey that
interrupts production-ecosystem momentum before the capstones. Keep the day;
relabel as optional/appendix in README, STUDY-GUIDE, quizzes index.

## 3. Workstreams

Each WS is independently assignable. Every task lists files + acceptance.
Do them in order within a WS; WSs may run in parallel except where noted.

### WS0 — Commit & CI (do first)

| # | Task | Acceptance |
|---|------|------------|
| 0.1 | Commit the current working tree: 47-day expansion, artifact cleanup, `docs/STRATEGIC-PLAN.md`. Never commit `target/`/`Cargo.lock`. | `git status` clean |
| 0.2 | `.github/workflows/ci.yml`: matrix over `day-*` + `guessing_game`; per day run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`. Day 25 uses `--workspace`. Skip live-server demos in CI. | CI green; badge in README |
| 0.3 | `LICENSE` (MIT) + `CONTRIBUTING.md` (how to add/fix a day, quality gate, PR rules). | Files exist; CONTRIBUTING references AGENTS.md |

### WS1 — Content audit (parallel with WS0)

| # | Task | Acceptance |
|---|------|------------|
| 1.1 | Re-run quality gate on all 47 days; refresh `docs/VERIFICATION.md` (date, toolchain, results). | Table reflects fresh run |
| 1.2 | README depth audit: every `day-*/README.md` must have Objectives, Pre-read, Demo w/ predicted output, ≥4 Tasks each with Acceptance, Stretch, DoD, Resources. Expand thin days (Day 35 known-thin). | All 47 pass checklist |
| 1.3 | Verify every `--manifest-path` and relative link resolves. | Zero broken paths |
| 1.4 | Quiz audit: one quiz per day (19/20, 33/34, 41/42 shared); independently re-derive every answer-key entry. | Audit note appended to `docs/CURRICULUM-AUDIT.md` |

### WS2 — The flagship change: `logparse` longitudinal project

Create `logparse/` — a single Cargo project (edition 2024, stdlib-only until
Phase 4) that grows one feature per phase. This is the highest-impact change:
it converts isolated daily exercises into one compounding artifact.

**Project spec — `logparse`: a CLI log-analysis tool.**

| Phase | Sessions | Feature added | Concepts forced |
|---|---|---|---|
| 1 | Build 1 | Parse args (`pattern`, `file`), count matching lines | ownership, `Result`, `std::env::args` |
| 2 | Build 2 | `--since/--until` filters, summary stats struct | enums, structs, methods, `match` |
| 3 | Build 3 | Output formats: plain / JSON-lines | traits (`Display`-like formatter trait), iterators |
| 4 | Build 4 | `--watch <dir>`: tail new lines, live counts | threads, `Arc<Mutex<Stats>>`, channels |
| 5 | Build 5 | `--serve`: HTTP endpoint `/stats` + `/lines?n=` | TCP→HTTP parsing, then `axum` in Phase 6 |
| 6 | Capstone | Persistence (`stats.db` via sqlx), config file (clap/toml), `tracing` logs, graceful shutdown | everything |

**Per-phase deliverables (each is a build-day README + starter state):**

| # | Task | Files | Acceptance |
|---|------|-------|------------|
| 2.1 | Scaffold `logparse/` with Phase 1 starter code + `logparse/README.md` (pitch, phase roadmap table, "definition of done" + "what I will NOT build" list). | `logparse/` | `cargo run --manifest-path logparse/Cargo.toml -- ERROR app.log` works on a sample log |
| 2.2 | Phase 2 build-day README + tasks (filters, stats). Starter code = Phase 1 *solution* state minus the feature. | `logparse/README.md`, `logparse/src/` | Tasks have acceptance criteria; starter lacks the feature |
| 2.3 | Phase 3 build-day: formatter trait + JSON output. | same | `--format json` emits valid JSON-lines |
| 2.4 | Phase 4 build-day: `--watch` with threads + `Arc<Mutex>`. | same | Appending to a watched file updates counts live |
| 2.5 | Phase 5 build-day: `--serve` HTTP (raw TCP first — reuse Day 33 patterns; axum version in Phase 6). | same | `curl localhost:PORT/stats` returns JSON |
| 2.6 | Phase 6 capstone spec: sqlx persistence + clap config + tracing + graceful shutdown (mirrors Day 47 architecture). | `logparse/README.md` | Full spec; depends on Days 43–45 |
| 2.7 | "Stuck?" escalation ladder in STUDY-GUIDE: compiler → Book → Rustlings → community → AI-with-artifacts; 24-hour rule before asking for solutions. | `STUDY-GUIDE.md` | Section exists |

**Design rules for `logparse`:**
- Starter code for each phase must be the *previous phase's completed state*
  minus the new feature — learners always extend real code, never restart.
- Every phase README ends with "What you now know that you didn't" — the
  conceptual payoff, not just the feature list.
- Keep it stdlib-only through Phase 4; external crates only from Phase 5/6
  (matches repo dependency policy).
- Provide `logparse/examples/sample.log` so every phase is runnable immediately.

### WS3 — Restructure docs around the 12-week arc

| # | Task | Files | Acceptance |
|---|------|-------|------------|
| 3.1 | Rewrite root `README.md` as the study guidebook: (1) who/what/prereqs + honest ~4-month timeline, (2) "The One Big Idea" narrative, (3) mental models taught before syllabus, (4) phase table → 12-week map with build days, (5) how to use repo, (6) learning-map diagram, (7) FAQ + error decoder link, (8) progress tracker, (9) resources. ~400–600 lines. | `README.md` | All 9 sections; every day linked; links resolve |
| 3.2 | Write `docs/ERROR-DECODER.md`: E0382, E0502, E0597, E0596, E0277 + `Send`/`Sync` and `Pin` confusion — each: meaning, why Rust rejects it, canonical fix, which day teaches it. | `docs/` (new) | Entries verified against real compiler output |
| 3.3 | Move Day 39 to appendix: update README phase table, STUDY-GUIDE sequence table + weekly rhythm, quizzes.md header note. | README, STUDY-GUIDE, quizzes.md | Day 39 labeled "Appendix (optional)" everywhere; no broken ordering |
| 3.4 | Add consolidation-day specs: CHECKPOINT A (after Day 16), B (after Day 30), C (after Day 38) — each a README section in the relevant build-day doc: re-do failed tasks, error-journal review, phase quiz redo, one skipped stretch goal. | `logparse/README.md` + STUDY-GUIDE | Three checkpoints defined with concrete activities |
| 3.5 | Error journal template `docs/ERROR-JOURNAL.md`: table (date, E-code, snippet, what I thought, what compiler said, fix, day ref) + instructions. | `docs/` (new) | Template copyable; linked from STUDY-GUIDE Daily Loop |

### WS4 — Quiz upgrade

| # | Task | Files | Acceptance |
|---|------|-------|------------|
| 4.1 | Hide answers: wrap Answer Key entries in `<details>` per day (or split into `quizzes/` dir — pick one, apply consistently). | `quizzes.md` | Answers require explicit expand |
| 4.2 | Add 1–2 free-response questions on hard days: 04–06, 14–16, 27–28, 35–38 (+ checkpoint quizzes at A/B/C). | `quizzes.md` | Hard days have constructed-response items; key covers them |
| 4.3 | Anki export: `scripts/export_anki.sh` (or .py) converting quizzes.md → `.tsv` (front/back/tag=day). | `scripts/` (new) | Produces valid Anki-importable TSV |

### WS5 — Progress mechanics

| # | Task | Files | Acceptance |
|---|------|-------|------------|
| 5.1 | `scripts/check_progress.sh`: parses `day-*/README.md` DoD checkboxes + runs quality gate; reports per-day status + overall %. | `scripts/` (new) | Runs from repo root; 47-day report |
| 5.2 | `progress-template.md`: tracker with date/streak columns. | root or `docs/` | Linked from README tracker section |

### WS6 — Polish & release

| # | Task | Files | Acceptance |
|---|------|-------|------------|
| 6.1 | README badges (CI, license, edition). | `README.md` | Render correctly |
| 6.2 | `docs/CHEAT-SHEET.md`: one-page reference — ownership rules, trait selection, error-handling decision tree, async vocab. Every item links to its day. | `docs/` (new) | ≤1 printed page |
| 6.3 | Cross-link sweep: new files referenced from README/STUDY-GUIDE/AGENTS.md. | docs | No stale pointers |
| 6.4 | Fresh-eyes review: read README as a learner who's never seen the repo. Fix confusion. Sign off in `docs/CURRICULUM-AUDIT.md`. | all | Reviewer sign-off recorded |

## 4. Sequencing

```
Phase A (week 1):  WS0 commit+CI  ──┐
                   WS1 audit      ──┤ parallel
Phase B (weeks 2–3): WS3 docs restructure (needs WS1.2)
                     WS4 quizzes (needs WS1.4)
                     WS5 progress (needs WS0.1)
Phase C (weeks 3–5): WS2 logparse project (needs WS1.1; largest WS — start early)
Phase D (week 5+):  WS6 polish (needs WS2+WS3+WS4)
```

**Critical path:** WS1 → WS3 → WS6. WS2 is the biggest workstream — begin it as
soon as WS1.1 lands, since it depends only on verified-green code.

## 5. Guardrails

1. **Never weaken pedagogy.** No answer leaks, no skipping the quality gate,
   no `unwrap()` in non-test code.
2. **Verify, don't assume.** Every command path, link, quiz answer checked
   against the real repo.
3. **One WS per PR.** Small diffs; commit messages reference the WS number.
4. **Preserve voice.** Direct, terse, encouraging; no marketing prose.
5. **Offline-first.** Stdlib-only days must run without network.
6. **Renumbering rule** (AGENTS.md): never insert a day out of order; append
   or renumber with a full cross-reference sweep. Build days live in
   `logparse/README.md`, NOT as new `day-XX` dirs — the 47-day sequence stays
   intact.
7. **`logparse` starter states must not contain the feature being taught** —
   audit each phase's starter against its task list.

## 6. Success metrics

- CI green on all 47 days + `guessing_game` + `logparse`.
- A new learner can go clone → Day 01 → capstone using only README +
  STUDY-GUIDE + `logparse/README.md`.
- Every learning wall (lifetimes, concurrency, async) is followed by a
  consolidation checkpoint and a build day.
- Quiz answers require an explicit click; hard days include constructed
  response.
- `git diff` against solutions yields a per-phase learning artifact.
- README states the honest timeline (~4 months part-time) up front.

## 7. Implementation status — 2026-12-24

Implemented in the working tree (nothing committed yet — user instruction:
finalize all improvements first, commit afterwards; suggested split is one
commit per WS below):

| WS | Status | Evidence |
|---|---|---|
| WS0.1 | Baseline staged state understood (47-day expansion uncommitted); `.gitignore` + root `/static/` artifact exclusion added | `git status` clean *after* the pending commit; no `target/`/`Cargo.lock` additions |
| WS0.2 | `.github/workflows/ci.yml` (49-project matrix, Day 25 `--workspace`, no live servers) | YAML validated; matrix == on-disk Cargo projects (49). **CI green pending first push** (badge in README) |
| WS0.3 | `LICENSE` (MIT) + `CONTRIBUTING.md` referencing `AGENTS.md` | Files exist |
| WS1.1 | Fresh gate 2026-12-24: 48/48 projects PASS fmt+clippy+test; demos verified (Day 45 `--help`, guessing_game piped stdin) | `docs/VERIFICATION.md` refreshed same-day |
| WS1.2 | 47/47 day READMEs pass depth checklist; Days 35/40 expanded (predicted output + Task 5) | audit script output in CURRICULUM-AUDIT §8 |
| WS1.3 | 338 manifest-paths + 99 links checked, 0 broken | §8 |
| WS1.4 | Quiz key independently re-derived: 132/132 correct; Day 37 model precision fixed | §8 |
| WS2 | `logparse/` Phase 1 starter (fmt/clippy clean, 6 tests, sample run = 3 ERROR matches) + full Phase 1–6 build-day specs, NOT-build list, checkpoints. Assumption: Phases 2–6 are specified tasks (code grows per phase from the learner's Phase 1), per §5.7 starter-state rule | `logparse/README.md`, `examples/sample.log` |
| WS3 | README rewritten (9 sections, 12-week map, mermaid learning map, FAQ, tracker, badges); `ERROR-DECODER.md` (all snippets compiled live, rustc 1.98.0); `ERROR-JOURNAL.md`; Day 39 appendix everywhere; checkpoints in STUDY-GUIDE §4 + logparse README; stuck ladder in STUDY-GUIDE §6 | §6 of README; STUDY-GUIDE; docs/ |
| WS4 | Answers hidden in per-day `<details>` (47 blocks); FR questions Days 04–06, 14–16, 27–28, 35–38 + Checkpoint A/B/C quizzes; `scripts/export_anki.sh` → 150-card valid TSV | `quizzes.md`, `scripts/` |
| WS5 | `scripts/check_progress.sh` (DoD rollup 184 boxes/47 days; `--gate` runs full gate) + `docs/progress-template.md` linked from README §8 | both run clean |
| WS6 | Badges in README; `docs/CHEAT-SHEET.md`; AGENTS.md cross-links; fresh-eyes sign-off | CURRICULUM-AUDIT §9 |

Success-metric gaps vs §6: CI-green and push/PR state are pending the
commit step (deliberately deferred per above). Everything else is verified
in-tree as of 2026-12-24.
