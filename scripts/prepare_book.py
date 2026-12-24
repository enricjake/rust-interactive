#!/usr/bin/env python3
"""Prepare the mdBook source tree for GitHub Pages.

Mirrors the repo's Markdown into site/book-src/ (generated, gitignored) so
existing relative links keep resolving, rewrites directory links to their
README.md, copies site/static/* in, and generates SUMMARY.md from the day
README H1 titles. Run before `mdbook build site`.
"""
import glob, os, re, shutil, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import playground_manifest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC = os.path.join(ROOT, 'site', 'book-src')

def rewrite(text):
    # (path/to/dir/) -> (path/to/dir/README.md); skip schemes/anchors
    def sub(m):
        url = m.group(1)
        if '://' in url or url.startswith('#') or url.endswith('.md') or url.endswith('.html'):
            return m.group(0)
        return f'({url}README.md)'
    return re.sub(r'\(([^)\s]+/)\)', sub, text)

def copy_md(rel, inject_exercises=False):
    src = os.path.join(ROOT, rel)
    dst = os.path.join(SRC, rel)
    os.makedirs(os.path.dirname(dst), exist_ok=True)
    with open(src) as fh:
        content = rewrite(fh.read())
    if inject_exercises:
        day_dir = os.path.dirname(rel)
        content, n = playground_manifest.inject(content, day_dir)
        if n:
            print(f'  injected {n} exercise widget(s) into {rel}')
    with open(dst, 'w') as fh:
        fh.write(content)

def day_title(readme):
    with open(os.path.join(ROOT, readme)) as fh:
        for line in fh:
            if line.startswith('# '):
                return line[2:].strip()
    return readme

def main():
    if os.path.exists(SRC):
        shutil.rmtree(SRC)
    os.makedirs(SRC)
    roots = ['README.md', 'STUDY-GUIDE.md', 'quizzes.md', 'CONTRIBUTING.md', 'logparse/README.md']
    docs = sorted(os.path.relpath(p, ROOT) for p in glob.glob(os.path.join(ROOT, 'docs', '*.md')))
    days = sorted(os.path.relpath(p, ROOT) for p in glob.glob(os.path.join(ROOT, 'day-*', 'README.md')))
    for rel in roots + docs:
        copy_md(rel)
    for rel in days:
        copy_md(rel, inject_exercises=True)
    for name in ('custom.css', 'custom.js', 'playground.js'):
        p = os.path.join(ROOT, 'site', name)
        if os.path.exists(p):
            shutil.copy(p, SRC)
    doc_order = ['CHEAT-SHEET.md', 'ERROR-DECODER.md', 'ERROR-JOURNAL.md', 'progress-template.md',
                 'INTERACTIVE.md', 'VERIFICATION.md', 'CURRICULUM-AUDIT.md', 'STRATEGIC-PLAN.md', 'ENVIRONMENT.md']
    docs_sorted = sorted(docs, key=lambda d: doc_order.index(os.path.basename(d)) if os.path.basename(d) in doc_order else 99)
    lines = ['# Summary', '',
             '- [Welcome](README.md)',
             '- [Study Guide](STUDY-GUIDE.md)', '',
             '# Days 01-47']
    for rel in days:
        lines.append(f'- [{day_title(rel)}]({rel})')
    lines += ['', '# Longitudinal project', '- [logparse](logparse/README.md)', '',
              '# Quizzes and reference', '- [Quizzes](quizzes.md)']
    names = {'CHEAT-SHEET.md': 'Cheat Sheet', 'ERROR-DECODER.md': 'Error Decoder',
             'ERROR-JOURNAL.md': 'Error Journal', 'progress-template.md': 'Progress Template',
             'INTERACTIVE.md': 'Interactive Site & Playground',
             'VERIFICATION.md': 'Verification', 'CURRICULUM-AUDIT.md': 'Curriculum Audit',
             'STRATEGIC-PLAN.md': 'Strategic Plan', 'ENVIRONMENT.md': 'Environment'}
    for rel in docs_sorted:
        name = names.get(os.path.basename(rel), os.path.basename(rel)[:-3])
        lines.append(f'- [{name}]({rel})')
    lines.append('- [Contributing](CONTRIBUTING.md)')
    with open(os.path.join(SRC, 'SUMMARY.md'), 'w') as fh:
        fh.write('\n'.join(lines) + '\n')
    print(f'Prepared {SRC}: {len(days)} day chapters, {len(docs)+len(roots)} total files')

if __name__ == '__main__':
    sys.exit(main())
