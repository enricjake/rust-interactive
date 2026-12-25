#!/usr/bin/env python3
"""Playground exercise manifest for the mdBook site (fence-based).

Lessons teach with ordinary Markdown fences. A fence whose info string
contains `playground` is runnable in the page:

    ```rust,playground            -> Run widget (expect: compiles & runs)
    ```rust,playground,compile_fail -> Run widget (expect: compiler rejects it)
    ```rust,playground,tests      -> Run-tests widget (code contains #[test]s)

prepare_book.py injects a widget placeholder + JSON payload right after each
such fence in the generated book source. Plain ```rust fences stay static.
Run standalone to list every exercise:  python3 scripts/playground_manifest.py
"""
import json, os, re, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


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


def scan_fences(text, day_dir):
    """All playground fences in a README, in document order."""
    lines = text.splitlines()
    out = []
    heading, section = '', ''
    i = 0
    while i < len(lines):
        line = lines[i]
        if line.startswith('#'):
            heading = line.lstrip('#').strip()
            if line.startswith('## '):
                section = heading
        if line.startswith('```rust') and 'playground' in line:
            info = line[3:].strip()
            code = []
            start = i
            i += 1
            while i < len(lines) and not lines[i].startswith('```'):
                code.append(lines[i]); i += 1
            attrs = [a.strip() for a in info.split(',')]
            out.append({
                'attrs': attrs,
                'starter': '\n'.join(code).rstrip() + '\n',
                'heading': heading,
                'section': section,
                'end_line': i,  # index of closing fence line
                'start_line': start,
            })
        i += 1
    return out


def exercises_for_day(day_dir):
    readme = os.path.join(ROOT, day_dir, 'README.md')
    if not os.path.exists(readme):
        return []
    text = open(readme).read()
    book = book_link(readme)
    day_num = day_dir[:6]
    exercises = []
    for idx, f in enumerate(scan_fences(text, day_dir), 1):
        attrs = f['attrs']
        mode = 'tests' if 'tests' in attrs else 'run'
        expect = 'compile_error' if 'compile_fail' in attrs else 'runs'
        title = f['heading'] or 'Try it'
        exercises.append({
            'id': f'{day_num}-try-{idx}',
            'kind': 'task' if f['section'].lower().startswith('your turn') else 'lesson',
            'taskNumber': None,
            'title': f"Try it — {title}"[:90],
            'prompt': None,
            'starter': f['starter'],
            'tests': None,
            'mode': mode,
            'expect': expect,
            'book': book,
            'cargoCommand': f'cargo run --manifest-path {day_dir}/Cargo.toml',
            '_end_line': f['end_line'],
        })
    return exercises


def exercise_html(ex):
    payload_obj = {k: v for k, v in ex.items() if not k.startswith('_')}
    payload = json.dumps(payload_obj, ensure_ascii=True).replace('<', '\\u003c')
    return (
        f'\n<div class="rust47-exercise" data-exercise-id="{ex["id"]}"></div>\n'
        f'<script type="application/json" class="rust47-data">{payload}</script>\n'
    )


def inject(content, day_dir):
    """Insert one widget after each playground fence. Returns (text, count)."""
    exercises = exercises_for_day(day_dir)
    if not exercises:
        return content, 0
    lines = content.splitlines()
    for ex in sorted(exercises, key=lambda e: e['_end_line'], reverse=True):
        block = exercise_html(ex).strip('\n').split('\n')
        at = ex['_end_line'] + 1
        lines[at:at] = [''] + block + ['']
    return '\n'.join(lines) + '\n', len(exercises)


def all_exercises():
    import glob
    out = []
    for readme in sorted(glob.glob(os.path.join(ROOT, 'day-*', 'README.md'))):
        day_dir = os.path.relpath(os.path.dirname(readme), ROOT)
        out.extend(exercises_for_day(day_dir))
    return out


def main():
    ids = set()
    exercises = all_exercises()
    for ex in exercises:
        assert ex['id'] not in ids, f'duplicate exercise id {ex["id"]}'
        ids.add(ex['id'])
        print(f"{ex['id']:16} {ex['kind']:6} mode={ex['mode']:5} expect={ex['expect']:14} starter={len(ex['starter'])} chars  {ex['title']}")
    print(f'{len(exercises)} playground fences across the repo')


if __name__ == '__main__':
    sys.exit(main())
