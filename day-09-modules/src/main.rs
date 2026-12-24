// Day 09 — Managing Projects with Packages, Crates, and Modules
//
// Concepts covered (The Rust Book Ch. 7):
// - Package: a Cargo project (this directory) with a Cargo.toml. Contains one or more crates.
// - Crate: a compilation unit — binary crate (src/main.rs) or library crate (src/lib.rs).
//   This project is a binary crate; `crate::` refers to its root.
// - Module: `mod` controls organization + privacy. Use `pub` to expose items.
// - Paths: absolute (`crate::warehouse::...`) vs relative (`self::`, `super::`, sibling modules).
// - `use` brings paths into scope for ergonomics.

// Declare file-based modules. Each `mod foo;` loads src/foo.rs
mod front_of_house;
mod warehouse;

// Bring items into scope so we can use short names.
// Absolute path via `crate::`
use crate::warehouse::inventory::{Package, list_package};
// Relative style — works because `warehouse` is a sibling module at crate root
use front_of_house::hosting;
use warehouse::inventory as inv;

// Inline module — defined right here in main.rs. Shows nesting and `super::`.
mod garden {
    // Public struct with private field
    pub struct Vegetable {
        pub name: String,
        amount: u32,
    }

    impl Vegetable {
        pub fn new(name: &str, amount: u32) -> Self {
            Self {
                name: name.to_string(),
                amount,
            }
        }
        pub fn amount(&self) -> u32 {
            self.amount
        }
    }

    // Nested module inside `garden`
    pub mod tools {
        /// Demonstrates `super::super::` to climb back up, and `crate::` for absolute.
        pub fn report(veg: &super::Vegetable) {
            println!(
                " 🌱 Garden report: '{}' x{} (via garden::tools)",
                veg.name, veg.amount
            );
            // Call crate-visible function via absolute path
            crate::warehouse::audit();
        }
    }
}

fn main() {
    println!("=== Day 09: Packages, Crates, and Modules ===\n");

    // --- Packages vs Crates recap ---
    // Cargo.toml defines the *package*. `src/main.rs` is the *binary crate root*.
    // `crate::` always starts at that root. Try `cargo run --manifest-path day-09-modules/Cargo.toml`

    // --- Using file-based modules (`warehouse`) ---
    let pkg1 = Package::new("Mechanical Keyboard", 1.2, true);
    let pkg2 = inv::Package::new("Rust Textbook", 0.8, false); // alias via `use ... as inv`

    // Validate via public API that internally uses a private helper
    println!("pkg1 valid? {}", inv::is_valid(&pkg1));
    list_package(&pkg1);
    list_package(&pkg2);

    warehouse::deliver(&pkg1);
    // warehouse::sort_shelf(); // ❌ ERROR if uncommented: private function
    warehouse::audit(); // pub(crate) — visible within this crate

    println!();

    // --- Using `front_of_house` ---
    hosting::add_to_waitlist("Alice");
    // front_of_house::hosting::seat_at_table("Bob"); // ❌ private
    // front_of_house::serving::take_order();           // ❌ `serving` is private
    front_of_house::relay_order(); // public wrapper that calls private child

    println!();

    // --- Inline module `garden` and nested `tools` ---
    let carrot = garden::Vegetable::new("Carrot", 12);
    println!(" carrot amount via getter: {}", carrot.amount());
    garden::tools::report(&carrot);

    println!();

    // --- `use` ergonomics and re-exports ---
    // Without `use`, you'd write `crate::warehouse::inventory::Package::new(...)` every time.
    // `use` is scoped: it only affects the current module (here, crate root).
    demonstrate_use_idiom();

    println!("\n--- Module tree summary ---");
    println!("crate (day-09-modules binary)");
    println!(" ├── warehouse (file: src/warehouse.rs)");
    println!(" │    ├── inventory (pub mod)");
    println!(" │    │    ├── Package (pub struct, private weight_kg)");
    println!(" │    │    ├── list_package (pub fn)");
    println!(" │    │    └── validate_weight (private fn)");
    println!(" │    ├── deliver (pub fn)");
    println!(" │    └── audit (pub(crate) fn)");
    println!(" ├── front_of_house (file: src/front_of_house.rs)");
    println!(" │    ├── hosting (pub mod) → add_to_waitlist (pub)");
    println!(" │    └── serving (private mod) → take_order (pub but unreachable)");
    println!(" └── garden (inline mod in main.rs)");
    println!("      └── tools (nested) → report");
}

fn demonstrate_use_idiom() {
    // `use` can also be inside functions — scoped to that function.
    use crate::warehouse::inventory::Package as WPackage;

    let p = WPackage::new("Inline-Use Demo", 0.5, false);
    println!(
        " (inside function) created '{}' weight={}kg",
        p.name,
        p.weight()
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::warehouse::inventory::{Package, is_valid};

    #[test]
    fn package_new_stores_fields() {
        let pkg = Package::new("Mechanical Keyboard", 1.2, true);
        assert_eq!(pkg.name, "Mechanical Keyboard");
        assert_eq!(pkg.weight(), 1.2);
        assert!(pkg.expedited);
    }

    #[test]
    fn shipping_cost_matches_rate() {
        let standard = Package::new("Book", 0.8, false);
        assert_eq!(standard.shipping_cost(), 2.0);
        let expedited = Package::new("Keyboard", 1.2, true);
        assert_eq!(expedited.shipping_cost(), 18.0);
    }

    #[test]
    fn is_valid_accepts_normal_weight() {
        let pkg = Package::new("Keyboard", 1.2, true);
        assert!(is_valid(&pkg));
    }

    #[test]
    fn is_valid_rejects_bad_weights() {
        assert!(!is_valid(&Package::new("Zero", 0.0, false)));
        assert!(!is_valid(&Package::new("Negative", -1.0, false)));
        assert!(!is_valid(&Package::new("Too heavy", 1000.0, false)));
    }

    #[test]
    fn vegetable_stores_name_and_amount() {
        let veg = garden::Vegetable::new("Carrot", 12);
        assert_eq!(veg.name, "Carrot");
        assert_eq!(veg.amount(), 12);
    }

    #[test]
    fn public_module_functions_do_not_panic() {
        let pkg = Package::new("Keyboard", 1.2, true);
        list_package(&pkg);
        inv::list_package(&pkg);
        warehouse::deliver(&pkg);
        warehouse::audit();
    }

    #[test]
    fn front_and_garden_reports_do_not_panic() {
        hosting::add_to_waitlist("Test Guest");
        front_of_house::relay_order();
        let veg = garden::Vegetable::new("Carrot", 12);
        garden::tools::report(&veg);
        demonstrate_use_idiom();
    }
}
