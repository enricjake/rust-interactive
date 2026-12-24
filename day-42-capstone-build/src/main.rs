// Day 42 — Capstone Part 2: Task-Tracker with JSON Persistence + Polish
// Concepts: Day-41 domain + serde persistence, .bak backups, --db PATH flag,
// seed/demo mode with no args, eprintln + process exit codes.
//
// Usage:
//   cargo run --manifest-path day-42-capstone-build/Cargo.toml
//   cargo run --manifest-path day-42-capstone-build/Cargo.toml -- add "Buy milk"
//   cargo run --manifest-path day-42-capstone-build/Cargo.toml -- --db /tmp/my.json list
//   cargo run --manifest-path day-42-capstone-build/Cargo.toml -- complete 1
//
// TASKS:
// 1. Persist TaskStore as pretty JSON; back up the previous file to .bak.
// 2. Load-or-empty semantics: missing DB file starts empty (not an error).
// 3. Manual argv parsing incl. global `--db PATH` flag.
// 4. Human-friendly CLI: eprintln on errors, exit codes 0/1/2.
// 5. No-args run = seed demo mode (prints, saves, exits 0).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

// ---------------------------------------------------------------------------
// Domain (Day-41 core + serde). Field defaults keep old DB files loadable.
// ---------------------------------------------------------------------------

/// One to-do item. Extra serde defaults let Day-41-era JSON keep loading.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub id: u32,
    pub title: String,
    #[serde(default)]
    pub done: bool,
    #[serde(default = "default_priority")]
    pub priority: u8,
}

fn default_priority() -> u8 {
    1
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

/// In-memory store + JSON persistence. BTreeMap keeps list order by id.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct TaskStore {
    #[serde(default)]
    pub tasks: BTreeMap<u32, Task>,
    #[serde(default)]
    pub next_id: u32,
}

impl TaskStore {
    /// Empty store; ids start at 1. Also used when the DB file is missing.
    pub fn new() -> Self {
        Self {
            tasks: BTreeMap::new(),
            next_id: 1,
        }
    }

    pub fn add(&mut self, title: String) -> Result<u32, String> {
        if title.trim().is_empty() {
            return Err(String::from("task title must not be empty"));
        }
        let id = if self.next_id == 0 { 1 } else { self.next_id };
        self.next_id = id.saturating_add(1);
        self.tasks.insert(id, Task::new(id, title));
        Ok(id)
    }

    pub fn get(&self, id: u32) -> Option<&Task> {
        self.tasks.get(&id)
    }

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

    pub fn remove(&mut self, id: u32) -> bool {
        self.tasks.remove(&id).is_some()
    }

    pub fn list(&self) -> Vec<&Task> {
        self.tasks.values().collect()
    }

    pub fn filter(&self, done: bool) -> Vec<&Task> {
        self.tasks.values().filter(|t| t.done == done).collect()
    }

    pub fn len(&self) -> usize {
        self.tasks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tasks.is_empty()
    }

    pub fn count_open(&self) -> usize {
        self.tasks.values().filter(|t| !t.done).count()
    }

    /// Load from `path`. Missing file -> empty store (fresh start).
    /// Corrupt JSON -> Err with context (caller prints + exits 1).
    pub fn load(path: &Path) -> Result<Self, String> {
        match fs::read_to_string(path) {
            Ok(text) => match serde_json::from_str::<TaskStore>(&text) {
                Ok(store) => Ok(store),
                Err(err) => Err(format!("could not parse {}: {err}", path.display())),
            },
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(TaskStore::new()),
            Err(err) => Err(format!("could not read {}: {err}", path.display())),
        }
    }

    /// Save as pretty JSON. If a DB file already exists, copy it to
    /// `<path>.bak` first (best effort: a backup failure aborts the save
    /// rather than risking data loss).
    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
            && let Err(err) = fs::create_dir_all(parent)
        {
            return Err(format!("could not create {}: {err}", parent.display()));
        }
        if fs::metadata(path).is_ok() {
            let backup = backup_path(path);
            if let Err(err) = fs::copy(path, &backup) {
                return Err(format!("could not back up to {}: {err}", backup.display()));
            }
        }
        let text = match serde_json::to_string_pretty(self) {
            Ok(text) => text,
            Err(err) => return Err(format!("could not serialize tasks: {err}")),
        };
        match fs::write(path, text) {
            Ok(()) => Ok(()),
            Err(err) => Err(format!("could not write {}: {err}", path.display())),
        }
    }
}

/// `<path>.bak`: "tasks.json" -> "tasks.json.bak".
pub fn backup_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".bak");
    PathBuf::from(name)
}

pub fn default_db_path() -> PathBuf {
    PathBuf::from("/tmp/day30_tasks.json")
}

// ---------------------------------------------------------------------------
// CLI: global --db PATH + subcommands, parsed by hand.
// ---------------------------------------------------------------------------

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Add(String),
    Complete(u32),
    Remove(u32),
    List,
    Open,
    Demo,
    Help,
}

#[derive(Debug)]
pub struct Cli {
    pub db: PathBuf,
    pub command: Command,
}

/// Parse argv (without argv[0]). Supports an optional `--db PATH` anywhere
/// before the subcommand. No args -> Demo (seed mode).
pub fn parse_cli(args: &[String]) -> Result<Cli, String> {
    let mut db = default_db_path();
    let mut rest: Vec<&str> = Vec::new();
    let mut iter = args.iter().peekable();
    while let Some(arg) = iter.next() {
        if arg == "--db" {
            match iter.next() {
                Some(path) => db = PathBuf::from(path),
                None => return Err(String::from("usage: --db <PATH>")),
            }
        } else {
            rest.push(arg.as_str());
        }
    }
    let command = match rest.first() {
        None => Command::Demo,
        Some(&"add") => {
            let title = rest[1..].join(" ");
            if title.trim().is_empty() {
                return Err(String::from("usage: add <title>"));
            }
            Command::Add(title)
        }
        Some(&"complete") => match rest.get(1) {
            Some(raw) => match raw.parse::<u32>() {
                Ok(id) => Command::Complete(id),
                Err(_) => return Err(format!("invalid task id: {raw:?}")),
            },
            None => return Err(String::from("usage: complete <id>")),
        },
        Some(&"remove") => match rest.get(1) {
            Some(raw) => match raw.parse::<u32>() {
                Ok(id) => Command::Remove(id),
                Err(_) => return Err(format!("invalid task id: {raw:?}")),
            },
            None => return Err(String::from("usage: remove <id>")),
        },
        Some(&"list") => Command::List,
        Some(&"open") => Command::Open,
        Some(&"demo") => Command::Demo,
        Some(&"help" | &"-h" | &"--help") => Command::Help,
        Some(other) => return Err(format!("unknown command: {other:?} (try: help)")),
    };
    Ok(Cli { db, command })
}

pub fn format_task(task: &Task) -> String {
    let status = if task.done { "[x]" } else { "[ ]" };
    format!("{status} #{} (p{}) {}", task.id, task.priority, task.title)
}

fn print_list(store: &TaskStore, done_filter: Option<bool>) {
    let tasks: Vec<&Task> = match done_filter {
        Some(done) => store.filter(done),
        None => store.list(),
    };
    if tasks.is_empty() {
        println!("No tasks. Add one: add \"Buy milk\"");
        return;
    }
    for task in tasks {
        println!("{}", format_task(task));
    }
    println!("({} open / {} total)", store.count_open(), store.len());
}

fn print_help() {
    println!(
        "day-30 task tracker\n\nUsage:\n  tasks [--db PATH] add <title>\n  tasks [--db PATH] complete <id>\n  tasks [--db PATH] remove <id>\n  tasks [--db PATH] list\n  tasks [--db PATH] open\n  tasks [--db PATH] demo   (seed demo)\n\nDefault DB: {}",
        default_db_path().display()
    );
}

fn run_seed_demo(db: &Path) -> ExitCode {
    let mut store = TaskStore::new();
    for title in ["Ship Day 42", "Review ADR", "Celebrate 🎉"] {
        if let Err(err) = store.add(title.to_string()).map(|_| ()) {
            eprintln!("seed error: {err}");
            return ExitCode::from(1);
        }
    }
    let _ = store.complete(1);
    if let Err(err) = store.save(db) {
        eprintln!("error: {err}");
        return ExitCode::from(1);
    }
    println!("Seeded demo DB at {}:", db.display());
    print_list(&store, None);
    println!("\nTry: add \"New task\" | complete 2 | list");
    ExitCode::SUCCESS
}

fn run(cli: &Cli) -> ExitCode {
    match &cli.command {
        Command::Help => {
            print_help();
            ExitCode::SUCCESS
        }
        Command::Demo => run_seed_demo(&cli.db),
        Command::Add(title) => {
            let mut store = match TaskStore::load(&cli.db) {
                Ok(store) => store,
                Err(err) => {
                    eprintln!("error: {err}");
                    return ExitCode::from(1);
                }
            };
            match store.add(title.clone()) {
                Ok(id) => {
                    if let Err(err) = store.save(&cli.db) {
                        eprintln!("error: {err}");
                        return ExitCode::from(1);
                    }
                    println!("added #{id}: {title}");
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("error: {err}");
                    ExitCode::from(2)
                }
            }
        }
        Command::Complete(id) => {
            let mut store = match TaskStore::load(&cli.db) {
                Ok(store) => store,
                Err(err) => {
                    eprintln!("error: {err}");
                    return ExitCode::from(1);
                }
            };
            match store.complete(*id) {
                Ok(true) => {
                    if let Err(err) = store.save(&cli.db) {
                        eprintln!("error: {err}");
                        return ExitCode::from(1);
                    }
                    println!("completed #{id}");
                    ExitCode::SUCCESS
                }
                Ok(false) => {
                    println!("#{id} was already done");
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("error: {err}");
                    ExitCode::from(2)
                }
            }
        }
        Command::Remove(id) => {
            let mut store = match TaskStore::load(&cli.db) {
                Ok(store) => store,
                Err(err) => {
                    eprintln!("error: {err}");
                    return ExitCode::from(1);
                }
            };
            if store.remove(*id) {
                if let Err(err) = store.save(&cli.db) {
                    eprintln!("error: {err}");
                    return ExitCode::from(1);
                }
                println!("removed #{id}");
                ExitCode::SUCCESS
            } else {
                eprintln!("error: no task with id {id}");
                ExitCode::from(2)
            }
        }
        Command::List => match TaskStore::load(&cli.db) {
            Ok(store) => {
                print_list(&store, None);
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("error: {err}");
                ExitCode::from(1)
            }
        },
        Command::Open => match TaskStore::load(&cli.db) {
            Ok(store) => {
                print_list(&store, Some(false));
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("error: {err}");
                ExitCode::from(1)
            }
        },
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match parse_cli(&args) {
        Ok(cli) => run(&cli),
        Err(err) => {
            eprintln!("error: {err}");
            print_help();
            ExitCode::from(2)
        }
    }
}

// ---------------------------------------------------------------------------
// Tests (>=7): domain ops + persistence roundtrip via /tmp temp files.
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    fn arg_vec(words: &[&str]) -> Vec<String> {
        words.iter().map(|s| s.to_string()).collect()
    }

    fn tmp_db(tag: &str) -> PathBuf {
        PathBuf::from(format!(
            "/tmp/day30_test_{}_{}.json",
            std::process::id(),
            tag
        ))
    }

    fn cleanup(path: &Path) {
        let _ = fs::remove_file(path);
        let _ = fs::remove_file(backup_path(path));
    }

    #[test]
    fn add_complete_remove_flow() {
        let mut store = TaskStore::new();
        let id = store.add("task".to_string()).unwrap();
        assert_eq!(id, 1);
        assert!(store.complete(id).unwrap());
        assert!(!store.complete(id).unwrap());
        assert!(store.remove(id));
        assert!(store.is_empty());
    }

    #[test]
    fn add_rejects_blank_title() {
        let mut store = TaskStore::new();
        assert!(store.add("  ".to_string()).is_err());
    }

    #[test]
    fn list_order_and_open_count() {
        let mut store = TaskStore::new();
        store.add("a".to_string()).unwrap();
        store.add("b".to_string()).unwrap();
        store.complete(1).unwrap();
        let ids: Vec<u32> = store.list().iter().map(|t| t.id).collect();
        assert_eq!(ids, vec![1, 2]);
        assert_eq!(store.count_open(), 1);
        assert_eq!(store.filter(true).len(), 1);
    }

    #[test]
    fn load_missing_file_starts_empty() {
        let path = tmp_db("missing");
        cleanup(&path);
        let store = TaskStore::load(&path).unwrap();
        assert!(store.is_empty());
    }

    #[test]
    fn save_load_roundtrip_via_tmp_file() {
        let path = tmp_db("roundtrip");
        cleanup(&path);
        let mut store = TaskStore::new();
        store.add("persist me".to_string()).unwrap();
        store.complete(1).unwrap();
        store.save(&path).unwrap();
        let loaded = TaskStore::load(&path).unwrap();
        assert_eq!(loaded.len(), 1);
        assert!(loaded.get(1).unwrap().done);
        cleanup(&path);
    }

    #[test]
    fn second_save_writes_bak_backup() {
        let path = tmp_db("backup");
        cleanup(&path);
        let mut store = TaskStore::new();
        store.add("v1".to_string()).unwrap();
        store.save(&path).unwrap();
        store.add("v2".to_string()).unwrap();
        store.save(&path).unwrap();
        assert!(fs::metadata(backup_path(&path)).is_ok());
        let backup = TaskStore::load(&backup_path(&path)).unwrap();
        assert_eq!(backup.len(), 1);
        cleanup(&path);
    }

    #[test]
    fn load_corrupt_json_errors() {
        let path = tmp_db("corrupt");
        cleanup(&path);
        fs::write(&path, "{not json").unwrap();
        assert!(TaskStore::load(&path).is_err());
        cleanup(&path);
    }

    #[test]
    fn cli_parses_db_flag_and_subcommands() {
        let cli = parse_cli(&arg_vec(&["--db", "/tmp/x.json", "add", "hi"])).unwrap();
        assert_eq!(cli.db, PathBuf::from("/tmp/x.json"));
        assert_eq!(cli.command, Command::Add("hi".to_string()));
        assert_eq!(
            parse_cli(&arg_vec(&["complete", "2"])).unwrap().command,
            Command::Complete(2)
        );
        assert_eq!(parse_cli(&arg_vec(&[])).unwrap().command, Command::Demo);
    }

    #[test]
    fn cli_rejects_bad_input() {
        assert!(parse_cli(&arg_vec(&["--db"])).is_err());
        assert!(parse_cli(&arg_vec(&["complete", "abc"])).is_err());
        assert!(parse_cli(&arg_vec(&["nope"])).is_err());
        assert!(parse_cli(&arg_vec(&["add"])).is_err());
    }
}
