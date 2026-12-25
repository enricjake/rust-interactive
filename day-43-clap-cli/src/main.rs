// Day 43 — Production CLIs with `clap`
//
// Day 44 parsed arguments by hand to show what `Config::build` does. Real CLIs
// use `clap`, which gives you:
//
//   derive API      -> one struct describes the whole interface
//   subcommands     -> `taskctl add`, `taskctl list`, ...
//   value parsers   -> ranges, enums, paths validated before `main` runs
//   env fallbacks   -> `--database` or `DAY45_DB`
//   help/version    -> generated, consistent, and testable
//
// The golden rule: keep parsing pure. `Cli::try_parse_from` can be tested without
// spawning a process or touching the environment.

use std::error::Error;
use std::path::{Path, PathBuf};

use clap::{Parser, Subcommand, ValueEnum};
use serde::{Deserialize, Serialize};

#[derive(Debug, Parser)]
#[command(
    name = "taskctl",
    bin_name = "taskctl",
    version,
    about = "A small task manager",
    long_about = "A teaching CLI: subcommands, typed values, env fallbacks, and a TOML config file."
)]
struct Cli {
    /// Increase verbosity (-v, -vv)
    #[arg(short, long, action = clap::ArgAction::Count, global = true)]
    verbose: u8,

    /// Path to the config file
    #[arg(long, global = true, value_name = "FILE")]
    config: Option<PathBuf>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Add a task
    Add {
        /// Task title
        title: String,

        /// Priority from 1 (low) to 5 (high)
        #[arg(
            short,
            long,
            value_parser = clap::value_parser!(u8).range(1..=5),
            default_value_t = 3
        )]
        priority: u8,

        /// Database file (falls back to DAY45_DB)
        #[arg(long, env = "DAY45_DB", default_value = "tasks.toml")]
        database: PathBuf,
    },

    /// List tasks
    List {
        /// Filter by status
        #[arg(long, value_enum, default_value_t = Status::All)]
        status: Status,
    },

    /// Remove a task by id
    Remove {
        /// Task id (must be >= 1)
        #[arg(value_parser = clap::value_parser!(u64).range(1..))]
        id: u64,

        /// Skip the confirmation prompt
        #[arg(long)]
        force: bool,
    },

    /// Print the effective configuration
    ShowConfig,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Status {
    All,
    Done,
    Pending,
}

// ---------------------------------------------------------------------------
// Config file (serde + toml)
// ---------------------------------------------------------------------------

fn default_database() -> PathBuf {
    PathBuf::from("tasks.toml")
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
struct Config {
    #[serde(default = "default_database")]
    database: PathBuf,
    #[serde(default)]
    verbose: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            database: default_database(),
            verbose: false,
        }
    }
}

fn load_config(path: Option<&Path>) -> Result<Config, Box<dyn Error>> {
    match path {
        Some(path) => {
            let text = std::fs::read_to_string(path)?;
            Ok(toml::from_str(&text)?)
        }
        None => Ok(Config::default()),
    }
}

// ---------------------------------------------------------------------------
// Demo
// ---------------------------------------------------------------------------

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let config = load_config(cli.config.as_deref())?;

    println!("verbose = {}", cli.verbose);
    println!("config  = {config:?}");

    match cli.command {
        Command::Add {
            title,
            priority,
            database,
        } => {
            println!(
                "add: {title:?} (priority {priority}) -> {}",
                database.display()
            );
        }
        Command::List { status } => println!("list: status = {status:?}"),
        Command::Remove { id, force } => println!("remove: id = {id}, force = {force}"),
        Command::ShowConfig => println!("effective config = {config:?}"),
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Cli {
        Cli::try_parse_from(args).expect("valid arguments")
    }

    #[test]
    fn parses_add_with_default_priority() {
        let cli = parse(&["taskctl", "add", "write docs"]);
        match cli.command {
            Command::Add {
                title, priority, ..
            } => {
                assert_eq!(title, "write docs");
                assert_eq!(priority, 3);
            }
            other => panic!("unexpected command: {other:?}"),
        }
    }

    #[test]
    fn parses_add_with_explicit_priority() {
        let cli = parse(&["taskctl", "add", "ship", "--priority", "5"]);
        match cli.command {
            Command::Add { priority, .. } => assert_eq!(priority, 5),
            other => panic!("unexpected command: {other:?}"),
        }
    }

    #[test]
    fn rejects_priority_out_of_range() {
        assert!(Cli::try_parse_from(["taskctl", "add", "ship", "--priority", "9"]).is_err());
        assert!(Cli::try_parse_from(["taskctl", "add", "ship", "--priority", "0"]).is_err());
    }

    #[test]
    fn rejects_zero_id() {
        assert!(Cli::try_parse_from(["taskctl", "remove", "0"]).is_err());
    }

    #[test]
    fn parses_status_enum() {
        let cli = parse(&["taskctl", "list", "--status", "done"]);
        match cli.command {
            Command::List { status } => assert_eq!(status, Status::Done),
            other => panic!("unexpected command: {other:?}"),
        }
    }

    #[test]
    fn counts_verbose_flags() {
        let cli = parse(&["taskctl", "-vv", "show-config"]);
        assert_eq!(cli.verbose, 2);
    }

    #[test]
    fn missing_title_is_an_error() {
        assert!(Cli::try_parse_from(["taskctl", "add"]).is_err());
    }

    #[test]
    fn loads_config_from_toml() {
        let dir = std::env::temp_dir().join(format!("day45-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("create dir");
        let path = dir.join("config.toml");
        std::fs::write(&path, "database = \"custom.toml\"\nverbose = true\n").expect("write");

        let config = load_config(Some(&path)).expect("load config");
        assert_eq!(config.database, PathBuf::from("custom.toml"));
        assert!(config.verbose);

        std::fs::remove_dir_all(&dir).expect("cleanup");
    }

    #[test]
    fn default_config_is_usable() {
        assert_eq!(Config::default().database, PathBuf::from("tasks.toml"));
        assert!(!Config::default().verbose);
    }
}
