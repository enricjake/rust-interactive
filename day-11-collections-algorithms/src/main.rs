// Day 11 — Collections & Slice Algorithms
//
// Day 10 covered the big three (`Vec`, `String`, `HashMap`). Real programs also
// need ordered maps, priority queues, ring buffers, set algebra, and the slice
// algorithms that replace hand-written loops:
//
//   VecDeque   -> FIFO / ring buffer
//   BinaryHeap -> priority queue (max-heap; `Reverse` for min-heap)
//   BTreeMap   -> ordered map, range queries, deterministic iteration
//   HashSet    -> membership, union / intersection / difference
//   Cow        -> borrow when possible, allocate only when needed
//   slices     -> chunks / windows / sort_by_key / binary_search_by_key

use std::borrow::Cow;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashSet, VecDeque};

// ---------------------------------------------------------------------------
// 1. VecDeque: O(1) push/pop at both ends
// ---------------------------------------------------------------------------

fn drain_front<T>(queue: &mut VecDeque<T>, count: usize) -> Vec<T> {
    let mut out = Vec::with_capacity(count.min(queue.len()));
    for _ in 0..count {
        match queue.pop_front() {
            Some(item) => out.push(item),
            None => break,
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 2. BinaryHeap: priority queue
// ---------------------------------------------------------------------------
// `BinaryHeap` is a max-heap. Wrap the item in `Reverse` to get a min-heap.

fn k_smallest(values: &[i32], k: usize) -> Vec<i32> {
    let mut heap: BinaryHeap<Reverse<i32>> = values.iter().copied().map(Reverse).collect();
    let mut out = Vec::with_capacity(k.min(values.len()));
    for _ in 0..k {
        match heap.pop() {
            Some(Reverse(value)) => out.push(value),
            None => break,
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 3. BTreeMap: ordered iteration and range queries
// ---------------------------------------------------------------------------

fn scores_in_range(scores: &BTreeMap<&str, u32>, low: &str, high: &str) -> Vec<(String, u32)> {
    scores
        .range(low..=high)
        .map(|(name, score)| ((*name).to_string(), *score))
        .collect()
}

// ---------------------------------------------------------------------------
// 4. HashSet: set algebra
// ---------------------------------------------------------------------------

fn common_tags(left: &HashSet<&str>, right: &HashSet<&str>) -> Vec<String> {
    let mut common: Vec<String> = left
        .intersection(right)
        .map(|tag| (*tag).to_string())
        .collect();
    common.sort_unstable();
    common
}

// ---------------------------------------------------------------------------
// 5. Cow: allocate only when the input actually changes
// ---------------------------------------------------------------------------

fn normalize(input: &str) -> Cow<'_, str> {
    let trimmed = input.trim();
    if trimmed.chars().any(char::is_uppercase) {
        Cow::Owned(trimmed.to_lowercase())
    } else {
        Cow::Borrowed(trimmed)
    }
}

// ---------------------------------------------------------------------------
// 6. Slice algorithms
// ---------------------------------------------------------------------------

fn moving_average(values: &[f64], window: usize) -> Vec<f64> {
    if window == 0 {
        return Vec::new();
    }
    values
        .windows(window)
        .map(|slice| slice.iter().sum::<f64>() / window as f64)
        .collect()
}

fn batch_lengths(items: &[u32], size: usize) -> Vec<usize> {
    items.chunks(size.max(1)).map(<[u32]>::len).collect()
}

fn find_by_id<'a>(items: &[(u32, &'a str)], id: u32) -> Option<&'a str> {
    items
        .binary_search_by_key(&id, |(key, _)| *key)
        .ok()
        .map(|index| items[index].1)
}

fn sorted_unique(values: &mut Vec<i32>) {
    values.sort_unstable();
    values.dedup();
}

fn main() {
    println!("--- VecDeque ---");
    let mut queue: VecDeque<&str> = VecDeque::new();
    queue.push_back("parse");
    queue.push_back("validate");
    queue.push_back("store");
    queue.push_front("read");
    println!("queue = {:?}", queue);
    println!("drained = {:?}", drain_front(&mut queue, 2));
    println!("remaining = {:?}", queue);
    queue.rotate_left(1);
    println!("after rotate = {:?}", queue);
    println!("contiguous = {:?}", queue.make_contiguous());

    println!("\n--- BinaryHeap ---");
    let values = [7, 2, 9, 4, 1, 8];
    println!("k_smallest(3) = {:?}", k_smallest(&values, 3));

    println!("\n--- BTreeMap ---");
    let mut scores: BTreeMap<&str, u32> = BTreeMap::new();
    scores.insert("ada", 92);
    scores.insert("bob", 78);
    scores.insert("cy", 85);
    scores.insert("dee", 99);
    println!("ordered = {:?}", scores.iter().collect::<Vec<_>>());
    println!("b..=d = {:?}", scores_in_range(&scores, "b", "d"));

    println!("\n--- HashSet ---");
    let left: HashSet<&str> = ["rust", "cli", "async"].into_iter().collect();
    let right: HashSet<&str> = ["async", "web", "rust"].into_iter().collect();
    println!("common = {:?}", common_tags(&left, &right));
    println!("union size = {}", left.union(&right).count());

    println!("\n--- Cow ---");
    for input in ["  HELLO  ", "  already-clean  "] {
        let normalized = normalize(input);
        let kind = match normalized {
            Cow::Borrowed(_) => "borrowed",
            Cow::Owned(_) => "owned",
        };
        println!("{input:?} -> {normalized:?} ({kind})");
    }

    println!("\n--- Slices ---");
    let prices = [10.0, 12.0, 14.0, 13.0, 15.0];
    println!("moving_average(3) = {:?}", moving_average(&prices, 3));
    println!(
        "batch_lengths(7, 3) = {:?}",
        batch_lengths(&[1, 2, 3, 4, 5, 6, 7], 3)
    );

    let mut users = vec![(3, "cy"), (1, "ada"), (2, "bob")];
    users.sort_by_key(|(id, _)| *id);
    println!("find id 2 = {:?}", find_by_id(&users, 2));
    println!("find id 9 = {:?}", find_by_id(&users, 9));

    let mut ids = vec![3, 1, 2, 3, 2, 1];
    sorted_unique(&mut ids);
    println!("sorted_unique = {ids:?}");

    let mut numbers = vec![1, 2, 3, 4, 5, 6];
    numbers.retain(|n| n % 2 == 0);
    println!("retain even = {numbers:?}");
    let tail: Vec<i32> = numbers.drain(1..).collect();
    println!("drained tail = {tail:?}, remaining = {numbers:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deque_drains_in_fifo_order() {
        let mut queue: VecDeque<i32> = (1..=5).collect();
        assert_eq!(drain_front(&mut queue, 2), vec![1, 2]);
        assert_eq!(queue.len(), 3);
        assert_eq!(queue.front(), Some(&3));
    }

    #[test]
    fn k_smallest_uses_a_min_heap() {
        assert_eq!(k_smallest(&[7, 2, 9, 4, 1, 8], 3), vec![1, 2, 4]);
        assert_eq!(k_smallest(&[5], 10), vec![5]);
        assert!(k_smallest(&[], 3).is_empty());
    }

    #[test]
    fn btree_map_range_is_inclusive_and_ordered() {
        let mut scores = BTreeMap::new();
        scores.insert("ada", 92);
        scores.insert("bob", 78);
        scores.insert("cy", 85);
        scores.insert("dee", 99);
        assert_eq!(
            scores_in_range(&scores, "b", "d"),
            vec![("bob".to_string(), 78), ("cy".to_string(), 85)]
        );
    }

    #[test]
    fn hashset_intersection_is_sorted() {
        let left: HashSet<&str> = ["rust", "cli", "async"].into_iter().collect();
        let right: HashSet<&str> = ["async", "web", "rust"].into_iter().collect();
        assert_eq!(
            common_tags(&left, &right),
            vec!["async".to_string(), "rust".to_string()]
        );
    }

    #[test]
    fn cow_borrows_when_no_change_is_needed() {
        assert!(matches!(normalize("  clean  "), Cow::Borrowed("clean")));
        assert!(matches!(normalize("  LOUD  "), Cow::Owned(_)));
    }

    #[test]
    fn moving_average_handles_short_input() {
        assert_eq!(moving_average(&[1.0, 3.0], 2), vec![2.0]);
        assert!(moving_average(&[1.0], 2).is_empty());
        assert!(moving_average(&[1.0], 0).is_empty());
    }

    #[test]
    fn chunks_cover_every_element() {
        assert_eq!(batch_lengths(&[1, 2, 3, 4, 5], 2), vec![2, 2, 1]);
        assert_eq!(batch_lengths(&[1, 2, 3], 0), vec![1, 1, 1]);
    }

    #[test]
    fn binary_search_finds_sorted_keys() {
        let users = [(1, "ada"), (2, "bob"), (3, "cy")];
        assert_eq!(find_by_id(&users, 2), Some("bob"));
        assert_eq!(find_by_id(&users, 9), None);
    }

    #[test]
    fn sort_dedup_and_retain() {
        let mut values = vec![3, 1, 2, 3, 2, 1];
        sorted_unique(&mut values);
        assert_eq!(values, vec![1, 2, 3]);

        let mut numbers = vec![1, 2, 3, 4, 5, 6];
        numbers.retain(|n| n % 2 == 0);
        assert_eq!(numbers, vec![2, 4, 6]);
    }
}
