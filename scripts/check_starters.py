#!/usr/bin/env python3
"""CI gate: every playground fence starter must behave standalone with rustc.

- run fences: must compile (rustc --edition 2024)
- compile_fail fences: must FAIL to compile (error is the lesson)
- tests fences: compiled with --test AND executed; must pass

Extracts exactly the starters the site injects (scripts/playground_manifest.py),
so a broken snippet fails CI, not a learner. Exit 1 on any unexpected result.
"""
import os, subprocess, sys, tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import playground_manifest as pm


def rustc(args, timeout=120):
    return subprocess.run(['rustc', '--edition', '2024'] + args,
                          capture_output=True, text=True, timeout=timeout)


def main():
    failures = []
    exercises = pm.all_exercises()
    for ex in exercises:
        with tempfile.TemporaryDirectory() as td:
            src = os.path.join(td, 'starter.rs')
            out = os.path.join(td, 'starter')
            with open(src, 'w') as fh:
                fh.write(ex['starter'])
            if ex['mode'] == 'tests':
                r = rustc(['--test', src, '-o', out])
                if r.returncode == 0:
                    run = subprocess.run([out], capture_output=True, text=True, timeout=30)
                    ok = run.returncode == 0 and 'test result: ok' in run.stdout
                    detail = run.stdout.strip().splitlines()[-1] if run.stdout.strip() else run.stderr[:300]
                else:
                    ok, detail = False, r.stderr[:800]
            elif ex['expect'] == 'compile_error':
                r = rustc([src, '-o', out])
                ok = r.returncode != 0
                detail = 'expected compile failure' if ok else 'UNEXPECTEDLY COMPILED'
            else:
                r = rustc([src, '-o', out])
                ok = r.returncode == 0
                detail = '' if ok else r.stderr[:800]
            print(f"{ex['id']:16} {'OK ' if ok else 'FAIL'} {detail}")
            if not ok:
                failures.append(ex['id'])
    print(f'\n{len(exercises)} fences, {len(failures)} failure(s): {failures}')
    return 1 if failures else 0


if __name__ == '__main__':
    sys.exit(main())
