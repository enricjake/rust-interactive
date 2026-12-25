# Interactive Site & Playground Runner

How the GitHub Pages book runs code **in the page**, and its limits. The repo
stays the source of truth; the site is a convenience layer on top of it.

## How it works

```text
day-XX/src/main.rs ──extract (strip #[cfg(test)])──▶ exercise starter
        │                                                    │
scripts/playground_manifest.py ──injects──▶ .rust47-exercise placeholder (+ JSON)
        │                                                    │ hydrated by
scripts/prepare_book.py ──▶ site/book-src ──▶ mdbook build ──▶ GitHub Pages
                                                             site/playground.js
        │                                                    │ POST
        └────────────── local `cargo` fallback ──────────────┤
                                                             ▼
                                              play.rust-lang.org/execute
                                              (also /clippy, /format)
```

- **Runner:** `site/playground.js` (plain `<textarea>` editor, Run / Run tests /
  Clippy / Format / Reset, output + status panels). mdBook's built-in playground
  buttons are disabled in `site/book.toml` (`runnable = false`) because they use
  the legacy single-shot `evaluate.json` API with no test/clippy modes.
- **API:** public Rust Playground, `channel: stable`, `edition: 2024`,
  `crateType: bin`. `tests: true` appends the exercise's hidden test module and
  runs it like `cargo test`. The base URL is one constant (`PLAYGROUND_BASE`)
  in `playground.js` — pointing it at a self-hosted rust-playground instance
  later needs no other changes.
- **Fallbacks, always visible:** “Open in Playground ↗” (prefilled link for
  snippets ≤ 4,000 chars) and “Do it locally instead” (the day's exact `cargo`
  command). If the API is unreachable the widget degrades to those.

## Which days are inline

| Tier | Days | Behaviour |
|---|---|---|
| A — inline demo | 01–08, 10, 11, 14–17, 22, 27–32, 39 | Single-file stdlib demo extracted from `src/main.rs`; Run/Clippy/Format in page |
| B — snippet/local | 09, 12, 13, 18, 21, 23–25, 35–38, 40 | No widget yet (multi-file, lib crates, fs/args, Cargo-env demos, async/servers); local cargo |
| C — local only | 19, 20, 33, 34, 41–47 | Project days: minigrep, servers, capstones. Local cargo is the path |

Hand-authored task widgets (`site/exercises/*.rs`, registered in
`scripts/playground_manifest.py` `PILOTS`): Day 01 Task 1 (run), Day 04 Task 2
(expected compile error E0384), Day 13 hidden tests (auto-marks the task).
Auto-marking happens **only** for passing test runs; everything else is a
manual checkbox, as before.

## Persistence (browser-local, no accounts)

`localStorage` key `rust47:v2` = `{progress, drafts, results, settings}`;
legacy `rust47-progress-v1` is migrated and mirrored (`site/custom.js`,
`window.Rust47Store`). Editor drafts save debounce-style per exercise.
Export / Import / Reset JSON buttons live at the bottom of the Study Guide
page. IndexedDB is a possible later step if drafts outgrow localStorage.

## Verification

- `python3 scripts/check_starters.py` — every starter compiles standalone with
  `rustc --edition 2024` (the E0384 pilot must *fail*). Runs in CI.
- `python3 scripts/verify_playground.py` — live sequential check of every
  exercise against play.rust-lang.org. Manual release gate only (never in CI).
- `node --check site/playground.js` + the pure-function asserts in the commit
  history (`buildExecutePayload`, `classify`, `parseTestSummary`, `stripAnsi`,
  `playgroundUrl`).

## Limits & risks

- **Single file only.** No `Cargo.toml`, workspaces, build scripts, filesystem
  persistence, or servers. Playground's crate set (533 crates) includes
  serde/regex/tokio/anyhow/thiserror/chrono/clap but not axum/sqlx.
- **Unofficial API.** `/execute` is what the Playground's own frontend uses;
  it has no stability promise. Mitigated by the one-constant base URL, the
  link/local fallbacks, and the self-host upgrade path (the upstream
  rust-playground server is Axum + Docker compiler containers).
- **Version drift.** Playground stable may be ahead of the repo toolchain
  (1.98). Tier-A snippets avoid version-sensitive behaviour; CI compiles
  starters with the repo rustc.
- **Privacy.** Code is sent to play.rust-lang.org to compile. The widget says
  so; never paste secrets.
- **Full in-browser Cargo is not possible on GitHub Pages today** (BrowserPod
  needs COOP/COEP headers Pages can't set and ships no Rust toolchain;
  WASM rustc projects are experimental). Revisit those if they mature.
