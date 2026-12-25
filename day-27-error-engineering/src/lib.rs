// Day 27 — Error Engineering with `thiserror` & `anyhow`
//
// Day 11 hand-rolled an error enum. That works for one type; it does not scale.
// The ecosystem convention is:
//
//   * libraries* return a typed error enum, usually via `thiserror`
//   * binaries / app boundaries use `anyhow` for context and reporting
//
// `thiserror` generates `Display` and `Error` impls (including `source()`).
// `anyhow` erases the concrete error type but keeps the chain and adds context.

use std::collections::HashMap;
use std::path::Path;

use thiserror::Error;

// ---------------------------------------------------------------------------
// 1. A typed library error
// ---------------------------------------------------------------------------
// Each variant answers three questions:
//   - what happened?      -> `#[error("...")]`
//   - what is the cause?  -> `#[source]` / `#[from]`
//   - what can the caller do? -> the variant itself (match on it)

#[derive(Debug, Error)]
pub enum InventoryError {
    #[error("item `{0}` not found")]
    NotFound(String),

    #[error("invalid quantity `{input}`")]
    InvalidQuantity {
        input: String,
        #[source]
        source: std::num::ParseIntError,
    },

    #[error("insufficient stock for `{item}`: need {needed}, have {available}")]
    InsufficientStock {
        item: String,
        needed: u32,
        available: u32,
    },

    #[error("malformed line: `{0}`")]
    MalformedLine(String),

    #[error("warehouse is closed")]
    Closed,

    // `#[from]` generates `impl From<std::io::Error>` and marks the field as
    // the source, so `?` works and `source()` returns the io::Error.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, InventoryError>;

// ---------------------------------------------------------------------------
// 2. Fallible parsing
// ---------------------------------------------------------------------------

pub fn parse_quantity(input: &str) -> Result<u32> {
    input
        .trim()
        .parse::<u32>()
        .map_err(|source| InventoryError::InvalidQuantity {
            input: input.to_string(),
            source,
        })
}

// ---------------------------------------------------------------------------
// 3. A small domain type that uses the error
// ---------------------------------------------------------------------------

#[derive(Debug, Default)]
pub struct Inventory {
    stock: HashMap<String, u32>,
    open: bool,
}

impl Inventory {
    pub fn open() -> Self {
        Self {
            stock: HashMap::new(),
            open: true,
        }
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    pub fn restock(&mut self, item: &str, quantity: u32) -> Result<()> {
        if !self.open {
            return Err(InventoryError::Closed);
        }
        *self.stock.entry(item.to_string()).or_insert(0) += quantity;
        Ok(())
    }

    /// Ships `quantity` and returns what remains.
    pub fn ship(&mut self, item: &str, quantity: u32) -> Result<u32> {
        if !self.open {
            return Err(InventoryError::Closed);
        }

        let available = *self
            .stock
            .get(item)
            .ok_or_else(|| InventoryError::NotFound(item.to_string()))?;

        if quantity > available {
            return Err(InventoryError::InsufficientStock {
                item: item.to_string(),
                needed: quantity,
                available,
            });
        }

        let remaining = available - quantity;
        self.stock.insert(item.to_string(), remaining);
        Ok(remaining)
    }

    pub fn total(&self) -> u32 {
        self.stock.values().sum()
    }
}

/// Loads `item=quantity` lines. Every failure is a typed `InventoryError`.
pub fn load_from(path: &Path) -> Result<Inventory> {
    let text = std::fs::read_to_string(path)?;
    let mut inventory = Inventory::open();

    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let (item, quantity) = line
            .split_once('=')
            .ok_or_else(|| InventoryError::MalformedLine(line.to_string()))?;
        inventory.restock(item.trim(), parse_quantity(quantity)?)?;
    }

    Ok(inventory)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_quantity_accepts_trimmed_numbers() {
        assert_eq!(parse_quantity(" 42 ").expect("valid quantity"), 42);
    }

    #[test]
    fn parse_quantity_exposes_the_parse_error() {
        let error = parse_quantity("many").expect_err("not a number");
        assert!(matches!(error, InventoryError::InvalidQuantity { .. }));
        assert!(std::error::Error::source(&error).is_some());
    }

    #[test]
    fn ship_decrements_stock() {
        let mut inventory = Inventory::open();
        inventory.restock("bolt", 10).expect("restock");
        assert_eq!(inventory.ship("bolt", 3).expect("ship succeeds"), 7);
        assert_eq!(inventory.total(), 7);
    }

    #[test]
    fn ship_reports_missing_item() {
        let mut inventory = Inventory::open();
        assert!(matches!(
            inventory.ship("nut", 1),
            Err(InventoryError::NotFound(item)) if item == "nut"
        ));
    }

    #[test]
    fn ship_reports_insufficient_stock() {
        let mut inventory = Inventory::open();
        inventory.restock("bolt", 2).expect("restock");
        assert!(matches!(
            inventory.ship("bolt", 5),
            Err(InventoryError::InsufficientStock {
                needed: 5,
                available: 2,
                ..
            })
        ));
    }

    #[test]
    fn closed_warehouse_rejects_operations() {
        let mut inventory = Inventory::open();
        inventory.close();
        assert!(matches!(
            inventory.restock("bolt", 1),
            Err(InventoryError::Closed)
        ));
    }

    #[test]
    fn load_from_reads_item_lines() {
        let dir = std::env::temp_dir().join(format!("day36-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("create dir");
        let path = dir.join("stock.txt");
        std::fs::write(&path, "bolt=10\nnut=4\n").expect("write file");

        let inventory = load_from(&path).expect("load");
        assert_eq!(inventory.total(), 14);

        std::fs::remove_dir_all(&dir).expect("cleanup");
    }

    #[test]
    fn load_from_converts_io_errors_with_from() {
        let missing = std::env::temp_dir().join("day36-does-not-exist.txt");
        let error = load_from(&missing).expect_err("missing file");
        assert!(matches!(error, InventoryError::Io(_)));
        assert!(std::error::Error::source(&error).is_some());
    }

    #[test]
    fn display_messages_are_specific() {
        assert_eq!(
            InventoryError::NotFound("bolt".into()).to_string(),
            "item `bolt` not found"
        );
        assert_eq!(
            InventoryError::InsufficientStock {
                item: "bolt".into(),
                needed: 5,
                available: 2,
            }
            .to_string(),
            "insufficient stock for `bolt`: need 5, have 2"
        );
    }
}
