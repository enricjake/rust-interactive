// Day 22 — Patterns & Matching Deep Dive
//
// The Book Ch. 18. Every pattern form: literals, ranges, destructuring
// (structs/tuples), enum variants, guards, `@` bindings, `_` / `..` rest,
// `if let`, `while let`, `let-else`, and the `matches!` macro.
//
// Run: `cargo run --manifest-path day-22-patterns-matching/Cargo.toml`
//
// TASKS:
// 1. Classify numbers with `match` guards, literals, and ranges.
// 2. Parse `Key: Value` headers with `let-else` for early return.
// 3. Destructure structs, tuples, and enums.
// 4. Bind with `@` and ignore with `_` / `..`.
// 5. Simplify with `if let`, `while let`, and `matches!`.

use std::fmt::Display;

// ---------------------------------------------------------------------------
// Shared types for destructure demos.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug, PartialEq)]
pub enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(u8, u8, u8),
}

#[derive(Debug, PartialEq)]
pub enum Ticket {
    Backstage(String, u32),
    Standard(u32),
    Free,
}

// ---------------------------------------------------------------------------
// TASK 1: match with literals, ranges, and guards.
// ---------------------------------------------------------------------------

/// Classify an integer using literal, range, and guard arms.
/// Arm order matters: literals first, then ranges, then guarded arms.
#[must_use]
pub fn classify_number(n: i32) -> &'static str {
    match n {
        0 => "zero",
        1 | 2 => "one-or-two",
        3..=9 => "small (3-9)",
        n if n < 0 && n % 2 == 0 => "negative even",
        n if n < 0 => "negative odd",
        n if n % 2 == 0 => "positive even",
        _ => "positive odd",
    }
}

// ---------------------------------------------------------------------------
// TASK 2: let-else parsing. `let-else` diverges on failure, so the happy
// path stays unindented and the compiler knows the bindings are set.
// ---------------------------------------------------------------------------

/// Parse a `Key: Value` header. Returns `None` on malformed input.
// Deliberate `let-else` instead of `?`: this function teaches `let-else`
// (Book Ch. 18), so the explicit rejection path is the point of the demo.
#[allow(clippy::question_mark)]
#[must_use]
pub fn parse_header(header: &str) -> Option<(String, String)> {
    // `let-else`: destructure-or-return without nested `match` pyramids
    // (and without `?`, so the rejection path stays explicit).
    let Some((raw_key, raw_value)) = header.split_once(':') else {
        return None;
    };
    let trimmed = raw_key.trim();
    let key = if trimmed.is_empty() {
        return None;
    } else {
        trimmed.to_string()
    };
    let value = raw_value.trim().to_string();
    if value.is_empty() {
        None
    } else {
        Some((key, value))
    }
}

/// Same idea with `let-else` syntax directly on an `Option`.
#[must_use]
pub fn header_value_len(header: &str) -> usize {
    let Some((_, value)) = parse_header(header) else {
        return 0;
    };
    value.len()
}

// ---------------------------------------------------------------------------
// TASK 3: destructuring structs, tuples, enums.
// ---------------------------------------------------------------------------

/// Destructure a `Point` struct by value.
#[must_use]
pub fn quadrant(p: Point) -> &'static str {
    match p {
        Point { x: 0, y: 0 } => "origin",
        Point { x: 0, .. } => "y-axis",
        Point { y: 0, .. } => "x-axis",
        Point { x, y } if x > 0 && y > 0 => "quadrant I",
        Point { x, y } if x < 0 && y > 0 => "quadrant II",
        Point { x, y } if x < 0 && y < 0 => "quadrant III",
        _ => "quadrant IV",
    }
}

/// Destructure a tuple with rest patterns.
#[must_use]
pub fn first_and_last(pair: (i32, i32, i32)) -> (i32, i32) {
    let (first, .., last) = pair;
    (first, last)
}

/// Destructure every `Message` variant.
#[must_use]
pub fn describe_message(msg: &Message) -> String {
    match msg {
        Message::Quit => "quit".to_string(),
        Message::Move { x, y } => format!("move to ({x}, {y})"),
        Message::Write(text) => format!("write: {text}"),
        Message::ChangeColor(r, g, b) => format!("color #{r:02X}{g:02X}{b:02X}"),
    }
}

// ---------------------------------------------------------------------------
// TASK 4: `@` bindings (bind + test) and `_` / `..` ignoring.
// ---------------------------------------------------------------------------

/// `@` binds the matched value while also testing it against a sub-pattern.
#[must_use]
pub fn ticket_price(ticket: &Ticket) -> u32 {
    match ticket {
        Ticket::Backstage(holder, price @ 100..=500) => {
            let _ = holder;
            *price + 50 // VIP surcharge for in-range premium seats
        }
        Ticket::Backstage(_, price) => *price,
        Ticket::Standard(price @ 0..=20) => *price, // cheap seats as-is
        Ticket::Standard(price) => price.saturating_add(5), // booking fee
        Ticket::Free => 0,
    }
}

/// Ignore parts of a struct with `..` and unused tuple slots with `_`.
#[must_use]
pub fn y_only(p: &Point) -> i32 {
    let Point { y, .. } = p;
    *y
}

// ---------------------------------------------------------------------------
// TASK 5: `if let`, `while let`, `matches!`.
// ---------------------------------------------------------------------------

/// `if let` for the single interesting case; behaves like `Option::map`.
#[must_use]
pub fn shout_if_write(msg: &Message) -> Option<String> {
    if let Message::Write(text) = msg {
        Some(text.to_uppercase())
    } else {
        None
    }
}

/// `while let` pops a stack until empty — the loop ends when pattern fails.
#[must_use]
pub fn drain_stack(mut stack: Vec<i32>) -> Vec<i32> {
    let mut out = Vec::with_capacity(stack.len());
    while let Some(top) = stack.pop() {
        out.push(top);
    }
    out
}

/// `matches!` replaces a match-that-returns-bool (clippy enforces this).
#[must_use]
pub fn is_vip(ticket: &Ticket) -> bool {
    matches!(ticket, Ticket::Backstage(_, 100..=500))
}

/// `matches!` with a guard for ad-hoc checks.
#[must_use]
pub fn is_free_or_quit_msg(msg: &Message) -> bool {
    matches!(msg, Message::Quit)
}

impl Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

fn main() {
    println!("=== Day 22: Patterns & Matching ===\n");

    // TASK 1.
    println!("--- Task 1: classify_number (literals, ranges, guards) ---");
    for n in [-4, -3, 0, 1, 5, 12, 13] {
        println!(" {n:>3} -> {}", classify_number(n));
    }
    println!();

    // TASK 2.
    println!("--- Task 2: parse_header (let-else) ---");
    for raw in ["Content-Type: text/html", "no-colon-here", "Empty:   "] {
        match parse_header(raw) {
            Some((k, v)) => println!(
                " '{raw}' -> key='{k}' value='{v}' (len {})",
                header_value_len(raw)
            ),
            None => println!(" '{raw}' -> <malformed>"),
        }
    }
    println!();

    // TASK 3.
    println!("--- Task 3: destructuring ---");
    for p in [
        Point { x: 0, y: 0 },
        Point { x: 3, y: 4 },
        Point { x: -2, y: -5 },
    ] {
        println!(" {p} -> {}", quadrant(p));
    }
    println!(
        " first_and_last((1, 2, 3)) = {:?}",
        first_and_last((1, 2, 3))
    );
    for msg in [
        Message::Quit,
        Message::Move { x: 5, y: 6 },
        Message::Write("hello".to_string()),
        Message::ChangeColor(255, 0, 128),
    ] {
        println!(" {:?} -> {}", msg, describe_message(&msg));
    }
    println!();

    // TASK 4.
    println!("--- Task 4: @ bindings and _ / .. ---");
    let tickets = [
        Ticket::Backstage("Ada".to_string(), 200),
        Ticket::Backstage("Bob".to_string(), 5),
        Ticket::Standard(10),
        Ticket::Standard(99),
        Ticket::Free,
    ];
    for t in &tickets {
        println!(" {t:?} -> price {} (vip: {})", ticket_price(t), is_vip(t));
    }
    println!(" y_only of (7, 9) = {}", y_only(&Point { x: 7, y: 9 }));
    println!();

    // TASK 5.
    println!("--- Task 5: if let / while let / matches! ---");
    let msg = Message::Write("hey".to_string());
    match shout_if_write(&msg) {
        Some(s) => println!(" shout: {s}"),
        None => println!(" not a Write message"),
    }
    println!(" drain_stack([1,2,3]) = {:?}", drain_stack(vec![1, 2, 3]));
    println!(
        " is_free_or_quit_msg(Quit) = {}",
        is_free_or_quit_msg(&Message::Quit)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_covers_arms() {
        assert_eq!(classify_number(0), "zero");
        assert_eq!(classify_number(1), "one-or-two");
        assert_eq!(classify_number(2), "one-or-two");
        assert_eq!(classify_number(5), "small (3-9)");
        assert_eq!(classify_number(-4), "negative even");
        assert_eq!(classify_number(-3), "negative odd");
        assert_eq!(classify_number(12), "positive even");
        assert_eq!(classify_number(13), "positive odd");
    }

    #[test]
    fn parse_header_ok_and_malformed() {
        assert_eq!(
            parse_header("Content-Type: text/html"),
            Some(("Content-Type".to_string(), "text/html".to_string()))
        );
        assert_eq!(parse_header("no-colon"), None);
        assert_eq!(parse_header("Empty:   "), None);
        assert_eq!(parse_header(": novalue"), None);
    }

    #[test]
    fn header_value_len_uses_let_else() {
        assert_eq!(header_value_len("A: 1234"), 4);
        assert_eq!(header_value_len("broken"), 0);
    }

    #[test]
    fn quadrant_and_tuple_destructure() {
        assert_eq!(quadrant(Point { x: 0, y: 0 }), "origin");
        assert_eq!(quadrant(Point { x: 0, y: 5 }), "y-axis");
        assert_eq!(quadrant(Point { x: 5, y: 0 }), "x-axis");
        assert_eq!(quadrant(Point { x: 1, y: 1 }), "quadrant I");
        assert_eq!(quadrant(Point { x: -1, y: 1 }), "quadrant II");
        assert_eq!(quadrant(Point { x: -1, y: -1 }), "quadrant III");
        assert_eq!(quadrant(Point { x: 1, y: -1 }), "quadrant IV");
        assert_eq!(first_and_last((1, 2, 3)), (1, 3));
    }

    #[test]
    fn describe_message_variants() {
        assert_eq!(describe_message(&Message::Quit), "quit");
        assert_eq!(
            describe_message(&Message::Move { x: 1, y: 2 }),
            "move to (1, 2)"
        );
        assert_eq!(
            describe_message(&Message::Write("hi".to_string())),
            "write: hi"
        );
        assert_eq!(
            describe_message(&Message::ChangeColor(255, 0, 0)),
            "color #FF0000"
        );
    }

    #[test]
    fn ticket_price_and_vip() {
        assert_eq!(ticket_price(&Ticket::Free), 0);
        assert_eq!(
            ticket_price(&Ticket::Backstage("Ada".to_string(), 200)),
            250
        );
        assert_eq!(ticket_price(&Ticket::Standard(10)), 10);
        assert_eq!(ticket_price(&Ticket::Standard(99)), 104);
        assert!(is_vip(&Ticket::Backstage("Ada".to_string(), 200)));
        assert!(!is_vip(&Ticket::Standard(200)));
    }

    #[test]
    fn if_while_matches_helpers() {
        assert_eq!(
            shout_if_write(&Message::Write("hey".to_string())),
            Some("HEY".to_string())
        );
        assert_eq!(shout_if_write(&Message::Quit), None);
        assert_eq!(drain_stack(vec![1, 2, 3]), vec![3, 2, 1]);
        assert!(drain_stack(vec![]).is_empty());
        assert!(is_free_or_quit_msg(&Message::Quit));
        assert!(!is_free_or_quit_msg(&Message::Write("x".to_string())));
        assert_eq!(y_only(&Point { x: 7, y: 9 }), 9);
    }
}
