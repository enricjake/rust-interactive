// front_of_house.rs — second file-based module.
// Shows module privacy: `pub mod hosting` is public, but items inside
// have their own visibility.

/// Public submodule — callers use `crate::front_of_house::hosting::add_to_waitlist`
pub mod hosting {
    /// Public function — anyone who can see `hosting` can call this.
    pub fn add_to_waitlist(name: &str) {
        println!(" 🪑 Added '{}' to the waitlist.", name);
        // Can call private sibling inside same module:
        seat_at_table(name);
    }

    // Private — only `hosting` can call it
    fn seat_at_table(name: &str) {
        println!("    → Seated '{}' at a table.", name);
    }
}

/// Private submodule — not accessible outside `front_of_house`
mod serving {
    pub fn take_order() {
        println!(" 📝 Taking order (internal serving logic).");
    }

    #[allow(dead_code)]
    fn serve_order() {
        println!(" 🍽️ Serving order.");
    }

    // Even though `take_order` is `pub`, the parent `serving` is private,
    // so external code cannot reach `crate::front_of_house::serving::take_order`.
}

/// Public function that exposes controlled access to private `serving`.
pub fn relay_order() {
    // Inside `front_of_house`, we CAN see private child `serving`
    serving::take_order();
}
