// Enable task-list checkboxes across the book and persist them in
// localStorage, keyed by page + the checkbox's label text. This turns the
// README progress tracker (and every day's Definition of Done list) into a
// working tracker that survives reloads. State is per-browser only.
(function () {
    var KEY = 'rust47-progress-v1';
    function load() {
        try { return JSON.parse(localStorage.getItem(KEY)) || {}; }
        catch (e) { return {}; }
    }
    function save(state) {
        try { localStorage.setItem(KEY, JSON.stringify(state)); } catch (e) { /* private mode */ }
    }
    function labelOf(box) {
        var li = box.closest('li');
        return li ? li.textContent.trim().replace(/\s+/g, ' ').slice(0, 120) : '';
    }
    document.addEventListener('DOMContentLoaded', function () {
        var state = load();
        var boxes = document.querySelectorAll('main input[type="checkbox"]');
        boxes.forEach(function (box) {
            box.disabled = false;
            var id = window.location.pathname + '|' + labelOf(box);
            box.dataset.progressId = id;
            if (state[id]) { box.checked = true; }
            box.addEventListener('change', function () {
                state[id] = box.checked;
                save(state);
            });
        });
    });
})();
