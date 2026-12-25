#!/usr/bin/env python3
"""Prepare the mdBook source tree for GitHub Pages.

Mirrors the repo's Markdown into site/book-src/ (generated, gitignored) so
existing relative links keep resolving. Day/root/logparse READMEs become
`index.md` because mdBook 0.5 emits `dir/index.html` for README chapters and
GitHub Pages does not serve the stale README.html links. Directory links are
rewritten to their index.md, site/static assets are copied in, and
SUMMARY.md is generated from the day README H1 titles.
Run before `mdbook build site`.
"""
import glob, os, re, shutil, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import playground_manifest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC = os.path.join(ROOT, 'site', 'book-src')

def rewrite(text):
    """Normalize links for the book build.

    - (path/to/dir/)            -> (path/to/dir/index.md)
    - (path/to/dir/README.md)   -> (path/to/dir/index.md)
    - (logparse/README.md) etc. -> (logparse/index.md)
    Schemes and anchors are left alone.
    """
    def sub(m):
        url = m.group(1)
        if '://' in url or url.startswith('#'):
            return m.group(0)
        if url.endswith('/'):
            return f'({url}index.md)'
        if re.fullmatch(r'(?:[\w.-]+/)*README\.md', url):
            return '(' + url[:-len('README.md')] + 'index.md)'
        return m.group(0)
    return re.sub(r'\(([^)\s]+)\)', sub, text)

def copy_md(rel, dst_rel=None, inject_exercises=False):
    """Copy one repo .md into book-src, optionally under a different name."""
    src = os.path.join(ROOT, rel)
    dst = os.path.join(SRC, dst_rel or rel)
    os.makedirs(os.path.dirname(dst), exist_ok=True)
    with open(src) as fh:
        content = rewrite(fh.read())
    if inject_exercises:
        day_dir = os.path.dirname(rel)
        content, n = playground_manifest.inject(content, day_dir)
        if n:
            print(f'  injected {n} exercise widget(s) into {dst_rel}')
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
    # Root-level docs keep their names; the three README.md sources become
    # index.md so mdBook's emitted paths match its own TOC links.
    roots = [
        ('README.md', 'index.md'),
        ('STUDY-GUIDE.md', 'STUDY-GUIDE.md'),
        ('quizzes.md', 'quizzes.md'),
        ('CONTRIBUTING.md', 'CONTRIBUTING.md'),
        ('logparse/README.md', 'logparse/index.md'),
    ]
    docs = sorted(os.path.relpath(p, ROOT) for p in glob.glob(os.path.join(ROOT, 'docs', '*.md')))
    days = sorted(os.path.relpath(p, ROOT) for p in glob.glob(os.path.join(ROOT, 'day-*', 'README.md')))
    for rel, dst in roots:
        copy_md(rel, dst)
    for rel in docs:
        copy_md(rel)
    for rel in days:
        copy_md(rel, os.path.join(os.path.dirname(rel), 'index.md'), inject_exercises=True)
    for name in ('custom.css', 'custom.js', 'playground.js'):
        p = os.path.join(ROOT, 'site', name)
        if os.path.exists(p):
            shutil.copy(p, SRC)
    doc_order = ['CHEAT-SHEET.md', 'ERROR-DECODER.md', 'ERROR-JOURNAL.md', 'progress-template.md',
                 'INTERACTIVE.md', 'VERIFICATION.md', 'CURRICULUM-AUDIT.md', 'STRATEGIC-PLAN.md']
    docs_sorted = sorted(docs, key=lambda d: doc_order.index(os.path.basename(d)) if os.path.basename(d) in doc_order else 99)
    lines = ['# Summary', '',
             '- [Welcome](index.md)',
             '- [Study Guide](STUDY-GUIDE.md)', '',
             '# Days 01-47']
    for rel in days:
        lines.append(f'- [{day_title(rel)}]({os.path.join(os.path.dirname(rel), "index.md")})')
    lines += ['', '# Longitudinal project', '- [logparse](logparse/index.md)', '',
              '# Quizzes and reference', '- [Quizzes](quizzes.md)']
    names = {'CHEAT-SHEET.md': 'Cheat Sheet', 'ERROR-DECODER.md': 'Error Decoder',
             'ERROR-JOURNAL.md': 'Error Journal', 'progress-template.md': 'Progress Template',
             'INTERACTIVE.md': 'Interactive Site & Playground',
             'VERIFICATION.md': 'Verification', 'CURRICULUM-AUDIT.md': 'Curriculum Audit',
             'STRATEGIC-PLAN.md': 'Strategic Plan'}
    for rel in docs_sorted:
        name = names.get(os.path.basename(rel), os.path.basename(rel)[:-3])
        lines.append(f'- [{name}]({rel})')
    lines.append('- [Contributing](CONTRIBUTING.md)')
    with open(os.path.join(SRC, 'SUMMARY.md'), 'w') as fh:
        fh.write('\n'.join(lines) + '\n')
    print(f'Prepared {SRC}: {len(days)} day chapters, {len(docs)+len(roots)} total files')

if __name__ == '__main__':
    sys.exit(main())
