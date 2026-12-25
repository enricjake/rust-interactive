// Day 44 — Capstone Part 1: Task-Tracker Design + Scaffold (STDLIB ONLY)
// Concepts: domain modelling (Task struct), in-memory store (BTreeMap),
// pure CRUD ops returning values (no I/O inside), manual argv parsing.
//
// Run demo: `cargo run --manifest-path day-44-capstone-design/Cargo.toml`
// Tests:    `cargo test --manifest-path day-44-capstone-design/Cargo.toml`
//
// TASKS:
// 1. Model `Task` + `TaskStore` with deterministic (BTreeMap) ordering.
// 2. Implement pure ops: add / complete / remove / list / filter.
// 3. Parse CLI args by hand into a `Command` enum (no clap yet).
// 4. Demo store ops in main(); persistence lands on Day 45.

use std::collections::BTreeMap;
use std::env;

// ---------------------------------------------------------------------------
// Domain: a single tracked task.
// ---------------------------------------------------------------------------

/// One to-do item. `id` is assigned by the store; all other fields are data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub done: bool,
    /// 0 (lowest) ..= 3 (highest). Kept as a plain u8 to stay std-only.
    pub priority: u8,
}

impl Task {
    pub fn new(id: u32, title: String) -> Self {
        Self {
            id,
            title,
            done: false,
            priority: 1,
        }
    }
}

// ---------------------------------------------------------------------------
// Store: in-memory BTreeMap so `list()` order is deterministic by id.
// ---------------------------------------------------------------------------

/// In-memory task database. All methods are pure w.r.t. I/O (no fs, no
///println inside) so they are trivially unit-testable. Day 45 adds JSON
/// persistence around this exact type.
#[derive(Debug, Default)]
pub struct TaskStore {
    tasks: BTreeMap<u32, Task>,
    next_id: u32,
}

impl TaskStore {
    /// Fresh empty store (ids start at 1, friendlier for humans).
    pub fn new() -> Self {
        Self {
            tasks: BTreeMap::new(),
            next_id: 1,
        }
    }

    /// Insert a task; returns its assigned id. Empty titles are rejected.
    pub fn add(&mut self, title: String) -> Result<u32, String> {
        if title.trim().is_empty() {
            return Err(String::from("task title must not be empty"));
        }
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        self.tasks.insert(id, Task::new(id, title));
        Ok(id)
    }

    /// Look up one task by id.
    pub fn get(&self, id: u32) -> Option<&Task> {
        self.tasks.get(&id)
    }

    /// Mark a task done. `Ok(true)` = flipped now, `Ok(false)` = was
    /// already done, `Err` = unknown id.
    pub fn complete(&mut self, id: u32) -> Result<bool, String> {
        match self.tasks.get_mut(&id) {
            Some(task) => {
                if task.done {
                    Ok(false)
                } else {
                    task.done = true;
                    Ok(true)
                }
            }
            None => Err(format!("no task with id {id}")),
        }
    }

    /// Remove a task. Returns true if something was actually removed.
    pub fn remove(&mut self, id: u32) -> bool {
        self.tasks.remove(&id).is_some()
    }

    /// All tasks in ascending id order (BTreeMap iteration order).
    pub fn list(&self) -> Vec<&Task> {
        self.tasks.values().collect()
    }

    /// Tasks filtered by completion flag, still in id order.
    pub fn filter(&self, done: bool) -> Vec<&Task> {
        self.tasks.values().filter(|t| t.done == done).collect()
    }

    /// Number of tasks stored.
    pub fn len(&self) -> usize {
        self.tasks.len()
    }

    /// True when no tasks are stored.
    pub fn is_empty(&self) -> bool {
        self.tasks.is_empty()
    }

    /// Number of still-open tasks.
    pub fn count_open(&self) -> usize {
        self.tasks.values().filter(|t| !t.done).count()
    }
}

// ---------------------------------------------------------------------------
// Manual CLI parsing (no clap): argv -> Command.
// ---------------------------------------------------------------------------

/// User intent parsed from argv (without the program name).
#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Add(String),
    Complete(u32),
    Remove(u32),
    List,
    ListOpen,
    Help,
}

/// Parse raw args (already stripped of argv[0]) into a Command.
/// Never panics: bad numbers and missing values become `Err(String)`.
pub fn parse_args(args: &[String]) -> Result<Command, String> {
    match args.first().map(String::as_str) {
        None => Ok(Command::Help),
        Some("add") => {
            let title = args[1..].join(" ");
            if title.trim().is_empty() {
                Err(String::from("usage: add <title>"))
            } else {
                Ok(Command::Add(title))
            }
        }
        Some("complete") => match args.get(1) {
            Some(raw) => match raw.parse::<u32>() {
                Ok(id) => Ok(Command::Complete(id)),
                Err(_) => Err(format!("invalid task id: {raw:?}")),
            },
            None => Err(String::from("usage: complete <id>")),
        },
        Some("remove") => match args.get(1) {
            Some(raw) => match raw.parse::<u32>() {
                Ok(id) => Ok(Command::Remove(id)),
                Err(_) => Err(format!("invalid task id: {raw:?}")),
            },
            None => Err(String::from("usage: remove <id>")),
        },
        Some("list") => Ok(Command::List),
        Some("open") => Ok(Command::ListOpen),
        Some("help" | "-h" | "--help") => Ok(Command::Help),
        Some(other) => Err(format!("unknown command: {other:?} (try: help)")),
    }
}

/// One-line rendering of a task for the demo/CLI.
pub fn format_task(task: &Task) -> String {
    let status = if task.done { "[x]" } else { "[ ]" };
    format!("{status} #{} (p{}) {}", task.id, task.priority, task.title)
}

// ---------------------------------------------------------------------------
// Demo entry point.
// ---------------------------------------------------------------------------

fn run_demo() {
    println!("=== Day 44: task-tracker design demo (in-memory) ===\n");

    let mut store = TaskStore::new();
    let seed = ["Write ADR", "Sketch Day-45 plan", "Review serde model"];
    for title in seed {
        match store.add(title.to_string()) {
            Ok(id) => println!("added #{id}: {title}"),
            Err(err) => eprintln!("add failed: {err}"),
        }
    }
    // Mark #1 done to show the status flip + filter views.
    match store.complete(1) {
        Ok(true) => println!("completed #1"),
        Ok(false) => println!("#1 was already done"),
        Err(err) => eprintln!("complete failed: {err}"),
    }

    println!("\nAll tasks:");
    for task in store.list() {
        println!("  {}", format_task(task));
    }
    println!("\nOpen tasks ({}):", store.count_open());
    for task in store.filter(false) {
        println!("  {}", format_task(task));
    }

    // Show the manual arg parser on the real argv (minus program name).
    let argv: Vec<String> = env::args().skip(1).collect();
    match parse_args(&argv) {
        Ok(cmd) => println!("\nParsed CLI args {argv:?} -> {cmd:?}"),
        Err(err) => println!("\nCLI parse note: {err}"),
    }
    println!("\nPersistence (JSON file + .bak) arrives on Day 45.");
}

fn main() {
    run_demo();
}

// ---------------------------------------------------------------------------
// Tests (>=7): store ops + arg parser.
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    fn arg_vec(words: &[&str]) -> Vec<String> {
        words.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn add_assigns_incrementing_ids() {
        let mut store = TaskStore::new();
        assert_eq!(store.add("a".to_string()).unwrap(), 1);
        assert_eq!(store.add("b".to_string()).unwrap(), 2);
        assert_eq!(store.len(), 2);
    }

    #[test]
    fn add_rejects_blank_titles() {
        let mut store = TaskStore::new();
        assert!(store.add("   ".to_string()).is_err());
        assert!(store.is_empty());
    }

    #[test]
    fn complete_flips_then_reports_already_done() {
        let mut store = TaskStore::new();
        let id = store.add("task".to_string()).unwrap();
        assert!(store.complete(id).unwrap());
        assert!(store.get(id).unwrap().done);
        assert!(!store.complete(id).unwrap());
    }

    #[test]
    fn complete_unknown_id_errors() {
        let mut store = TaskStore::new();
        assert!(store.complete(99).is_err());
    }

    #[test]
    fn remove_deletes_and_returns_presence() {
        let mut store = TaskStore::new();
        let id = store.add("gone".to_string()).unwrap();
        assert!(store.remove(id));
        assert!(!store.remove(id));
        assert!(store.get(id).is_none());
    }

    #[test]
    fn list_is_in_id_order_and_filter_splits() {
        let mut store = TaskStore::new();
        store.add("one".to_string()).unwrap();
        store.add("two".to_string()).unwrap();
        store.add("three".to_string()).unwrap();
        store.complete(2).unwrap();
        let ids: Vec<u32> = store.list().iter().map(|t| t.id).collect();
        assert_eq!(ids, vec![1, 2, 3]);
        assert_eq!(store.filter(true).len(), 1);
        assert_eq!(store.filter(false).len(), 2);
        assert_eq!(store.count_open(), 2);
    }

    #[test]
    fn parse_add_command() {
        let args = arg_vec(&["add", "buy", "milk"]);
        assert_eq!(
            parse_args(&args).unwrap(),
            Command::Add("buy milk".to_string())
        );
    }

    #[test]
    fn parse_complete_remove_and_lists() {
        assert_eq!(
            parse_args(&arg_vec(&["complete", "3"])).unwrap(),
            Command::Complete(3)
        );
        assert_eq!(
            parse_args(&arg_vec(&["remove", "2"])).unwrap(),
            Command::Remove(2)
        );
        assert_eq!(parse_args(&arg_vec(&["list"])).unwrap(), Command::List);
        assert_eq!(parse_args(&arg_vec(&["open"])).unwrap(), Command::ListOpen);
        assert_eq!(parse_args(&[]).unwrap(), Command::Help);
    }

    #[test]
    fn parse_rejects_bad_input() {
        assert!(parse_args(&arg_vec(&["complete", "abc"])).is_err());
        assert!(parse_args(&arg_vec(&["remove"])).is_err());
        assert!(parse_args(&arg_vec(&["frobnicate"])).is_err());
        assert!(parse_args(&arg_vec(&["add"])).is_err());
    }
}
