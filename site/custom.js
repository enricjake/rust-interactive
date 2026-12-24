// Progress + drafts/results storage for the 47 Days of Rust book.
//
// v2 state lives under 'rust47:v2' ({progress, drafts, results, settings}).
// Task-list checkboxes migrated from the legacy 'rust47-progress-v1' key
// (kept mirrored for one release so old tabs/caches keep working).
// Exposes window.Rust47Store for site/playground.js. Per-browser only.
(function () {
    var V1 = 'rust47-progress-v1';
    var V2 = 'rust47:v2';

    function load(key) {
        try { return JSON.parse(localStorage.getItem(key)) || {}; }
        catch (e) { return {}; }
    }
    function state() {
        var s = load(V2);
        if (!s.progress) s.progress = {};
        if (!s.drafts) s.drafts = {};
        if (!s.results) s.results = {};
        var v1 = load(V1);
        Object.keys(v1).forEach(function (k) {
            if (!(k in s.progress)) s.progress[k] = v1[k];
        });
        return s;
    }
    function save(s) {
        try {
            localStorage.setItem(V2, JSON.stringify(s));
            localStorage.setItem(V1, JSON.stringify(s.progress || {}));
        } catch (e) { /* private mode / quota */ }
    }

    window.Rust47Store = {
        state: state,
        save: save,
        exportJson: function () { return JSON.stringify(state(), null, 2); },
        importJson: function (text) {
            var parsed = JSON.parse(text);
            if (!parsed || typeof parsed !== 'object' || !parsed.progress) {
                throw new Error('Not a Rust47 progress file (missing "progress").');
            }
            save({
                progress: parsed.progress || {},
                drafts: parsed.drafts || {},
                results: parsed.results || {},
                settings: parsed.settings || {},
            });
        },
        reset: function () {
            try { localStorage.removeItem(V2); localStorage.removeItem(V1); } catch (e) { /* ignore */ }
        },
    };

    function labelOf(box) {
        var li = box.closest('li');
        return li ? li.textContent.trim().replace(/\s+/g, ' ').slice(0, 120) : '';
    }

    function initCheckboxes() {
        var s = state();
        document.querySelectorAll('main input[type="checkbox"]').forEach(function (box) {
            box.disabled = false;
            var id = window.location.pathname + '|' + labelOf(box);
            box.dataset.progressId = id;
            if (s.progress[id]) box.checked = true;
            box.addEventListener('change', function () {
                var cur = state();
                cur.progress[id] = box.checked;
                save(cur);
            });
        });
    }

    function initProgressTools() {
        if (!/STUDY-GUIDE/.test(window.location.pathname)) return;
        var main = document.querySelector('main');
        if (!main) return;
        var wrap = document.createElement('section');
        wrap.className = 'rust47-progress-tools';
        var h = document.createElement('h2');
        h.textContent = 'Your progress data';
        wrap.appendChild(h);
        var p = document.createElement('p');
        p.textContent = 'Checkboxes, editor drafts, and exercise results are stored only in this browser '
            + '(localStorage). Export a backup file to move them to another browser or device.';
        wrap.appendChild(p);

        var bar = document.createElement('div');
        bar.className = 'rust47-bar';

        var exportBtn = document.createElement('button');
        exportBtn.type = 'button';
        exportBtn.className = 'rust47-btn';
        exportBtn.textContent = 'Export progress JSON';
        exportBtn.addEventListener('click', function () {
            var blob = new Blob([window.Rust47Store.exportJson()], { type: 'application/json' });
            var a = document.createElement('a');
            a.href = URL.createObjectURL(blob);
            a.download = 'rust47-progress.json';
            a.click();
            setTimeout(function () { URL.revokeObjectURL(a.href); }, 1000);
        });

        var importBtn = document.createElement('button');
        importBtn.type = 'button';
        importBtn.className = 'rust47-btn';
        importBtn.textContent = 'Import progress JSON…';
        var fileInput = document.createElement('input');
        fileInput.type = 'file';
        fileInput.accept = 'application/json,.json';
        fileInput.hidden = true;
        importBtn.addEventListener('click', function () { fileInput.click(); });
        fileInput.addEventListener('change', function () {
            var f = fileInput.files && fileInput.files[0];
            if (!f) return;
            f.text().then(function (text) {
                window.Rust47Store.importJson(text);
                window.location.reload();
            }).catch(function () {
                window.alert('Could not import that file — it does not look like a Rust47 progress export.');
            });
        });

        var resetBtn = document.createElement('button');
        resetBtn.type = 'button';
        resetBtn.className = 'rust47-btn';
        resetBtn.textContent = 'Reset all progress…';
        resetBtn.addEventListener('click', function () {
            if (window.confirm('Erase all checkboxes, drafts, and results in this browser?')) {
                window.Rust47Store.reset();
                window.location.reload();
            }
        });

        bar.append(exportBtn, importBtn, resetBtn, fileInput);
        wrap.appendChild(bar);
        main.appendChild(wrap);
    }

    document.addEventListener('DOMContentLoaded', function () {
        initCheckboxes();
        initProgressTools();
    });
})();
