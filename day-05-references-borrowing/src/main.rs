fn main() {
    let s1 = String::from("hello");
    let len = calculate_length(&s1);
    println!("The length of '{}' is {}.", s1, len);

    // Array of 5 elements, all multiples of 5
    let numbers: [i32; 5] = [5, 10, 15, 20, 25];

    // We pass a reference to the array using '&' to borrow it
    divide_and_list(&numbers);

    // Because we only borrowed the array, it is still valid here!
    println!(
        "Original array first element is still readable: {}",
        numbers[0]
    );
}

// Prefer `&str` over `&String`: any `&String` coerces to `&str` at the call
// site, so `&str` accepts more inputs (String slices, literals) for free.
fn calculate_length(s: &str) -> usize {
    s.len()
}

// This function borrows the array. It does not own it.
fn divide_and_list(arr: &[i32; 5]) {
    println!("--- Dividing array elements by 5 ---");

    // Iterating over the elements of the borrowed array
    for element in arr {
        let result = element / 5;
        println!("Original: {} / 5 = {}", element, result);
    }
}

// Test helper: pure mirror of `divide_and_list`'s arithmetic.
// Returns each element divided by 5 so tests can assert without capturing stdout.
// Only called from `#[cfg(test)]` tests; `main` keeps using `divide_and_list`.
#[allow(dead_code)]
fn divide_all(arr: &[i32; 5]) -> [i32; 5] {
    std::array::from_fn(|i| arr[i] / 5)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn length_of_hello_is_five() {
        assert_eq!(calculate_length("hello"), 5);
    }

    #[test]
    fn length_of_empty_is_zero() {
        assert_eq!(calculate_length(""), 0);
    }

    #[test]
    fn length_counts_bytes_not_chars() {
        // "🦀" is 4 bytes in UTF-8; `str::len` returns bytes.
        assert_eq!(calculate_length("🦀"), 4);
        assert_eq!(calculate_length("hello"), "hello".chars().count());
    }

    #[test]
    fn borrow_keeps_owner_valid() {
        let s = String::from("hello");
        assert_eq!(calculate_length(&s), 5);
        // `s` still usable after the shared borrow.
        assert_eq!(s, "hello");
    }

    #[test]
    fn divide_all_computes_quotients() {
        let numbers: [i32; 5] = [5, 10, 15, 20, 25];
        assert_eq!(divide_all(&numbers), [1, 2, 3, 4, 5]);
    }

    #[test]
    fn borrow_leaves_array_readable() {
        let numbers: [i32; 5] = [5, 10, 15, 20, 25];
        let _ = divide_all(&numbers);
        // Array was only borrowed, so it is still fully readable here.
        assert_eq!(numbers[0], 5);
        assert_eq!(numbers.len(), 5);
    }

    #[test]
    fn divide_and_list_does_not_panic() {
        let numbers: [i32; 5] = [5, 10, 15, 20, 25];
        divide_and_list(&numbers);
        assert_eq!(numbers[0], 5);
    }
}
