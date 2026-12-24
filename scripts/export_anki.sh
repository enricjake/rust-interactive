#!/usr/bin/env bash
# WS4.3 — export quizzes.md to an Anki-importable TSV (front <TAB> back <TAB> tags).
# Usage: scripts/export_anki.sh [output.tsv]   (default: quizzes.tsv in repo root)
# MCQ cards carry the options on the front; the back is the correct option's
# text + letter. Free-response/checkpoint cards use the model answer as back.
set -euo pipefail
cd "$(dirname "$0")/.."
python3 - "${1:-quizzes.tsv}" <<'PY'
import re, sys
out_path = sys.argv[1]
text = open('quizzes.md').read()

# Answer key (inside <details> blocks): "- Day 04: 1-b, 2-b, 3-b"
key = {}
for m in re.finditer(r'- (Day \d+(?:/\d+)?): ([0-9a-d, -]+)\n', text):
    key[m.group(1)] = dict(re.findall(r'(\d+)-([a-d])', m.group(2)))
fr_answers = {}
for m in re.finditer(r'- (Day \d+) free-response model answer: (.+)', text):
    fr_answers[m.group(1)] = m.group(2).strip()
cp_answers = {}
for m in re.finditer(r'- ([ABC]\d) model: (.+)', text):
    cp_answers[m.group(1)] = m.group(2).strip()

cards = []  # (front, back, tags)

# --- MCQ + free-response per quiz section
sections = re.split(r'\n# Rust Quiz: ', text)
for sec in sections[1:]:
    header = sec.split('\n', 1)[0]
    dm = re.search(r'(Day \d+(?:/\d+)?)', header)
    if not dm:
        continue
    day = dm.group(1)
    tag = 'day' + day.split()[1].replace('/', '-')
    body = sec.split('# Answer Key')[0]
    # split into numbered questions
    qstarts = list(re.finditer(r'(?m)^(\d+)\.\s', body))
    for i, qs in enumerate(qstarts):
        qend = qstarts[i + 1].start() if i + 1 < len(qstarts) else len(body)
        chunk = body[qs.start():qend].strip()
        qnum = qs.group(1)
        letter = key.get(day, {}).get(qnum)
        if letter:
            opt = re.search(rf'(?m)^{letter}\)\s*(.+)$', chunk)
            back = f"{letter}) {opt.group(1).strip()}" if opt else letter
            cards.append((chunk.replace('\n', ' '), back, tag))
    frm = re.search(r'\*\*Free-response \d+\.\*\*\s*(.+)', body)
    if frm and day in fr_answers:
        cards.append((frm.group(0).replace('\n', ' '), fr_answers[day], tag + '-free-response'))

# --- checkpoint quizzes
for m in re.finditer(r'\*\*Checkpoint ([ABC]\d)\.\*\*\s*(.+)', text):
    cid, q = m.group(1), m.group(2).strip()
    ans = cp_answers.get(cid, '')
    cards.append((f"Checkpoint {cid}: {q}", ans, f'checkpoint-{cid[0].lower()}'))

with open(out_path, 'w') as fh:
    for front, back, tag in cards:
        fh.write(f"{front}\t{back}\t{tag}\n")
print(f"Wrote {len(cards)} cards to {out_path}", file=sys.stderr)
PY
