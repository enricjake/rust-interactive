# Day 45 — Capstone Part 2: Task-Tracker Persistence + Polish 🎓

Part III — Capstone · Prerequisite: Day 44 (your design) · Time: ~2–3h

> **Part III — Capstone.** You should already know: Day 44 (your design). New words are defined as they appear.
> Try-it boxes run in this page; the full project runs on your machine (commands below).

### Warm-up (runs in this page)

```rust,playground
fn main() {
    let checks = ["fmt", "clippy", "test"];
    for c in checks {
        println!("{c}: ok");
    }
}
```
**Predict:** How many lines print? **What happens:** Three — your capstone build day wires these same checks into CI so the project stays green.


## Objectives

- Persist the Day-44 domain as pretty JSON with `.bak` backups.
- Ship a polished CLI: `--db PATH`, seed/demo mode, `eprintln` + exit codes.
- Prove everything with file roundtrip tests in `/tmp`.

## Pre-read

- Day-44 README (ADR + build plan) — this day implements it verbatim.
- Day-36 serde patterns (defaults, pretty JSON, Result I/O).

## Demo

```sh
cargo run --manifest-path day-45-capstone-build/Cargo.toml
cargo run --manifest-path day-45-capstone-build/Cargo.toml -- --db /tmp/my.json add "Buy milk"
cargo run --manifest-path day-45-capstone-build/Cargo.toml -- --db /tmp/my.json list
cargo run --manifest-path day-45-capstone-build/Cargo.toml -- --db /tmp/my.json complete 1
cargo test --manifest-path day-45-capstone-build/Cargo.toml
```

No-args run seeds a demo DB at `/tmp/day30_tasks.json` and exits 0.

## Tasks

1. Serde domain — `Task`/`TaskStore` derive roundtrip with defaults.
   - Acceptance: Day-44-era JSON (missing new fields) still loads.
2. Load-or-empty — `TaskStore::load` maps `NotFound` → empty store.
   - Acceptance: test loads a missing `/tmp` path and gets `is_empty()`.
3. Backup save — `save` copies existing DB to `<path>.bak` before writing.
   - Acceptance: second save creates `.bak` holding generation-1 data.
4. CLI — `parse_cli` supports `--db PATH` + `add/complete/remove/list/open/demo/help`.
   - Acceptance: `--db` anywhere before subcommand; no-args → `Demo`.
5. Exit codes — 0 ok, 1 I/O/file errors, 2 usage/domain errors; errors on stderr.
   - Acceptance: `complete abc` and unknown commands exit 2 with a message.

## Stretch

- `search <query>` subcommand over titles.
- `--json` flag printing raw store JSON for scripting.
- Atomic saves (write temp + rename) instead of direct overwrite.

## Definition of Done

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` green (≥7 tests incl. save/load roundtrip + `.bak`).
- `cargo run` matrix verified: seed, add, list, complete, bad-input exit code.
- Capstone 1 complete — the production ecosystem block (Days 43–47) is next.

## Resources

- Day-44 ADR (this repo: `day-44-capstone-design/README.md`)
- <https://serde.rs/> · <https://docs.rs/serde_json>
