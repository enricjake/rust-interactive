#!/usr/bin/env python3
"""Playground exercise manifest for the mdBook site.

Builds the exercise widgets injected into day pages by prepare_book.py:
one "run the demo" widget per Tier-A day (starter extracted from that day's
src/main.rs with the #[cfg(test)] module stripped, so it can never drift
from the repo code) plus a few hand-authored task exercises (site/exercises/).

Tier A = single-file, stdlib-only, terminating demo (see docs/INTERACTIVE.md).
Tier B/C days get no widget in this phase; they keep local `cargo` instructions.

Run standalone to list the manifest:  python3 scripts/playground_manifest.py
"""
import json, os, re, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
EXERCISES_DIR = os.path.join(ROOT, 'site', 'exercises')

# Tier A days: demo widget auto-generated from src/main.rs.
# Excluded (Tier B): day-09 (multi-file), day-12/19/20/21 (filesystem/args),
# day-13/18/46 (lib crates), day-23/day-24 (demo needs Cargo env vars /
# include_str!("../Cargo.toml")), day-25 (workspace), day-33..38 (servers/async),
# day-40..45,47 (crates beyond the Playground set / servers / multi-file).
TIER_A = {
    'day-01-hello-world', 'day-02-variables-types', 'day-03-functions-control-flow',
    'day-04-ownership', 'day-05-references-borrowing', 'day-06-slices-evaluation',
    'day-07-structs-methods', 'day-08-enums-matching', 'day-10-collections',
    'day-11-collections-algorithms', 'day-14-generics-traits-lifetimes',
    'day-15-idiomatic-traits', 'day-16-advanced-generics-lifetimes',
    'day-17-testing', 'day-22-closures-iterators',
    'day-29-oop-features', 'day-30-patterns-matching',
    'day-31-modern-std-edition', 'day-32-advanced-unsafe', 'day-39-ffi-wasm',
    'day-27-concurrency-threads', 'day-28-shared-state',
}

# Hand-authored task exercises (Phase 0 pilots). Starter/test code lives in
# site/exercises/*.rs; "demo" as starter means: reuse the extracted demo.
PILOTS = {
    'day-01-hello-world': [{
        'id': 'day-01-task-1', 'kind': 'task', 'taskNumber': 1,
        'title': 'Try it — real hello-world (Task 1)',
        'prompt': 'Print exactly `Hello, world!` with println!, then compare with the demo above.',
        'starterFile': 'day-01-task-1.rs', 'mode': 'run', 'expect': 'runs',
    }],
    'day-04-ownership': [{
        'id': 'day-04-task-2', 'kind': 'task', 'taskNumber': 2,
        'title': 'Try it — break mutability on purpose (Task 2)',
        'prompt': 'Predict the error first, then run. Success here = the compiler rejects it (E0384).',
        'starterFile': 'day-04-task-2.rs', 'mode': 'run', 'expect': 'compile_error',
    }],
    'day-17-testing': [{
        'id': 'day-17-hidden-tests', 'kind': 'task', 'taskNumber': 1,
        'title': 'Try it — hidden checks (Tasks 1–3)',
        'prompt': 'The functions below are the day\'s code under test. Run the checks; passing marks the task complete.',
        'starterFile': 'demo', 'testsFile': 'day-17-hidden-tests.rs',
        'mode': 'tests', 'expect': 'runs',
    }],
}


def _strip_test_module(code):
    """Remove a trailing #[cfg(test)] mod ... { ... } block (brace-matched,
    skipping comments and strings). Returns the code unchanged if none found."""
    m = re.search(r'#\[cfg\(test\)\]\s*(?:#\[cfg_attr[^\n]*\n\s*)?mod\s+\w+\s*\{', code)
    if not m:
        return code
    i = m.end() - 1  # at '{'
    depth = 0
    state = 'code'
    while i < len(code):
        ch = code[i]
        nxt = code[i + 1] if i + 1 < len(code) else ''
        if state == 'code':
            if ch == '/' and nxt == '/':
                state = 'line'; i += 1
            elif ch == '/' and nxt == '*':
                state = 'block'; i += 1
            elif ch == '"':
                state = 'string'
            elif ch == '{':
                depth += 1
            elif ch == '}':
                depth -= 1
                if depth == 0:
                    return code[:m.start()].rstrip() + '\n'
        elif state == 'line':
            if ch == '\n':
                state = 'code'
        elif state == 'block':
            if ch == '*' and nxt == '/':
                state = 'code'; i += 1
        elif state == 'string':
            if ch == '\\':
                i += 1
            elif ch == '"':
                state = 'code'
        i += 1
    return code  # unbalanced: leave unchanged, CI starter-check will catch it


def extract_demo(day_dir):
    path = os.path.join(ROOT, day_dir, 'src', 'main.rs')
    with open(path) as fh:
        return _strip_test_module(fh.read()).rstrip() + '\n'


def _read_exercise_file(name):
    with open(os.path.join(EXERCISES_DIR, name)) as fh:
        return fh.read().rstrip() + '\n'


def book_link(readme_path):
    """First Book pre-read link -> (label, url) or None."""
    try:
        text = open(readme_path).read()
    except OSError:
        return None
    for line in text.splitlines():
        if 'book ch' in line.lower() or 'the book' in line.lower() or 'book:' in line.lower():
            m = re.search(r'<(https?://[^>]+)>', line) or re.search(r'\]\((https?://[^)]+)\)', line)
            if m:
                label = line.lstrip('- ').split(':')[0].strip() or 'The Book'
                return {'label': label, 'url': m.group(1)}
    return None


def exercises_for_day(day_dir):
    """All widgets for one day dir (demo first, then pilots)."""
    readme = os.path.join(ROOT, day_dir, 'README.md')
    out = []
    if day_dir in TIER_A:
        out.append({
            'id': f'{day_dir[:6]}-demo', 'kind': 'demo', 'taskNumber': None,
            'title': 'Run this day\'s demo',
            'prompt': 'Predict the output (Study Guide step 3), then run it.',
            'starter': extract_demo(day_dir), 'tests': None,
            'mode': 'run', 'expect': 'runs',
            'book': book_link(readme),
            'cargoCommand': f'cargo run --manifest-path {day_dir}/Cargo.toml',
        })
    for pilot in PILOTS.get(day_dir, []):
        ex = dict(pilot)
        ex['starter'] = extract_demo(day_dir) if pilot['starterFile'] == 'demo' \
            else _read_exercise_file(pilot['starterFile'])
        ex['tests'] = _read_exercise_file(pilot['testsFile']) if pilot.get('testsFile') else None
        ex.pop('starterFile', None); ex.pop('testsFile', None)
        ex['book'] = book_link(readme)
        ex['cargoCommand'] = f'cargo run --manifest-path {day_dir}/Cargo.toml'
        out.append(ex)
    return out


def exercise_html(ex):
    payload = json.dumps(ex, ensure_ascii=True).replace('<', '\\u003c')
    return (
        f'\n<div class="rust47-exercise" data-exercise-id="{ex["id"]}"></div>\n'
        f'<script type="application/json" class="rust47-data">{payload}</script>\n'
    )


def inject(content, day_dir):
    """Insert demo widget at end of the ## Demo section, pilot widgets at end
    of the ## Tasks section. Returns (new_content, inserted_count)."""
    exercises = exercises_for_day(day_dir)
    if not exercises:
        return content, 0
    demos = [e for e in exercises if e['kind'] == 'demo']
    tasks = [e for e in exercises if e['kind'] == 'task']
    lines = content.splitlines(keepends=True)
    inserted = 0

    def end_of_section(heading):
        start = next((i for i, l in enumerate(lines) if l.startswith(heading)), None)
        if start is None:
            return None
        return next((i for i in range(start + 1, len(lines)) if lines[i].startswith('## ')), len(lines))

    # Insert tasks first (later in the document) so demo indices stay valid.
    if tasks:
        idx = end_of_section('## Tasks')
        if idx is not None:
            block = ''.join(exercise_html(e) for e in tasks) + '\n'
            lines.insert(idx, block)
            inserted += len(tasks)
    if demos:
        idx = end_of_section('## Demo')
        if idx is not None:
            block = ''.join(exercise_html(e) for e in demos) + '\n'
            lines.insert(idx, block)
            inserted += len(demos)
    return ''.join(lines), inserted


def main():
    ids = set()
    total = 0
    for day_dir in sorted(TIER_A | set(PILOTS)):
        for ex in exercises_for_day(day_dir):
            assert ex['id'] not in ids, f'duplicate exercise id {ex["id"]}'
            ids.add(ex['id']); total += 1
            print(f"{ex['id']:24} {ex['kind']:4} mode={ex['mode']:5} expect={ex['expect']:14} starter={len(ex['starter'])} chars")
    print(f'{total} exercises across {len(TIER_A)} Tier-A days + {len(PILOTS)} pilot days')


if __name__ == '__main__':
    sys.exit(main())
