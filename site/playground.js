// In-page Rust Playground runner for the 47 Days of Rust mdBook.
//
// Hydrates .rust47-exercise placeholders (injected by scripts/playground_manifest.py
// via scripts/prepare_book.py) with an editor + Run/Test/Clippy/Format buttons
// backed by the public Rust Playground API. Fallbacks (prefilled Playground link,
// local cargo command) are always shown. Drafts and results persist in
// localStorage via window.Rust47Store (site/custom.js). See docs/INTERACTIVE.md.
//
// To self-host later, point PLAYGROUND_BASE at your own rust-playground instance;
// the API shape is identical.
(function () {
    'use strict';

    var PLAYGROUND_BASE = 'https://play.rust-lang.org';
    var TIMEOUT_MS = 30000;

    // ---------------- pure helpers (unit-tested in Node) ----------------

    function buildExecutePayload(code, opts) {
        return {
            channel: 'stable',
            mode: 'debug',
            edition: '2024',
            crateType: 'bin',
            tests: !!(opts && opts.tests),
            backtrace: false,
            code: code,
        };
    }

    function stripAnsi(text) {
        // eslint-disable-next-line no-control-regex
        return String(text || '').replace(/\x1b\[[0-9;]*m/g, '');
    }

    // The Playground returns cargo's build log in stderr even on success
    // ("Compiling … / Finished … / Running `…`"). Strip those progress lines
    // so the Errors panel only shows real errors/warnings. On failure the
    // diagnostic lines are kept; only pure progress lines are removed.
    function filterBuildLog(text) {
        var progress = /^\s*(Compiling|Checking|Finished|Running|Blocking waiting for file lock|Documenting)\b/;
        return String(text || '')
            .split('\n')
            .filter(function (line) { return !progress.test(line); })
            .join('\n')
            .trim();
    }

    function parseTestSummary(text) {
        var m = /test result:\s*(ok|FAILED)\.\s*(\d+) passed;\s*(\d+) failed/.exec(text || '');
        if (!m) return null;
        return { ok: m[1] === 'ok', passed: parseInt(m[2], 10), failed: parseInt(m[3], 10) };
    }

    // Classify an /execute result. expect: 'runs' | 'compile_error'.
    // kind: 'run' | 'tests'. Returns {status, summary} where status is
    // 'passed' | 'failed' | 'compile_error' | 'expected_error'.
    function classify(result, expect, kind) {
        var out = stripAnsi(result.stdout || '');
        var err = stripAnsi(result.stderr || '');
        if (expect === 'compile_error') {
            if (result.success) {
                return { status: 'failed', summary: 'It compiled — this exercise expects a compiler error. Did you remove the intentional mistake?' };
            }
            return { status: 'expected_error', summary: 'Correct — the compiler rejected it, exactly as predicted. Read the error below, then fix it locally with cargo.' };
        }
        if (!result.success) {
            return { status: 'compile_error', summary: 'Compilation failed — see Errors below.' };
        }
        if (kind === 'tests') {
            var t = parseTestSummary(out);
            if (t && t.ok) return { status: 'passed', summary: 'All ' + t.passed + ' checks passed.' };
            if (t) return { status: 'failed', summary: t.passed + ' passed, ' + t.failed + ' failed — see Output below.' };
            return { status: 'failed', summary: 'Tests ran but no result summary was found — see Output below.' };
        }
        return { status: 'passed', summary: 'Ran successfully.' };
    }

    function playgroundUrl(ex, code) {
        // Prefilled links only for small snippets; long code goes via POST runner.
        var base = PLAYGROUND_BASE + '/?version=stable&mode=debug&edition=2024';
        if (code && code.length <= 4000) {
            return base + '&code=' + encodeURIComponent(code);
        }
        return base;
    }

    var pure = {
        buildExecutePayload: buildExecutePayload,
        stripAnsi: stripAnsi,
        filterBuildLog: filterBuildLog,
        parseTestSummary: parseTestSummary,
        classify: classify,
        playgroundUrl: playgroundUrl,
        PLAYGROUND_BASE: PLAYGROUND_BASE,
    };
    if (typeof module !== 'undefined' && module.exports) {
        module.exports = pure;
    }
    if (typeof document === 'undefined') return;

    // ---------------- DOM widget ----------------

    function el(tag, cls, text) {
        var n = document.createElement(tag);
        if (cls) n.className = cls;
        if (text != null) n.textContent = text;
        return n;
    }

    function store() {
        return window.Rust47Store || null;
    }

    function saveDraft(id, code) {
        var s = store();
        if (!s) return;
        var state = s.state();
        state.drafts = state.drafts || {};
        state.drafts[id] = { code: code, updatedAt: new Date().toISOString() };
        s.save(state);
    }

    function recordResult(ex, kind, status) {
        var s = store();
        if (!s) return;
        var state = s.state();
        state.results = state.results || {};
        state.results[ex.id] = { status: status, kind: kind, at: new Date().toISOString() };
        s.save(state);
        // Auto-mark the matching DoD checkbox only for passing test runs.
        // Match narrowly ("Task 1" or a leading "1."/"1)") so unrelated list
        // items containing the digit are never ticked; require a unique hit.
        if (kind === 'tests' && status === 'passed' && ex.taskNumber != null) {
            var n = ex.taskNumber;
            var re = new RegExp('(^|\\s)(Task\\s+' + n + '\\b|' + n + '[.)]\\s)');
            var hits = [];
            document.querySelectorAll('main input[type="checkbox"][data-progress-id]').forEach(function (box) {
                var li = box.closest('li');
                if (li && re.test(li.textContent.trim())) hits.push(box);
            });
            if (hits.length === 1) {
                hits[0].checked = true;
                hits[0].dispatchEvent(new Event('change', { bubbles: true }));
            }
        }
    }

    function setOutput(outEl, errEl, statusEl, result, cls) {
        statusEl.hidden = false;
        statusEl.className = 'rust47-status rust47-' + cls;
        var so = stripAnsi(result && result.stdout);
        var se = filterBuildLog(stripAnsi(result && result.stderr));
        outEl.hidden = !so;
        errEl.hidden = !se;
        outEl.textContent = so;
        errEl.textContent = se;
    }

    async function postJson(path, payload, signal) {
        var resp = await fetch(PLAYGROUND_BASE + path, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify(payload),
            signal: signal,
        });
        if (!resp.ok) throw new Error('Playground returned HTTP ' + resp.status);
        return resp.json();
    }

    function hydrate(container, ex) {
        container.classList.add('rust47-widget');

        var head = el('div', 'rust47-head');
        head.appendChild(el('strong', 'rust47-title', ex.title));
        if (ex.book && ex.book.url) {
            var chip = el('a', 'rust47-book-chip', '📖 ' + ex.book.label);
            chip.href = ex.book.url;
            chip.target = '_blank';
            chip.rel = 'noopener';
            head.appendChild(chip);
        }
        container.appendChild(head);

        if (ex.prompt) container.appendChild(el('p', 'rust47-prompt', ex.prompt));

        var editor = el('textarea', 'rust47-editor');
        editor.spellcheck = false;
        editor.setAttribute('aria-label', ex.title + ' code editor');
        editor.rows = Math.min(24, Math.max(6, ex.starter.split('\n').length));
        var draft = null;
        var st = store();
        if (st) {
            var saved = (st.state().drafts || {})[ex.id];
            if (saved && saved.code) draft = saved.code;
        }
        editor.value = draft || ex.starter;
        container.appendChild(editor);

        var statusEl = el('p', 'rust47-status');
        statusEl.setAttribute('aria-live', 'polite');
        statusEl.hidden = true;
        container.appendChild(statusEl);

        var outHead = el('h4', 'rust47-out-head', 'Output');
        var outEl = el('pre', 'rust47-output');
        var errHead = el('h4', 'rust47-out-head', 'Errors');
        var errEl = el('pre', 'rust47-output rust47-errors');
        [outHead, outEl, errHead, errEl].forEach(function (n) { n.hidden = true; });
        container.append(outHead, outEl, errHead, errEl);

        var bar = el('div', 'rust47-bar');
        var buttons = [];
        function btn(label, cls) {
            var b = el('button', 'rust47-btn ' + (cls || ''), label);
            b.type = 'button';
            buttons.push(b);
            bar.appendChild(b);
            return b;
        }
        var runBtn = btn(ex.mode === 'tests' ? '▶ Run tests' : '▶ Run');
        var testBtn = null;
        if (ex.mode === 'tests') testBtn = runBtn;
        var clippyBtn = btn('Clippy');
        var formatBtn = btn('Format');
        var resetBtn = btn('Reset');

        var pgLink = el('a', 'rust47-btn rust47-link', 'Open in Playground ↗');
        pgLink.href = playgroundUrl(ex, ex.starter);
        pgLink.target = '_blank';
        pgLink.rel = 'noopener';
        bar.appendChild(pgLink);
        container.appendChild(bar);

        if (ex.cargoCommand) {
            var det = el('details', 'rust47-local');
            det.appendChild(el('summary', null, 'Do it locally instead'));
            det.appendChild(el('pre', null, ex.cargoCommand));
            container.appendChild(det);
        }
        container.appendChild(el('p', 'rust47-note',
            'Runs on play.rust-lang.org servers — don\'t paste secrets. Drafts save in this browser only.'));

        var debounce = null;
        editor.addEventListener('input', function () {
            clearTimeout(debounce);
            debounce = setTimeout(function () { saveDraft(ex.id, editor.value); }, 400);
        });
        editor.addEventListener('keydown', function (e) {
            if ((e.ctrlKey || e.metaKey) && e.key === 'Enter') {
                e.preventDefault();
                runBtn.click();
            }
        });
        resetBtn.addEventListener('click', function () {
            if (!window.confirm('Reset this exercise to the starter code? Your edits will be lost.')) return;
            editor.value = ex.starter;
            saveDraft(ex.id, ex.starter);
        });
        formatBtn.addEventListener('click', async function () {
            await run('format');
        });
        clippyBtn.addEventListener('click', async function () {
            await run('clippy');
        });
        runBtn.addEventListener('click', async function () {
            await run(ex.mode === 'tests' ? 'tests' : 'run');
        });

        async function run(kind) {
            var controller = new AbortController();
            var timer = setTimeout(function () { controller.abort(); }, TIMEOUT_MS);
            buttons.forEach(function (b) { b.disabled = true; });
            statusEl.hidden = false;
            statusEl.className = 'rust47-status rust47-pending';
            statusEl.textContent = 'Compiling on the Rust Playground…';
            try {
                var code = editor.value;
                if (kind === 'tests' && ex.tests) code = code + '\n\n' + ex.tests + '\n';
                var payload = buildExecutePayload(code, { tests: kind === 'tests' });
                var path = kind === 'clippy' ? '/clippy' : kind === 'format' ? '/format' : '/execute';
                var result = await postJson(path, payload, controller.signal);
                if (kind === 'format') {
                    if (result.code) {
                        editor.value = result.code;
                        saveDraft(ex.id, result.code);
                    }
                    statusEl.className = 'rust47-status rust47-passed';
                    statusEl.textContent = 'Formatted.';
                    if (result.stderr) { errEl.hidden = false; errHead.hidden = false; errEl.textContent = stripAnsi(result.stderr); }
                    return;
                }
                if (kind === 'clippy') {
                    var cout = stripAnsi(result.stdout || '');
                    var cerr = filterBuildLog(stripAnsi(result.stderr || ''));
                    errEl.hidden = !cerr; errHead.hidden = !cerr;
                    errHead.textContent = result.success ? 'Warnings' : 'Errors';
                    outEl.hidden = !cout; outHead.hidden = !cout;
                    errEl.textContent = cerr; outEl.textContent = cout;
                    statusEl.className = 'rust47-status ' + ((result.success) ? 'rust47-passed' : 'rust47-failed');
                    statusEl.textContent = result.success ? (cerr ? 'Clippy finished (see Warnings).' : 'Clippy clean.') : 'Clippy reported problems — see Errors.';
                    statusEl.textContent += ' (' + (result.exitDetail || result.exit_detail || '') + ')';
                    return;
                }
                var c = classify(result, ex.expect, kind);
                var cls = c.status === 'passed' || c.status === 'expected_error' ? 'passed' : 'failed';
                setOutput(outEl, errEl, statusEl, result, cls);
                outHead.hidden = !stripAnsi(result.stdout);
                var visibleErr = filterBuildLog(stripAnsi(result.stderr || ''));
                errHead.hidden = !visibleErr;
                errHead.textContent = result.success ? 'Warnings' : 'Errors';
                statusEl.textContent = c.summary;
                recordResult(ex, kind, c.status);
            } catch (e) {
                statusEl.className = 'rust47-status rust47-failed';
                statusEl.textContent = e && e.name === 'AbortError'
                    ? 'Timed out after ' + (TIMEOUT_MS / 1000) + 's. Try again, open it in the Playground, or run it locally below.'
                    : 'Could not reach the Rust Playground (' + (e && e.message) + '). Use “Open in Playground” or the local command below.';
            } finally {
                clearTimeout(timer);
                buttons.forEach(function (b) { b.disabled = false; });
            }
        }
    }

    function init() {
        document.querySelectorAll('.rust47-exercise').forEach(function (container) {
            var script = container.nextElementSibling;
            if (!script || !script.classList.contains('rust47-data')) return;
            var ex;
            try { ex = JSON.parse(script.textContent); } catch (e) { return; }
            hydrate(container, ex);
        });
    }

    if (document.readyState === 'loading') {
        document.addEventListener('DOMContentLoaded', init);
    } else {
        init();
    }
})();
