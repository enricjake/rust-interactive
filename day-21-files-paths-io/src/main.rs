// Day 21 — Files, Paths, I/O & Log Parsing
//
// Programs live on a filesystem. This day covers the parts of `std` that every
// CLI eventually needs, plus two crates that make text processing practical:
//
//   std::path::{Path, PathBuf}  -> platform-correct path handling
//   std::fs                     -> read, write, create_dir_all, rename, read_dir
//   std::io::{BufReader, BufWriter, Write} -> buffered I/O
//   regex                       -> parse structured lines
//   chrono                      -> parse timestamps
//
// Atomic write pattern: write to `<file>.tmp`, flush, then `rename` over the
// destination. A crash leaves either the old file or the new one, never half.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;
use std::fs::{self, File};
use std::io::{self, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::NaiveDateTime;
use regex::Regex;

// ---------------------------------------------------------------------------
// 1. Domain types
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Level {
    Debug,
    Info,
    Warn,
    Error,
}

impl FromStr for Level {
    type Err = ParseLogError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "DEBUG" => Ok(Self::Debug),
            "INFO" => Ok(Self::Info),
            "WARN" => Ok(Self::Warn),
            "ERROR" => Ok(Self::Error),
            other => Err(ParseLogError::UnknownLevel(other.to_string())),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct LogEntry {
    timestamp: NaiveDateTime,
    level: Level,
    message: String,
}

#[derive(Debug)]
enum ParseLogError {
    NoMatch,
    BadTimestamp(chrono::ParseError),
    UnknownLevel(String),
}

impl fmt::Display for ParseLogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoMatch => f.write_str("line does not match the log format"),
            Self::BadTimestamp(error) => write!(f, "bad timestamp: {error}"),
            Self::UnknownLevel(level) => write!(f, "unknown level: {level}"),
        }
    }
}

impl Error for ParseLogError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::BadTimestamp(error) => Some(error),
            Self::NoMatch | Self::UnknownLevel(_) => None,
        }
    }
}

// ---------------------------------------------------------------------------
// 2. Parsing
// ---------------------------------------------------------------------------

fn parse_line(line: &str, pattern: &Regex) -> Result<LogEntry, ParseLogError> {
    let captures = pattern.captures(line).ok_or(ParseLogError::NoMatch)?;

    let timestamp = captures.name("ts").ok_or(ParseLogError::NoMatch)?.as_str();
    let level = captures
        .name("level")
        .ok_or(ParseLogError::NoMatch)?
        .as_str()
        .parse()?;
    let message = captures.name("msg").ok_or(ParseLogError::NoMatch)?.as_str();

    let timestamp = NaiveDateTime::parse_from_str(timestamp, "%Y-%m-%dT%H:%M:%S")
        .map_err(ParseLogError::BadTimestamp)?;

    Ok(LogEntry {
        timestamp,
        level,
        message: message.to_string(),
    })
}

// ---------------------------------------------------------------------------
// 3. Reading and writing
// ---------------------------------------------------------------------------

fn read_log(path: &Path, pattern: &Regex) -> Result<Vec<LogEntry>, Box<dyn Error>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut entries = Vec::new();

    for line in io::BufRead::lines(reader) {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        entries.push(parse_line(&line, pattern)?);
    }

    Ok(entries)
}

fn summarize(entries: &[LogEntry]) -> BTreeMap<Level, usize> {
    let mut counts = BTreeMap::new();
    for entry in entries {
        *counts.entry(entry.level).or_insert(0) += 1;
    }
    counts
}

fn write_report(path: &Path, summary: &BTreeMap<Level, usize>) -> io::Result<()> {
    let temporary = path.with_extension("tmp");
    {
        let file = File::create(&temporary)?;
        let mut writer = BufWriter::new(file);
        for (level, count) in summary {
            writeln!(writer, "{level:?}: {count}")?;
        }
        writer.flush()?;
    }
    // Atomic on the same filesystem: the destination is never half-written.
    fs::rename(&temporary, path)
}

fn list_files(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if entry.file_type()?.is_file() {
            files.push(entry.path());
        }
    }
    files.sort();
    Ok(files)
}

// ---------------------------------------------------------------------------
// 4. Demo plumbing
// ---------------------------------------------------------------------------

fn make_temp_dir() -> io::Result<PathBuf> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(io::Error::other)?
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("day35-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

const SAMPLE_LOG: &str = "\
2026-12-01T09:00:00 INFO  server started
2026-12-01T09:00:05 DEBUG config loaded
2026-12-01T09:01:00 WARN  slow request took 1200ms
2026-12-01T09:02:00 ERROR database timeout
2026-12-01T09:02:30 INFO  retrying connection
";

fn main() -> Result<(), Box<dyn Error>> {
    let dir = make_temp_dir()?;
    let log_path = dir.join("app.log");
    let report_path = dir.join("summary.txt");

    fs::write(&log_path, SAMPLE_LOG)?;

    let pattern = Regex::new(r"^(?P<ts>\S+)\s+(?P<level>[A-Z]+)\s+(?P<msg>.+)$")?;
    let entries = read_log(&log_path, &pattern)?;

    println!("--- Parsed {} entries ---", entries.len());
    for entry in &entries {
        println!("{} [{:?}] {}", entry.timestamp, entry.level, entry.message);
    }

    println!("\n--- Summary ---");
    let summary = summarize(&entries);
    for (level, count) in &summary {
        println!("{level:?}: {count}");
    }

    println!("\n--- Atomic write ---");
    write_report(&report_path, &summary)?;
    println!("report = {}", fs::read_to_string(&report_path)?);

    println!("--- Path operations ---");
    println!("file_name      = {:?}", report_path.file_name());
    println!("extension      = {:?}", report_path.extension());
    println!("with_extension = {:?}", report_path.with_extension("log"));
    println!("parent         = {:?}", report_path.parent());

    println!("\n--- Directory listing ---");
    for file in list_files(&dir)? {
        println!("{}", file.file_name().unwrap_or_default().to_string_lossy());
    }

    fs::remove_dir_all(&dir)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pattern() -> Regex {
        Regex::new(r"^(?P<ts>\S+)\s+(?P<level>[A-Z]+)\s+(?P<msg>.+)$").expect("valid regex")
    }

    fn temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock after epoch")
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("day35-test-{}-{label}-{nanos}", std::process::id()));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn parses_a_valid_line() {
        let entry =
            parse_line("2026-12-01T09:00:00 INFO server started", &pattern()).expect("valid line");
        assert_eq!(entry.level, Level::Info);
        assert_eq!(entry.message, "server started");
        assert_eq!(entry.timestamp.to_string(), "2026-12-01 09:00:00");
    }

    #[test]
    fn rejects_a_malformed_line() {
        assert!(matches!(
            parse_line("not a log line", &pattern()),
            Err(ParseLogError::NoMatch)
        ));
    }

    #[test]
    fn rejects_a_bad_timestamp() {
        let error = parse_line("2026-13-99T09:00:00 INFO nope", &pattern()).expect_err("bad date");
        assert!(matches!(error, ParseLogError::BadTimestamp(_)));
        assert!(error.source().is_some());
    }

    #[test]
    fn rejects_an_unknown_level() {
        assert!(matches!(
            parse_line("2026-12-01T09:00:00 TRACE nope", &pattern()),
            Err(ParseLogError::UnknownLevel(level)) if level == "TRACE"
        ));
    }

    #[test]
    fn summarizes_by_level_in_order() {
        let entries = read_log_from_str(SAMPLE_LOG);
        let summary = summarize(&entries);
        assert_eq!(summary.get(&Level::Debug), Some(&1));
        assert_eq!(summary.get(&Level::Info), Some(&2));
        assert_eq!(summary.get(&Level::Warn), Some(&1));
        assert_eq!(summary.get(&Level::Error), Some(&1));
        let levels: Vec<_> = summary.keys().copied().collect();
        assert_eq!(
            levels,
            vec![Level::Debug, Level::Info, Level::Warn, Level::Error]
        );
    }

    fn read_log_from_str(text: &str) -> Vec<LogEntry> {
        text.lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| parse_line(line, &pattern()).expect("valid sample line"))
            .collect()
    }

    #[test]
    fn writes_and_reads_a_report_atomically() {
        let dir = temp_dir("report");
        let path = dir.join("summary.txt");
        let summary = BTreeMap::from([(Level::Info, 2), (Level::Error, 1)]);

        write_report(&path, &summary).expect("write report");
        let text = fs::read_to_string(&path).expect("read report");
        assert_eq!(text, "Info: 2\nError: 1\n");
        assert!(!path.with_extension("tmp").exists());

        fs::remove_dir_all(&dir).expect("cleanup");
    }

    #[test]
    fn lists_only_files() {
        let dir = temp_dir("listing");
        fs::write(dir.join("a.log"), "x").expect("write a");
        fs::write(dir.join("b.txt"), "y").expect("write b");
        fs::create_dir(dir.join("nested")).expect("create nested");

        let files = list_files(&dir).expect("list");
        assert_eq!(files.len(), 2);
        assert!(files.iter().all(|path| path.is_file()));

        fs::remove_dir_all(&dir).expect("cleanup");
    }
}
