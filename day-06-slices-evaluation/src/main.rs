// Define a custom struct to group related data
struct OperationalLog {
    service_name: String,
    severity_threshold: u32,
    failure_count: u32,
}

impl OperationalLog {
    // A method that borrows the instance immutably to inspect fields
    fn display_status(&self) {
        println!(
            "Service: '{}' (Threshold: {})",
            self.service_name, self.severity_threshold
        );
    }

    // A method that requires a mutable borrow to modify internal state
    fn record_failure(&mut self, impact_score: u32) {
        if impact_score >= self.severity_threshold {
            self.failure_count += 1;
            println!("⚠️ Alert! Severe impact registered: {}", impact_score);
        } else {
            println!("System stable. Minor impact ignored: {}", impact_score);
        }
    }
}

fn main() {
    // Instantiate a mutable instance of our struct
    let mut core_log = OperationalLog {
        service_name: String::from("dorkserver_backend"),
        severity_threshold: 50,
        failure_count: 0,
    };

    core_log.display_status();

    // An array of simulated data points to iterate over
    let simulated_impacts = [12, 55, 34, 89, 42];

    println!("\n--- Starting Data Evaluation Loop ---");
    // Use a safe for loop to step through the collection
    for impact in simulated_impacts.iter() {
        core_log.record_failure(*impact);
    }

    println!(
        "\nTotal severe failures recorded: {}",
        core_log.failure_count
    );

    println!("\n--- Evaluating Impact Scores ---");
    for impact in simulated_impacts {
        let is_severe = evaluate_impact(impact, core_log.severity_threshold);
        println!(
            "Impact Score: {} | Meets Severity Threshold: {}",
            impact, is_severe
        );
    }
    test_evaluate_impact();
    test_record_failure();
}

fn evaluate_impact(impact_score: u32, threshold: u32) -> bool {
    impact_score >= threshold
}

fn test_evaluate_impact() {
    assert!(evaluate_impact(60, 50));
    assert!(!evaluate_impact(45, 50));
    assert!(evaluate_impact(50, 50));
}

fn test_record_failure() {
    let mut log = OperationalLog {
        service_name: String::from("test_service"),
        severity_threshold: 50,
        failure_count: 0,
    };

    log.record_failure(60);
    assert_eq!(log.failure_count, 1);

    log.record_failure(40);
    assert_eq!(log.failure_count, 1); // Should not increment

    log.record_failure(50);
    assert_eq!(log.failure_count, 2); // Should increment
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn impact_above_threshold_is_severe() {
        assert!(evaluate_impact(60, 50));
        assert!(evaluate_impact(89, 50));
    }

    #[test]
    fn impact_below_threshold_is_not_severe() {
        assert!(!evaluate_impact(45, 50));
        assert!(!evaluate_impact(12, 50));
    }

    #[test]
    fn impact_at_threshold_is_severe() {
        assert!(evaluate_impact(50, 50));
    }

    #[test]
    fn impact_with_zero_threshold() {
        assert!(evaluate_impact(0, 0));
        assert!(!evaluate_impact(0, 1));
    }

    #[test]
    fn record_failure_increments_on_severe() {
        let mut log = OperationalLog {
            service_name: String::from("test_service"),
            severity_threshold: 50,
            failure_count: 0,
        };
        log.record_failure(60);
        assert_eq!(log.failure_count, 1);
    }

    #[test]
    fn record_failure_ignores_minor_impact() {
        let mut log = OperationalLog {
            service_name: String::from("test_service"),
            severity_threshold: 50,
            failure_count: 0,
        };
        log.record_failure(40);
        assert_eq!(log.failure_count, 0);
        log.record_failure(12);
        assert_eq!(log.failure_count, 0);
    }

    #[test]
    fn record_failure_boundary_and_sequence() {
        let mut log = OperationalLog {
            service_name: String::from("test_service"),
            severity_threshold: 50,
            failure_count: 0,
        };
        log.record_failure(60);
        assert_eq!(log.failure_count, 1);
        log.record_failure(40);
        assert_eq!(log.failure_count, 1);
        log.record_failure(50);
        assert_eq!(log.failure_count, 2);
    }
}
