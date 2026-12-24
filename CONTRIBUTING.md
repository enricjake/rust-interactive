# Contributing

Thanks for helping improve this course. Read [`AGENTS.md`](AGENTS.md) first —
it is the canonical statement of repo conventions (structure, quality gate,
dependency policy, renumbering rule). This file is the short version.

## Quality gate (required green for every change)

```sh
cargo fmt --check --manifest-path <day>/Cargo.toml
cargo clippy --all-targets --manifest-path <day>/Cargo.toml -- -D warnings
cargo test --manifest-path <day>/Cargo.toml
```

Day 25 is a workspace: add `--workspace` to the clippy and test commands.
There is no repo-wide workspace, CI config lives in
[`.github/workflows/ci.yml`](.github/workflows/ci.yml), and `target/` /
`Cargo.lock` are gitignored — never commit them.

## Adding or fixing a day

- Days are strictly ordered `day-01-…` through `day-47-…`. New material is
  **appended** as a new final day or inserted by **renumbering with a full
  cross-reference sweep** (directory names, `package.name`, README commands,
  tracker links, quiz sections). Never leave an out-of-order "recommended
  after" appendix. (Day 39 is the one deliberate exception: an optional
  appendix survey, not part of the required sequence — see `README.md`.)
- Follow the existing pattern: `day-XX-kebab-case-name/` with `Cargo.toml`
  (edition 2024), `src/main.rs`, and a `README.md` containing Objectives,
  Pre-read, a Demo with predicted output, at least 4 numbered Tasks each with
  an Acceptance line, Stretch goals, a Definition of Done, and Resources.
- Code is educational: comments explain *why*, and each day's `#[cfg(test)]`
  module has at least 5 tests.
- No `unwrap()` in non-test code. Use `?`, `match`, or `expect("reason")`.
- Dependencies stay stdlib-only unless the day's topic requires a crate; if
  you add one, record it in `AGENTS.md` and in the root `README.md` notes.
- Build days for the longitudinal `logparse` project live in
  [`logparse/README.md`](logparse/README.md), **not** as new `day-XX` dirs —
  the 47-day sequence stays intact.

## Pull requests

- One workstream/topic per PR; keep diffs small.
- Commit messages reference the workstream when you are following
  [`docs/STRATEGIC-PLAN.md`](docs/STRATEGIC-PLAN.md) (e.g. `WS2: …`).
- Run the quality gate for every touched day and update
  [`docs/VERIFICATION.md`](docs/VERIFICATION.md) if results change.
- Verify every `--manifest-path` and relative link you touch resolves.
- Preserve the repo voice: direct, terse, encouraging. No marketing prose,
  no answer-key leaks in questions, no skipping the quality gate.
