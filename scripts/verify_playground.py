#!/usr/bin/env python3
"""Live verification against the public Rust Playground (manual gate).

POSTs every playground fence starter to play.rust-lang.org/execute exactly as
the browser runner does. Sequential, polite delay. Optional substring filter:
  python3 scripts/verify_playground.py day-01
NOT run in CI; re-run manually before each release.
"""
import json, os, sys, time, urllib.request

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import playground_manifest as pm

BASE = 'https://play.rust-lang.org'


def execute(code, tests=False):
    payload = {
        'channel': 'stable', 'mode': 'debug', 'edition': '2024',
        'crateType': 'bin', 'tests': tests, 'backtrace': False, 'code': code,
    }
    req = urllib.request.Request(
        BASE + '/execute', data=json.dumps(payload).encode(),
        headers={'Content-Type': 'application/json'}, method='POST')
    with urllib.request.urlopen(req, timeout=60) as resp:
        return json.load(resp)


def main():
    needle = sys.argv[1] if len(sys.argv) > 1 else ''
    failures = []
    exercises = [e for e in pm.all_exercises() if needle in e['id']]
    print(f'verifying {len(exercises)} fences (filter={needle!r})')
    for ex in exercises:
        try:
            r = execute(ex['starter'], tests=(ex['mode'] == 'tests'))
        except Exception as e:
            print(f"{ex['id']:16} ERROR {e}")
            failures.append(ex['id']); time.sleep(0.8); continue
        if ex['expect'] == 'compile_error':
            ok = not r.get('success')
            err_lines = [l for l in (r.get('stderr') or '').splitlines() if l.startswith('error')]
            detail = err_lines[0][:110] if err_lines else f"success={r.get('success')}"
        elif ex['mode'] == 'tests':
            ok = bool(r.get('success')) and 'test result: ok' in (r.get('stdout') or '')
            detail = (r.get('stdout') or '').strip().splitlines()[-1] if (r.get('stdout') or '').strip() else str(r.get('exitDetail'))
        else:
            ok = bool(r.get('success'))
            detail = r.get('exitDetail', '')
        print(f"{ex['id']:16} {'OK ' if ok else 'FAIL'} {detail}")
        if not ok:
            failures.append(ex['id'])
            print('  stderr:', (r.get('stderr') or '')[:400].replace('\n', ' | '))
        time.sleep(0.8)
    print(f'\n{len(failures)} failure(s): {failures}')
    return 1 if failures else 0


if __name__ == '__main__':
    sys.exit(main())
