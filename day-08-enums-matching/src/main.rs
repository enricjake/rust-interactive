enum LogSeverity {
    Info,
    Warning,
    Critical(String), // Carries a specific subsystem message
}

fn handle_log(severity: LogSeverity) {
    // The match construct checks every possibility
    match severity {
        LogSeverity::Info => {
            println!("💡 INFO: System operating normally.");
        }
        LogSeverity::Warning => {
            println!("⚠️ WARNING: High resource usage detected.");
        }
        LogSeverity::Critical(subsystem) => {
            println!("🚨 CRITICAL ERROR: Component '{}' has crashed!", subsystem);
        }
    }
}

// Test helper: pure classification mirror of `handle_log`'s `match`.
// Returns the severity name so tests can assert without capturing stdout.
// Only called from `#[cfg(test)]` tests; `main` keeps using `handle_log`.
#[allow(dead_code)]
fn severity_label(severity: &LogSeverity) -> &'static str {
    match severity {
        LogSeverity::Info => "INFO",
        LogSeverity::Warning => "WARNING",
        LogSeverity::Critical(_) => "CRITICAL",
    }
}

fn main() {
    let log1 = LogSeverity::Info;
    let log2 = LogSeverity::Warning;
    let log3 = LogSeverity::Critical(String::from("Database"));

    handle_log(log1);
    handle_log(log2);
    handle_log(log3);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn info_label() {
        assert_eq!(severity_label(&LogSeverity::Info), "INFO");
    }

    #[test]
    fn warning_label() {
        assert_eq!(severity_label(&LogSeverity::Warning), "WARNING");
    }

    #[test]
    fn critical_label() {
        let log = LogSeverity::Critical(String::from("Database"));
        assert_eq!(severity_label(&log), "CRITICAL");
    }

    #[test]
    fn critical_label_ignores_payload() {
        for subsystem in ["Database", "Network", ""] {
            let log = LogSeverity::Critical(subsystem.to_string());
            assert_eq!(severity_label(&log), "CRITICAL");
        }
    }

    #[test]
    fn critical_carries_subsystem_message() {
        let log = LogSeverity::Critical(String::from("Database"));
        match &log {
            LogSeverity::Critical(subsystem) => assert_eq!(subsystem, "Database"),
            _ => panic!("expected Critical variant"),
        }
    }

    #[test]
    fn handle_log_does_not_panic_for_all_variants() {
        handle_log(LogSeverity::Info);
        handle_log(LogSeverity::Warning);
        handle_log(LogSeverity::Critical(String::from("Database")));
    }
}
