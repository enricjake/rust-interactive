fn main() {
    let s1 = String::from("Rust");

    // s1 is moved to s2. s1 is no longer valid!
    let s2 = s1;

    println!("s2 says: {}", s2);

    // TRY UNCOMMENTING THE LINE BELOW:
    // println!("s1 says: {}", s1);
}

// Test helpers: small pure functions proving the move model without
// changing `main`'s demo output. Only called from `#[cfg(test)]` tests.
#[allow(dead_code)]
fn take_ownership(s: String) -> (String, usize) {
    let len = s.len();
    (s, len)
}

// Borrowing helper: takes a shared reference so the caller keeps ownership.
#[allow(dead_code)]
fn borrowed_length(s: &str) -> usize {
    s.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn move_returns_same_content() {
        let (s, _) = take_ownership(String::from("Rust"));
        assert_eq!(s, "Rust");
    }

    #[test]
    fn move_returns_correct_byte_length() {
        let (_, len) = take_ownership(String::from("Rust"));
        assert_eq!(len, 4);
    }

    #[test]
    fn move_of_empty_string_gives_zero_len() {
        let (s, len) = take_ownership(String::new());
        assert_eq!(s, "");
        assert_eq!(len, 0);
    }

    #[test]
    fn move_of_longer_string() {
        let (s, len) = take_ownership(String::from("ownership"));
        assert_eq!(len, 9);
        assert_eq!(s.len(), len);
    }

    #[test]
    fn borrow_does_not_consume_owner() {
        let s = String::from("Rust");
        assert_eq!(borrowed_length(&s), 4);
        // `s` is still valid after the borrow — borrowing is not moving.
        assert_eq!(s, "Rust");
    }

    #[test]
    fn clone_is_independent_of_original() {
        let s1 = String::from("Rust");
        let s2 = s1.clone();
        assert_eq!(s1, s2);
        assert_eq!(borrowed_length(&s1), borrowed_length(&s2));
    }
}
