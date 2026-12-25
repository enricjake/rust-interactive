# Verification — Days 01–47

**Date:** 2026-12-24 · **Toolchain:** `rustc 1.98.0`, `cargo 1.98.0` · **Edition:** 2024

Every day in the chronological course was checked with the repo's quality gate:

```sh
cargo fmt --check --manifest-path <day>/Cargo.toml
cargo clippy --all-targets --manifest-path <day>/Cargo.toml -- -D warnings
cargo test --manifest-path <day>/Cargo.toml
```

Day 33 was checked with `--workspace` for both clippy and tests. The test column
sums every `test result: ok` line (unit + lib + integration + doc). Results:

| Day | Project | fmt | clippy | tests | Demo |
|---|---|---|---|---|---|
| 1 | `day-01-hello-world` | ✅ | ✅ | 6 passed | ✅ |
| 2 | `day-02-variables-types` | ✅ | ✅ | 8 passed | ✅ |
| 3 | `day-03-functions-control-flow` | ✅ | ✅ | 9 passed | ✅ |
| 4 | `day-04-ownership` | ✅ | ✅ | 6 passed | ✅ |
| 5 | `day-05-references-borrowing` | ✅ | ✅ | 7 passed | ✅ |
| 6 | `day-06-slices-evaluation` | ✅ | ✅ | 7 passed | ✅ |
| 7 | `day-07-structs-methods` | ✅ | ✅ | 6 passed | ✅ |
| 8 | `day-08-enums-matching` | ✅ | ✅ | 6 passed | ✅ |
| 9 | `day-09-modules` | ✅ | ✅ | 7 passed | ✅ |
| 10 | `day-10-collections` | ✅ | ✅ | 7 passed | ✅ |
| 11 | `day-26-collections-algorithms` | ✅ | ✅ | 9 passed | ✅ |
| 12 | `day-11-error-handling` | ✅ | ✅ | 9 passed | ✅ |
| 13 | `day-27-error-engineering` | ✅ | ✅ | 9 passed | ✅ |
| 14 | `day-12-generics-traits-lifetimes` | ✅ | ✅ | 9 passed | ✅ |
| 15 | `day-28-idiomatic-traits` | ✅ | ✅ | 8 passed | ✅ |
| 16 | `day-29-advanced-generics-lifetimes` | ✅ | ✅ | 8 passed | ✅ |
| 17 | `day-13-testing` | ✅ | ✅ | 12 passed (+1 ignored) | ✅ |
| 18 | `day-30-testing-in-depth` | ✅ | ✅ | 16 passed (+1 ignored) | ✅ |
| 19 | `day-14-minigrep` | ✅ | ✅ | 7 passed | ✅ |
| 20 | `day-15-minigrep-refactor` | ✅ | ✅ | 14 passed | ✅ |
| 21 | `day-31-files-paths-io` | ✅ | ✅ | 7 passed | ✅ |
| 22 | `day-16-closures-iterators` | ✅ | ✅ | 9 passed | ✅ |
| 23 | `day-17-cargo-crates` | ✅ | ✅ | 8 passed | ✅ |
| 24 | `day-32-macros` | ✅ | ✅ | 8 passed | ✅ |
| 25 | `day-33-cargo-workspaces` | ✅ | ✅ (workspace) | 7 passed | ✅ |
| 26 | `day-18-smart-pointers` | ✅ | ✅ | 8 passed | ✅ |
| 27 | `day-19-concurrency-threads` | ✅ | ✅ | 8 passed | ✅ |
| 28 | `day-20-shared-state` | ✅ | ✅ | 8 passed | ✅ |
| 29 | `day-21-oop-features` | ✅ | ✅ | 6 passed | ✅ |
| 30 | `day-22-patterns-matching` | ✅ | ✅ | 7 passed | ✅ |
| 31 | `day-34-modern-std-edition` | ✅ | ✅ | 9 passed | ✅ |
| 32 | `day-23-advanced-unsafe` | ✅ | ✅ | 10 passed | ✅ |
| 33 | `day-24-web-server-single` | ✅ | ✅ | 9 passed | ✅ (tests; live run see Extra checks) |
| 34 | `day-25-web-server-multithread` | ✅ | ✅ | 6 passed | ✅ (tests; live run see Extra checks) |
| 35 | `day-37-async-tokio` | ✅ | ✅ | 6 passed | ✅ |
| 36 | `day-38-async-internals` | ✅ | ✅ | 7 passed | ✅ |
| 37 | `day-39-async-patterns` | ✅ | ✅ | 8 passed | ✅ |
| 38 | `day-40-tracing-observability` | ✅ | ✅ | 5 passed | ✅ |
| 39 | `day-35-ffi-wasm` | ✅ | ✅ | 7 passed | ✅ |
| 40 | `day-36-serde-json` | ✅ | ✅ | 7 passed | ✅ |
| 41 | `day-44-capstone-design` | ✅ | ✅ | 9 passed | ✅ |
| 42 | `day-45-capstone-build` | ✅ | ✅ | 9 passed | ✅ |
| 43 | `day-41-axum-http-service` | ✅ | ✅ | 5 passed | ✅ (tests; live run see Extra checks) |
| 44 | `day-42-sqlx-persistence` | ✅ | ✅ | 6 passed | ✅ |
| 45 | `day-43-clap-cli` | ✅ | ✅ | 9 passed | ✅ (demo `--help`; bare run = clap usage error by design) |
| 46 | `day-46-capstone-service-design` | ✅ | ✅ | 8 passed | ✅ |
| 47 | `day-47-capstone-service` | ✅ | ✅ | 11 passed | ✅ (tests; live run see Extra checks) |
| — | `guessing_game` | ✅ | ✅ | 0 passed | ✅ (interactive; verified with piped guesses, exit 0) |
| — | `logparse` | ✅ | ✅ | 6 passed | ✅ (Phase 1 starter, manual run 2026-12-24) |

## Extra checks

Fresh run 2026-12-24 (WS1.1): every project above re-ran `fmt --check` + `clippy --all-targets -- -D warnings` + `cargo test` (Day 33 with `--workspace`; `logparse` verified separately the same day). Results match the 2026-12-04 run in full. Live-server demos (33/34 `--serve`, 43 `--serve`, 47 default-serve) were not re-run in the gate sweep; their in-process/ephemeral-port tests pass and the Extra checks record remains the live_run reference.


- **Day 30:** `cargo bench --no-run` builds `benches/parse.rs` in the `bench`
  profile. The `#[ignore]`d test is intentionally skipped by default; run it with
  `cargo test -- --ignored`.
- **Day 33:** `cargo run --features verbose` flips both feature lines
  (`core built WITH the \`verbose\` feature`, `binary: verbose is ON`), proving the
  feature is forwarded from the binary to the `core` member.
- **Day 40:** `LOG_JSON=1` produces one JSON object per line; `RUST_LOG=warn`
  suppresses INFO events.
- **Day 41:** started with `-- --serve`, then verified:
  - `GET /health` → `200 ok`
  - `POST /items` → `201 {"id":1,...}`
  - `GET /items` → `200 [...]`
  - request log lines: `GET /health -> 200`, `POST /items -> 201`, `GET /items -> 200`
- **Day 42:** the demo creates a temp SQLite file, exercises insert/transaction/
  update/list/delete, then removes the file; reruns are clean.
- **Day 46:** the demo uses in-memory SQLite and exercises config, create, list,
  complete, get, delete, and count; no file is left behind.
- **Day 47:** started on port 3017 with a temp database, then verified:
  - `GET /health` → `ok`
  - `POST /tasks` → `201 {"id":1,"title":"ship the capstone","done":false}`
  - `GET /tasks` → `200 [...]`
  - `POST /tasks/1/complete` → `200` with `"done":true`
  - `DELETE /tasks/1` → `204`
  - `Ctrl-C` → `shutdown signal received`

## Renumbering sweep

After the 30 → 47 renumbering:

- every `day-XX-name/` directory matches its `package.name`;
- every `cargo run/test/clippy/fmt --manifest-path …` in a README points at an
  existing directory;
- every relative Markdown link resolves;
- `quizzes.md` has one quiz per day (Days 19/20, 33/34, and 41/42 share a quiz
  because each pair is one two-part project) and an answer-key entry in day order;
- no stale references remain to the old directory names.

## Notes

- First build of external-crate days downloads dependencies; subsequent runs are
  fast. `Cargo.lock` and `target/` are gitignored by repo policy.
- `cargo test -q` on lib+bin crates can hide lib results behind the bin's
  “0 tests” tail; the table uses full output.
- No `unwrap()` is used in non-test code.
- `cargo run` (or the README's demo command) was executed for every day. Day 43
  uses its `--help`/`add` demo (a bare `cargo run` intentionally exits with a
  clap usage error), and Day 47 was started as a server and exercised with curl.
