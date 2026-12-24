// warehouse.rs — demonstrates a file-based module.
// In Rust: `mod warehouse;` in main.rs loads this file as `crate::warehouse`.

/// The `inventory` submodule is nested inside `warehouse`.
/// This shows how you can group related functionality: `crate::warehouse::inventory`.
pub mod inventory {
    /// A public struct with public and private fields.
    /// Fields must be marked `pub` individually to be accessible outside the module.
    pub struct Package {
        pub name: String,
        weight_kg: f64, // private — callers must go through methods
        pub expedited: bool,
    }

    impl Package {
        /// Associated function (constructor idiom) — `Package::new()`
        pub fn new(name: &str, weight_kg: f64, expedited: bool) -> Self {
            Self {
                name: name.to_string(),
                weight_kg,
                expedited,
            }
        }

        /// Public method using a private field.
        pub fn shipping_cost(&self) -> f64 {
            let base = self.weight_kg * 2.5;
            if self.expedited { base + 15.0 } else { base }
        }

        /// Getter for the private field — controlled access.
        pub fn weight(&self) -> f64 {
            self.weight_kg
        }
    }

    /// Public function inside a public module — reachable as
    /// `crate::warehouse::inventory::list_package`.
    pub fn list_package(pkg: &Package) {
        println!(
            " 📦 '{}' | {:.1}kg | expedited={} | cost=${:.2}",
            pkg.name,
            pkg.weight_kg,
            pkg.expedited,
            pkg.shipping_cost()
        );
    }

    // Private helper — not visible outside `inventory`
    fn validate_weight(w: f64) -> bool {
        w > 0.0 && w < 1000.0
    }

    /// Public API that internally calls a private helper.
    pub fn is_valid(pkg: &Package) -> bool {
        validate_weight(pkg.weight_kg)
    }
}

/// Public function directly under `warehouse` (sibling to `inventory`).
pub fn deliver(pkg: &inventory::Package) {
    println!(" 🚚 Delivering '{}' ...", pkg.name);
}

/// Private function — only callable inside `warehouse`.
fn sort_shelf() {
    println!("(sorting shelf — internal only)");
}

/// Demonstrates `pub(crate)` — visible anywhere inside this crate,
/// but not to external crates (if this were a library).
pub(crate) fn audit() {
    sort_shelf();
    println!(" 🔍 Warehouse audit complete (crate-visible).");
}
