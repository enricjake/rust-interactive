struct Package {
    name: String,
    weight: f64,
    expedited: bool,
    tracking_number: u32,
}

impl Package {
    // Method to calculate shipping cost based on weight and speed
    fn calculate_shipping(&self) -> f64 {
        let base_rate = self.weight * 2.5;
        if self.expedited {
            base_rate + 15.0
        } else {
            base_rate
        }
    }

    // Method to display package details
    fn print_manifest(&self) {
        println!(
            "Package: '{}' | Weight: {}kg | Expedited: {} | Tracking Number: {:06}",
            self.name, self.weight, self.expedited, self.tracking_number
        );
    }
}

fn main() {
    let pkg1 = Package {
        name: String::from("Mechanical Keyboard"),
        weight: 1.2,
        expedited: true,
        tracking_number: 1,
    };

    let pkg2 = Package {
        name: String::from("Rust Programming Textbook"),
        weight: 0.8,
        expedited: false,
        tracking_number: 2,
    };

    // Print manifests using methods
    pkg1.print_manifest();
    println!("Shipping Cost: ${:.2}", pkg1.calculate_shipping());

    println!("-----------------------------");

    pkg2.print_manifest();
    println!("Shipping Cost: ${:.2}", pkg2.calculate_shipping());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn standard_package(weight: f64) -> Package {
        Package {
            name: String::from("Test"),
            weight,
            expedited: false,
            tracking_number: 42,
        }
    }

    fn expedited_package(weight: f64) -> Package {
        Package {
            name: String::from("Test"),
            weight,
            expedited: true,
            tracking_number: 7,
        }
    }

    #[test]
    fn standard_shipping_is_weight_times_rate() {
        assert_eq!(standard_package(1.0).calculate_shipping(), 2.5);
        assert_eq!(standard_package(0.8).calculate_shipping(), 2.0);
    }

    #[test]
    fn expedited_adds_surcharge() {
        assert_eq!(expedited_package(1.0).calculate_shipping(), 17.5);
        assert_eq!(expedited_package(1.2).calculate_shipping(), 18.0);
    }

    #[test]
    fn demo_packages_match_printed_costs() {
        // Values printed by `main`: $18.00 expedited, $2.00 standard.
        let keyboard = Package {
            name: String::from("Mechanical Keyboard"),
            weight: 1.2,
            expedited: true,
            tracking_number: 1,
        };
        let book = Package {
            name: String::from("Rust Programming Textbook"),
            weight: 0.8,
            expedited: false,
            tracking_number: 2,
        };
        assert_eq!(keyboard.calculate_shipping(), 18.0);
        assert_eq!(book.calculate_shipping(), 2.0);
    }

    #[test]
    fn zero_weight_costs() {
        assert_eq!(standard_package(0.0).calculate_shipping(), 0.0);
        assert_eq!(expedited_package(0.0).calculate_shipping(), 15.0);
    }

    #[test]
    fn expedited_always_costs_more_than_standard() {
        for weight in [0.5, 1.0, 2.5, 10.0] {
            assert!(
                expedited_package(weight).calculate_shipping()
                    > standard_package(weight).calculate_shipping()
            );
        }
    }

    #[test]
    fn print_manifest_does_not_panic() {
        standard_package(1.0).print_manifest();
        expedited_package(2.0).print_manifest();
    }
}
