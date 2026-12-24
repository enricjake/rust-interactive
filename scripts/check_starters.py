#!/usr/bin/env python3
"""CI gate: every Playground starter must compile standalone with rustc.

Extracts the same starters the site injects (scripts/playground_manifest.py)
and compiles each with the repo toolchain (edition 2024). The intentional
compile-error pilot (day-04-task-2) is reported as EXPECTED-FAIL and must
indeed fail. Exit 1 on any unexpected result.
"""
import os, subprocess, sys, tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import playground_manifest as pm


def main():
    failures = []
    for day_dir in sorted(pm.TIER_A | set(pm.PILOTS)):
        for ex in pm.exercises_for_day(day_dir):
            with tempfile.TemporaryDirectory() as td:
                src = os.path.join(td, 'starter.rs')
                out = os.path.join(td, 'starter')
                with open(src, 'w') as fh:
                    fh.write(ex['starter'])
                r = subprocess.run(
                    ['rustc', '--edition', '2024', src, '-o', out],
                    capture_output=True, text=True, timeout=120)
            compiles = r.returncode == 0
            if ex['expect'] == 'compile_error':
                ok = not compiles
                print(f"{ex['id']:24} {'OK (expected compile failure)' if ok else 'FAIL: unexpectedly compiled'}")
            else:
                ok = compiles
                print(f"{ex['id']:24} {'OK' if ok else 'FAIL'}")
                if not ok:
                    print(r.stderr[:2000])
            if not ok:
                failures.append(ex['id'])
    if failures:
        print(f'\n{len(failures)} starter(s) failed: {failures}')
        return 1
    print('\nAll Playground starters behave as expected.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
