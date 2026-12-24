// Day 10 — Common Collections: Vectors, Strings, and Hash Maps
//
// The Book Ch. 8. Unlike arrays/tuples, collections live on the heap,
// can grow/shrink, and own their data. All three are in `std::collections`.

use std::collections::HashMap;

fn main() {
    println!("=== Day 10: Common Collections ===\n");

    demo_vectors();
    demo_strings();
    demo_hashmaps();
    demo_combined();
}

// ---------------------------------------------------------------------------
// Vectors — `Vec<T>`: growable, single-type, heap-allocated list.
// ---------------------------------------------------------------------------
fn demo_vectors() {
    println!("--- Vectors (Vec<T>) ---");

    // Create empty, then push (type inferred as Vec<i32>)
    let mut nums: Vec<i32> = Vec::new();
    nums.push(5);
    nums.push(10);
    nums.push(15);
    println!(" after push: {:?}", nums);

    // Macro for initialization — like array literal but produces a Vec
    let mut shipments = vec!["keyboard", "mouse", "monitor"];
    println!(" shipments vec: {:?}", shipments);

    // Access by index (panics if out-of-bounds) vs `.get()` (returns Option)
    let third = &shipments[2]; // &str
    println!(" third via index: {third}");
    println!(" get(10) is {:?}", shipments.get(10)); // None, no panic

    // Safe mutation
    shipments.push("desk");
    println!(" after push desk: {:?}", shipments);

    // Iteration — immutable borrow
    print!(" iterating immutably: ");
    for item in &shipments {
        print!("[{item}] ");
    }
    println!();

    // Iteration — mutable borrow to modify in place
    for item in &mut nums {
        *item *= 2; // deref to mutate the borrowed i32
    }
    println!(" nums doubled: {:?}", nums);

    // Vectors own their data; `pop` returns Option<T>
    if let Some(last) = shipments.pop() {
        println!(" popped: {last}, remaining: {:?}", shipments);
    }

    // Enum trick — store different types in one Vec via enum
    #[derive(Debug)]
    #[allow(dead_code)]
    enum InventoryItem {
        Count(i32),
        Label(String),
        Flag(bool),
    }
    let mixed: Vec<InventoryItem> = vec![
        InventoryItem::Count(42),
        InventoryItem::Label("fragile".to_string()),
        InventoryItem::Flag(true),
    ];
    println!(" mixed-type via enum: {:?}", mixed);
    println!();
}

// ---------------------------------------------------------------------------
// Strings — `String` (owned, growable, UTF-8) vs `&str` (borrowed slice)
// ---------------------------------------------------------------------------
fn demo_strings() {
    println!("--- Strings (String vs &str) ---");

    // `String` is a `Vec<u8>` wrapper guaranteed to be valid UTF-8
    let mut s = String::new();
    s.push_str("Hello");
    s.push(' '); // push single char
    s.push_str("Rust 🦀");
    println!(
        " built string: \"{s}\" (len bytes={}, len chars={})",
        s.len(),
        s.chars().count()
    );

    // `+` moves the left String, borrows the right &str. `format!` borrows both.
    let s1 = String::from("Hello, ");
    let s2 = String::from("world!");
    let s3 = s1 + &s2; // s1 moved, cannot use after
    // println!("{s1}"); // ❌ would not compile — s1 moved
    println!(" s1 + &s2 = \"{s3}\"");

    let a = String::from("tic");
    let b = String::from("tac");
    let c = String::from("toe");
    let formatted = format!("{a}-{b}-{c}"); // borrows all, no moves
    println!(" format! → \"{formatted}\" (a still valid: \"{a}\")");

    // Slicing — must land on char boundaries (Rust strings are UTF-8, not ASCII)
    let hello = String::from("hello");
    let slice = &hello[0..2]; // byte indices, safe because ASCII is 1 byte/char
    println!(" slice &hello[0..2] = \"{slice}\"");

    let emojis = String::from("🦀 Rust");
    // &emojis[0..1] // ❌ panic: byte index 1 is inside the 4-byte crab character
    println!(" iterating chars of \"{emojis}\":");
    for ch in emojis.chars() {
        print!("  '{ch}' ({} bytes) ", ch.len_utf8());
    }
    println!();
    println!(
        " iterating bytes of \"{emojis}\": {:?}",
        emojis.bytes().collect::<Vec<u8>>()
    );
    println!();
}

// ---------------------------------------------------------------------------
// Hash Maps — `HashMap<K, V>`: key-value store, hashed keys, O(1) lookup
// ---------------------------------------------------------------------------
fn demo_hashmaps() {
    println!("--- Hash Maps (HashMap<K,V>) ---");

    // Create and insert — like Vec::new but for maps
    let mut stock: HashMap<String, u32> = HashMap::new();
    stock.insert("keyboard".to_string(), 12);
    stock.insert("mouse".to_string(), 30);
    stock.insert("monitor".to_string(), 7);
    println!(" initial stock: {:?}", stock);

    // Insert returns Option<V> — Some(old) if key existed
    let old = stock.insert("mouse".to_string(), 25);
    println!(
        " re-insert mouse 25, old was {:?}, now {:?}",
        old,
        stock.get("mouse")
    );

    // Entry API — insert only if absent, or update in place
    stock.entry("keyboard".to_string()).or_insert(0); // already exists, no change
    stock.entry("desk".to_string()).or_insert(4); // new key
    println!(" after entry or_insert: {:?}", stock);

    // Count pattern — mutate value via entry
    let mut word_count: HashMap<String, u32> = HashMap::new();
    let text = "hello world hello rust world hello";
    for word in text.split_whitespace() {
        let count = word_count.entry(word.to_string()).or_insert(0);
        *count += 1; // count is &mut u32
    }
    println!(" word frequencies for \"{text}\": {:?}", word_count);

    // Access: `get` returns Option<&V>, indexing panics if missing
    println!(" stock[\"monitor\"] via get: {:?}", stock.get("monitor"));
    println!(" stock.get(\"chair\"): {:?}", stock.get("chair")); // None

    // Iteration over (&K, &V)
    println!(" iterating entries:");
    for (item, qty) in &stock {
        println!("  {item}: {qty}");
    }

    // Ownership note: String keys are moved into the map
    let key = String::from("cable");
    stock.insert(key, 100);
    // println!("{key}"); // ❌ key moved into map, no longer valid
    println!(
        " after inserting \"cable\", map has {} entries",
        stock.len()
    );
    println!();
}

// ---------------------------------------------------------------------------
// Combined exercise — warehouse restock report using all three collections
// ---------------------------------------------------------------------------
fn demo_combined() {
    println!("--- Combined: Warehouse Report ---");

    // Vec of shipments (each is a String description)
    let mut log: Vec<String> = Vec::new();

    // HashMap tracks current stock by item name
    let mut stock: HashMap<String, u32> = HashMap::new();
    stock.insert("widget".to_string(), 10);
    stock.insert("gadget".to_string(), 5);

    // Simulate restocks as (item, qty) pairs in a Vec
    let restocks = vec![("widget", 4), ("gadget", 10), ("doohickey", 7)];

    for (item, qty) in restocks {
        let entry = stock.entry(item.to_string()).or_insert(0);
        *entry += qty;
        log.push(format!("Restocked {item} +{qty} → total {}", entry));
    }

    // Build a summary String via `join` on Vec<String>
    let report = log.join("\n  ");
    println!(" Restock log:\n  {report}");
    println!(" Final stock: {:?}", stock);

    // Demonstrate Vec<String> → sorting
    let mut items: Vec<String> = stock.keys().cloned().collect();
    items.sort();
    println!(" Sorted item names: {:?}", items);
}

// Test helpers: small pure mirrors of the collection patterns used in the demos.
// Only called from `#[cfg(test)]` tests; demos keep their original print-heavy code.
#[allow(dead_code)]
fn doubled(nums: &[i32]) -> Vec<i32> {
    nums.iter().map(|n| n * 2).collect()
}

#[allow(dead_code)]
fn count_words(text: &str) -> HashMap<String, u32> {
    let mut counts: HashMap<String, u32> = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word.to_string()).or_insert(0) += 1;
    }
    counts
}

#[allow(dead_code)]
fn apply_restock(stock: &mut HashMap<String, u32>, item: &str, qty: u32) {
    *stock.entry(item.to_string()).or_insert(0) += qty;
}

#[allow(dead_code)]
fn sorted_keys(map: &HashMap<String, u32>) -> Vec<String> {
    let mut keys: Vec<String> = map.keys().cloned().collect();
    keys.sort();
    keys
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doubled_doubles_each_element() {
        assert_eq!(doubled(&[5, 10, 15]), vec![10, 20, 30]);
    }

    #[test]
    fn doubled_empty_is_empty() {
        assert_eq!(doubled(&[]), Vec::<i32>::new());
    }

    #[test]
    fn count_words_tallies_frequencies() {
        let counts = count_words("hello world hello rust world hello");
        assert_eq!(counts.get("hello"), Some(&3));
        assert_eq!(counts.get("world"), Some(&2));
        assert_eq!(counts.get("rust"), Some(&1));
        assert_eq!(counts.get("missing"), None);
    }

    #[test]
    fn count_words_empty_is_empty() {
        assert!(count_words("").is_empty());
    }

    #[test]
    fn restock_updates_existing_and_inserts_new() {
        let mut stock: HashMap<String, u32> = HashMap::new();
        stock.insert("widget".to_string(), 10);
        stock.insert("gadget".to_string(), 5);
        apply_restock(&mut stock, "widget", 4);
        apply_restock(&mut stock, "doohickey", 7);
        assert_eq!(stock.get("widget"), Some(&14));
        assert_eq!(stock.get("gadget"), Some(&5));
        assert_eq!(stock.get("doohickey"), Some(&7));
    }

    #[test]
    fn sorted_keys_returns_sorted_names() {
        let mut stock: HashMap<String, u32> = HashMap::new();
        stock.insert("widget".to_string(), 14);
        stock.insert("gadget".to_string(), 15);
        stock.insert("doohickey".to_string(), 7);
        assert_eq!(sorted_keys(&stock), vec!["doohickey", "gadget", "widget"]);
    }

    #[test]
    fn strings_push_chars_and_slicing() {
        let mut s = String::new();
        s.push_str("Hello");
        s.push(' ');
        s.push_str("Rust 🦀");
        assert_eq!(s, "Hello Rust 🦀");
        // Byte length differs from char count because 🦀 is 4 bytes.
        assert!(s.len() > s.chars().count());
        assert_eq!(&String::from("hello")[0..2], "he");
        assert_eq!("tic-tac-toe".to_string(), "tic-tac-toe");
    }
}
