# Progress Tracker (template)

Copy this file (or track in the checkboxes in the root `README.md`) and fill
one row per session. The point is the streak + the "surprise" column — a
day you cannot state a surprise for is a day you copy-pasted through.

Run `scripts/check_progress.sh` from the repo root any time for the
Definition-of-Done rollup across all 47 days (add `--gate` to also run
fmt/clippy/test per day).

| Date | Day / Build | Done? (DoD) | Gate green? | One surprise today | Journal entries |
|---|---|---|---|---|---|
| 2026-12-24 | Day 01 | ☐ | ☐ | e.g. "`cargo run` vs `cargo check` cost" | E0384? |
|  | Build 1 — logparse Phase 1 | ☐ | ☐ | | |
|  | CHECKPOINT A | ☐ | ☐ | redo failed Days 04–06 from memory | |
|  | CHECKPOINT B | ☐ | ☐ | | |
|  | CHECKPOINT C | ☐ | ☐ | | |

## Weekly check

- [ ] This week's phase quiz redone in one sitting (≥80%?)
- [ ] One skipped Stretch goal completed
- [ ] Error journal reviewed (`docs/ERROR-JOURNAL.md`) — any code 3×?
- [ ] `logparse` phase end-state committed (own repo/branch) and runs on `examples/sample.log`
