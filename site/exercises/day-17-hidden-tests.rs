#[cfg(test)]
mod rust47_tests {
    use super::*;

    #[test]
    fn shipping_cost_scales_with_weight() {
        assert_eq!(shipping_cost(2.0, false), 5.0);
        assert_eq!(shipping_cost(2.0, true), 20.0);
    }

    #[test]
    fn stock_lookup_known_and_unknown() {
        assert_eq!(stock_lookup("widget"), Some(10));
        assert_eq!(stock_lookup("gadget"), Some(5));
        assert_eq!(stock_lookup("nope"), None);
    }

    #[test]
    fn search_finds_matching_lines() {
        let contents = "rust is great\nbees are not";
        assert_eq!(search("rust", contents), vec!["rust is great"]);
    }
}
