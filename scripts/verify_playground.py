#!/usr/bin/env python3
"""Live verification against the public Rust Playground (manual gate).

Sequentially POSTs every Tier-A demo (+ pilots) to play.rust-lang.org/execute
exactly as the browser runner does, and reports pass/fail per exercise.
Rate-limit friendly: one request at a time, 1.5s apart. NOT run in CI;
re-run manually before each release:  python3 scripts/verify_playground.py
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
    failures = []
    for day_dir in sorted(pm.TIER_A | set(pm.PILOTS)):
        for ex in pm.exercises_for_day(day_dir):
            code = ex['starter'] + (('\n\n' + ex['tests']) if ex['mode'] == 'tests' and ex['tests'] else '')
            try:
                r = execute(code, tests=(ex['mode'] == 'tests'))
            except Exception as e:  # network / HTTP error
                print(f"{ex['id']:24} ERROR {e}")
                failures.append(ex['id']); time.sleep(1.5); continue
            if ex['expect'] == 'compile_error':
                ok = not r.get('success') and 'E0384' in (r.get('stderr') or '')
                detail = 'expected E0384' if ok else f"success={r.get('success')}"
            elif ex['mode'] == 'tests':
                ok = bool(r.get('success')) and 'test result: ok' in (r.get('stdout') or '')
                detail = (r.get('stdout') or '').strip().splitlines()[-1] if (r.get('stdout') or '').strip() else str(r.get('exitDetail'))
            else:
                ok = bool(r.get('success'))
                detail = r.get('exitDetail', '')
            print(f"{ex['id']:24} {'OK ' if ok else 'FAIL'} {detail}")
            if not ok:
                failures.append(ex['id'])
                print('  stderr:', (r.get('stderr') or '')[:500].replace('\n', ' | '))
            time.sleep(1.5)
    print(f'\n{len(failures)} failure(s): {failures}')
    return 1 if failures else 0


if __name__ == '__main__':
    sys.exit(main())
