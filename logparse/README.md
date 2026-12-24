# logparse — the longitudinal project

One CLI log-analysis tool, grown feature by feature across the whole course.
The daily lessons teach concepts in isolation; `logparse` is where they
compound into one artifact you actually care about. Every build day extends
the **previous phase's completed code** — you never restart from scratch.

The starter code in this directory is the completed **Phase 1** state (the
smallest useful version). Build it yourself from the Phase 1 tasks first;
keep your version under git and tag/branch each phase end-state. Later
phases start from *your* previous phase, with the new feature removed.

## The pitch

`logparse` answers boring-but-real questions about a log file:

- "How many `ERROR` lines since 08:00?" (pattern + time filters)
- "What does the summary look like as JSON for my dashboard?" (formatters)
- "Is the error rate climbing *right now*?" (`--watch`, then `--serve`)

```sh
cargo run --manifest-path logparse/Cargo.toml -- ERROR logparse/examples/sample.log
# 2026-12-24T08:02:44 ERROR database connection failed host=db1 attempt=1
# 2026-12-24T08:03:01 ERROR database connection retry host=db1 attempt=2
# 2026-12-24T08:07:31 ERROR request timeout path=/search ms=3000
# ---
# 3 matching line(s) for "ERROR" in logparse/examples/sample.log
```

`examples/sample.log` ships with the repo so every phase is runnable
immediately. Timestamps are ISO-like (`YYYY-MM-DDTHH:MM:SS`) so plain string
comparison orders them — Phase 2 exploits that on purpose.

## Phase roadmap

| Phase | Build day (after) | Feature added | Concepts forced |
|---|---|---|---|
| 1 | Build 1 (Days 01–07) | Args (`pattern`, `file`), count matching lines | Ownership, `Result`, `std::env::args`, borrowing slices |
| 2 | Build 2 (Days 08–16) | `--since`/`--until` filters, summary `Stats` struct | Enums, structs, methods, `match`, `Option` |
| 3 | Build 3 (Days 17–21) | Output formats: plain / JSON-lines | Traits (a formatter trait), iterators, `Display` |
| 4 | Build 4 (Days 22–25) | `--watch <dir>`: tail new lines, live counts | Threads, `Arc<Mutex<Stats>>`, channels |
| 5 | Build 5 (Days 26–30) | `--serve`: HTTP `/stats` + `/lines?n=` | TCP → HTTP parsing (Day 33 patterns, stdlib only) |
| 6 | Capstone (Days 40, 42–47) | Persistence (`stats.db` via `sqlx`), config file (`clap`/toml), `tracing` logs, graceful shutdown | serde, axum, sqlx, clap — everything |

Rules that keep the project finishable:

- **Stdlib-only through Phase 4.** External crates enter at Phase 5/6, the
  same point the course days introduce them. No `regex` in Phase 1–4.
- **Extend, never restart.** Each phase's starter is the previous phase's
  solution minus the new feature. If a phase task list mentions something
  your code already does, diff against the starter in this repo to find
  where you jumped ahead — then remove it and redo it properly.
- **One feature per phase.** If a phase balloons, cut scope (see below),
  not quality-gate steps.

## What I will NOT build

Scope containment is what prevents abandoned projects. Explicitly out:

- No TUI, no colour output, no progress bars (until a phase teaches them).
- No multi-file globbing, rotation handling, or compression formats.
- No regex patterns before Phase 6 config (substring matching only).
- No database before Phase 6; no config file before Phase 6.
- No daemonising, no `--watch` on directories other than the one file's
  tail in Phase 4, no auth on the Phase 5 HTTP endpoints.
- No rewriting working Phase 1–3 code "properly" in later phases unless a
  task says so. Working code that you understand beats clever code you
  copied.

## Definition of done (every phase)

- [ ] All numbered tasks below pass their Acceptance lines
- [ ] `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
      `cargo test` green; ≥5 tests in `#[cfg(test)]`, growing each phase
- [ ] No `unwrap()` in non-test code
- [ ] Runs against `examples/sample.log` with the exact command in the task
- [ ] Phase end-state committed (own git history / branch), named by phase

---

## Phase 1 — Count and print (Build 1, after Day 07)

Start state: empty `cargo new logparse` (edition 2024). The starter in this
repo is the finished Phase 1 — build yours from scratch, then diff.

1. **Parse args.** Read `std::env::args`; require exactly
   `<pattern> <file>`; otherwise print usage to stderr and exit `2`.
   - Acceptance: wrong arg count exits non-zero and prints usage.
2. **Read once, borrow everywhere.** `fs::read_to_string(path)?` in a
   `run(pattern, path) -> Result<usize, Box<dyn Error>>`; filter
   `contents.lines()` with `line.contains(pattern)`.
   - Acceptance: missing file prints `Error: …` and exits `1` (no panic).
3. **Print + count.** Print each matching line, then
   `{n} matching line(s) for {pattern:?} in {path}`.
   - Acceptance: the `ERROR` example at the top of this README reproduces.

Stretch: accept `--help` printing the same usage with exit `0`.

**What you now know that you didn't:** `main` can return nothing and still
propagate errors cleanly via `?` in a helper; slices borrow instead of
clone, so filtering a file you own costs no copies. `env::args` yields
`String`s you own — pattern and path are values, lines are borrows.

## Phase 2 — Filters and summary stats (Build 2, after Day 16)

Start state: your Phase 1 solution. Add, in order:

1. **Time filters.** Optional `--since <ts>` / `--until <ts>` flags;
   a line passes if its first 19 chars compare `>= since` and `<= until`
   (lexicographic = chronological for this format).
   - Acceptance: `--since 2026-12-24T08:02:00 ERROR …` drops the 08:01
     `WARN` line from a `WARN`+`ERROR` sample; unit test covers both bounds.
2. **Parse level.** Split a line's third whitespace token into an enum
   `Level { Debug, Info, Warn, Error, Other }` (`FromStr` or a small
   parse fn returning `Option<Level>`).
   - Acceptance: unknown levels map to `Other`, never panic.
3. **`Stats` struct + methods.** `total`, `matched`, per-level counts in a
   `HashMap<Level, usize>` or fixed fields; `Stats::new()`, `record(&mut self, …)`,
   `print_summary(&self)`.
   - Acceptance: `ERROR` run on `sample.log` reports `matched=3`,
   `error=3`, `total=12`.
4. **`--level <LEVEL>` filter.** `match` on the parsed enum; invalid level
   string is a usage error (exit 2), not a silent empty result.
   - Acceptance: `--level BOGUS` exits 2; `--level ERROR` ≡ pattern search
     for `ERROR` lines in the sample.

Stretch: `--after <n>` style "last N matches" using `VecDeque`.

**What you now know that you didn't:** enums + `match` turn stringly-typed
log levels into values the compiler can check exhaustively; a `Stats`
struct with methods is where behaviour accumulates instead of `main`
growing branches. CHECKPOINT A lands right after this phase (see below).

## Phase 3 — Formatters and JSON (Build 3, after Day 25)

Start state: your Phase 2 solution **minus any output formatting beyond
plain text prints** (if you improvised JSON in Phase 2, remove it now).

1. **Formatter trait.** `trait Formatter { fn format(&self, stats: &Stats, matches: &[&str]) -> String; }`
   with `PlainFormatter` and `JsonFormatter` impls; `--format plain|json`
   selects via `Box<dyn Formatter>` (Day 29) or an enum dispatch — pick one
   and justify it in a comment.
   - Acceptance: unknown `--format` value exits 2 listing valid values.
2. **JSON-lines matches.** One `{"line": "…"}` object per matching line,
   keys escaped (`\"`, `\\`, control chars). Stdlib only — write the
   escaper yourself.
   - Acceptance: `python3 -m json.tool` (or `jq`) parses every output line;
     a test feeds a line containing `"` and `\` and asserts the escaped form.
3. **JSON summary.** A final `{"summary": true, "total": …, "matched": …}`
   object (or nested `summary` key — pick one shape, document it).
   - Acceptance: `jq .summary` on `--format json` output shows the Phase 2
     numbers for `sample.log`.

Stretch: implement `Display` for `Stats` so `println!("{stats}")` prints the
plain summary; make `PlainFormatter` delegate to it.

**What you now know that you didn't:** a trait with two impls is the
seam where "print it" becomes "format it any way"; manual JSON escaping
teaches exactly what serde will later do for you in Phase 6 (Day 40).

## Phase 4 — Watch mode (Build 4, after Day 30)

Start state: your Phase 3 solution. Now `logparse` stays running.

1. **Tail loop.** `--watch` keeps the file open / re-reads appended bytes
   every 500 ms (poll `metadata().len()` or seek to last offset) and feeds
   only *new* complete lines through the Phase 2–3 pipeline.
   - Acceptance: in terminal A run `--watch ERROR sample-copy.log`; append
     an `ERROR` line in terminal B; the count updates within ~1 s, and
     re-running does not recount old lines.
2. **Shared stats.** Move `Stats` behind `Arc<Mutex<Stats>>`; the tail
   thread records, the main thread prints a summary on `Ctrl-C` (via a
   channel/second thread — no signal-handling crate yet).
   - Acceptance: no `unwrap()` on lock poisoning in non-test code; a unit
     test drives two threads recording into one `Arc<Mutex<Stats>>`.
3. **Channel of matches.** Tail thread sends each matching line over
   `std::sync::mpsc` to a printer thread that applies the Phase 3 formatter.
   - Acceptance: `--format json --watch` emits valid JSON-lines live.

Stretch: rotate-safe tail (if file shrinks, reset offset to 0 — Day 21
atomic-write patterns are the model).

**What you now know that you didn't:** `Arc<Mutex<T>>` is the standard
answer to "threads sharing mutable state", and channels decouple
producing lines from formatting them. The borrow checker forced both
designs before any deadlock could be reasoned about.

## Phase 5 — Serve HTTP from stdlib (Build 5, after Day 38)

Start state: your Phase 4 solution **without** `--watch` running by
default. Add `--serve <addr>` (e.g. `127.0.0.1:7878`).

1. **Raw TCP HTTP/1.1.** `TcpListener`, read one request, parse method +
   path, respond `HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n<body>`
   (reuse the Day 33 single-threaded server shape; thread-per-connection
   from Day 34 is acceptable, a pool is a stretch).
   - Acceptance: `curl localhost:PORT/stats` returns the Phase 2 numbers
     as JSON; unknown path returns `404` with a JSON error body.
2. **Endpoints.**
   - `GET /stats` → `{"total":12,"matched":3,"levels":{"ERROR":3,…}}`
   - `GET /lines?n=3` → last *n* matching lines as a JSON array.
   - Acceptance: `curl localhost:PORT/lines?n=2` returns exactly the last
     two `ERROR` lines of `sample.log` as parseable JSON.
3. **Keep CLI mode.** Without `--serve`, behaviour is Phase 3 exactly.
   - Acceptance: Phase 3 acceptance commands still pass unchanged.

Stretch: `GET /health` → `ok` (Day 43/47 style); handle `n` missing/invalid
with `400` instead of panicking.

**What you now know that you didn't:** HTTP is a text protocol over TCP —
parsing it by hand once makes axum's extractors in Phase 6 read as
convenience, not magic. CHECKPOINT B (post-Day 30) and C (post-Day 38)
bracket this phase: your thread/channel and async vocabulary gets a
consolidation pass here.

## Phase 6 — Capstone: a real service (Days 40–47)

Start state: your Phase 5 solution. This phase mirrors Day 46–47's
architecture; read those days first. External crates now allowed:
`serde`, `serde_json`, `clap` (+ `toml` config), `sqlx` (SQLite), `axum`,
`tokio`, `tracing` + `tracing-subscriber`, `thiserror`.

1. **Typed config.** `clap` derive struct (`--database`, `--bind`,
   `--pattern`, `--log-file`) with env-var and `logparse.toml` fallbacks;
   invalid config fails fast with a clap error, never a half-start.
   - Acceptance: `--help` lists every option; a bad port exits non-zero.
2. **Persistence.** `StatsStore` (sqlx + SQLite, `stats.db`): table
   `snapshots(id, taken_at, total, matched, levels_json)`; every `--serve`
   `--format json` run and every `/stats` snapshot endpoint records a row;
   `GET /history` returns recent rows.
   - Acceptance: restart the service; `/history` still shows prior rows.
3. **axum router.** Replace raw TCP with axum: same `/stats`, `/lines`,
   `/health`, `/history` routes via extractors + `Json` responses; typed
   `StoreError` → HTTP status mapping (`IntoResponse`, Day 47 style).
   - Acceptance: in-process `oneshot` tests (no port) cover `/stats` and
     the error mapping; `curl` against the live server matches Phase 5.
4. **Observability + shutdown.** `tracing` spans for request handling with
   `method`/`path`/`status` fields; `RUST_LOG` control; graceful shutdown
   on `Ctrl-C` finishing in-flight requests (Day 37/47 patterns).
   - Acceptance: `Ctrl-C` prints a shutdown line and exits `0`;
     `RUST_LOG=warn` suppresses info logs.

Stretch: `POST /record` accepts a JSON log line and updates stats live
(the Day 43 items pattern); add a migration file instead of `CREATE TABLE IF NOT EXISTS`.

**What you now know that you didn't:** the same features you built by hand
in Phases 1–5 — args, filters, formatters, threads, HTTP — swap one-for-one
onto production crates. That swap, done knowingly, is the whole course in
one diff.

---

## Checkpoints (consolidation, not new features)

Defined fully in `STUDY-GUIDE.md` §4; they live here because `logparse` is
the artifact you consolidate *on*:

- **CHECKPOINT A — after Day 16 / Phase 2.** Re-do any failed Day 04–06
  task from memory; review `docs/ERROR-JOURNAL.md` entries; redo Days
  14–16 quizzes; complete one skipped Stretch goal.
- **CHECKPOINT B — after Day 30 / Phase 4.** Rebuild the minigrep (Day 20)
  from `cargo new`; redo Days 27–28 quizzes; review journal `Send`/`Sync`
  entries against the ERROR-DECODER causes.
- **CHECKPOINT C — after Day 38 / Phase 5.** Convert one blocking piece
  (watch tail or serve loop) to async on paper — justify or reject async
  with the Day 35–37 vocabulary; redo Days 35–38 quizzes.
