# Error Journal — your personal error decoder

The course teaches the seven canonical errors in
[`ERROR-DECODER.md`](ERROR-DECODER.md). This journal is where *your* errors
go: the ones the compiler handed you at 23:40 when you were sure the code
was right. Reviewed at CHECKPOINT A/B/C (see `STUDY-GUIDE.md` §4), it
turns one-off confusion into pattern recognition.

## How to use it

1. Copy this file to your own notes (or keep one running copy): the table
   below is the per-entry template — one row per error worth remembering,
   not per typo.
2. Fill a row **when you fix the error**, not when it appears. You need
   the "fix" column to say something real: the final code shape, not
   "added `mut` somewhere".
3. Keep rows short. If an entry needs three lines, the snippet column is
   wrong — paste the 3-line reproduction, not the whole file.
4. At each checkpoint, re-read the journal *before* re-doing failed tasks.
   Any error code appearing 3+ times is your personal wall — re-read its
   ERROR-DECODER entry and the cited day's *Break it* step.

## Template

| Date | E-code | Snippet (minimal repro) | What I thought | What the compiler said | Fix | Day ref |
|---|---|---|---|---|---|---|
| 2026-12-24 | E0382 | `let t = s; println!("{s}")` (`s: String`) | "`t` is a copy, `s` still fine" | "`s` was moved into `t` at the assignment" | Borrowed: `let t = &s;` — last use of `s` now after the print | Day 04 |
| | | | | | | |

## Rules of thumb (from the Daily Loop, step 5)

- **Predict first.** A journal entry that starts "I predicted X, compiler
  said Y" teaches more than one that starts "compiler said Y".
- **One error at a time.** Fix the first error rustc prints; later errors
  are usually its children. Log the parent.
- **`rustc --explain E0XXX`** is the long-form version of the decoder —
  quote the one sentence that mattered, not the whole output.
- **No shame, no spam.** Trivial typos (off-by-one brace) don't belong.
  Errors you *misunderstood* do — those are the curriculum.
