#!/usr/bin/env bash
# WS5.1 — per-day progress report.
# Default: parse each day README's Definition-of-Done checkboxes (fast).
#   scripts/check_progress.sh
# With --gate: also run fmt/clippy/test per day (slow; the full quality gate).
#   scripts/check_progress.sh --gate
# Output: one line per day (done/total DoD boxes, gate status) + overall %.
set -u
cd "$(dirname "$0")/.."
RUN_GATE=0
[ "${1:-}" = "--gate" ] && RUN_GATE=1

total_boxes=0; done_boxes=0; days=0
printf '%-38s %8s  %s\n' "DAY" "DoD" "GATE"
for d in day-* guessing_game; do
  [ -d "$d" ] || continue
  [ -f "$d/README.md" ] || continue
  boxes=$(awk '/^## (Definition of Done|DoD)/{f=1} f&&/^## /&&!/Definition of Done|DoD/{f=0} f&&/^- \[/{print}' "$d/README.md")
  total=$(printf '%s\n' "$boxes" | grep -c '^- \[' || true)
  done=$(printf '%s\n' "$boxes" | grep -c '^- \[x\]' || true)
  if [ -z "$boxes" ]; then total=0; done=0; fi
  # (grep -c prints 0; empty input yields one empty line -> guard above)
  total_boxes=$((total_boxes + total)); done_boxes=$((done_boxes + done)); days=$((days + 1))
  gate="-"
  if [ "$RUN_GATE" = 1 ]; then
    ws=""; [ "$d" = "day-33-cargo-workspaces" ] && ws="--workspace"
    cargo fmt --check --manifest-path "$d/Cargo.toml" >/dev/null 2>&1 \
      && cargo clippy $ws --all-targets --manifest-path "$d/Cargo.toml" -- -D warnings >/dev/null 2>&1 \
      && cargo test $ws --manifest-path "$d/Cargo.toml" >/dev/null 2>&1 \
      && gate="PASS" || gate="FAIL"
  fi
  printf '%-38s %3s/%-4s %s\n' "$d" "$done" "$total" "$gate"
done
if [ "$total_boxes" -gt 0 ]; then
  pct=$(( done_boxes * 100 / total_boxes ))
else
  pct=0
fi
printf '\nOverall: %s/%s Definition-of-Done boxes across %s days (%s%%)\n' "$done_boxes" "$total_boxes" "$days" "$pct"
[ "$RUN_GATE" = 1 ] || printf 'Tip: scripts/check_progress.sh --gate also runs fmt/clippy/test per day.\n'
