
use super::*;
use crate::style::token::tokenize;

#[test]
fn a_bracket_ends_where_its_own_closes() {
    let at = |text: &str| ends(&tokenize(text));
    assert_eq!(at("a b"), Some(vec![0, 1, 2]));
    assert_eq!(at(""), Some(vec![]));
    // `f(`, `(`, `[`, `]`, `)`, `{`, `}`, `)`, then `g(`, `)`.
    assert_eq!(at("f(([]){})g()"), Some(vec![7, 4, 3, 3, 4, 6, 6, 7, 9, 9]));
    for wrong in ["(", ")", "(]", "[(])", "f(()", "())", "{)", "a)b("] {
        assert_eq!(at(wrong), None, "{wrong}");
    }
}

#[test]
fn a_long_value_is_checked_as_a_short_one_is() {
    for n in [1, 5, 6, 7, 8, 40] {
        // Six tokens each, past what's checked without allocating.
        let good = "calc(var(--a) + 1px)".repeat(n);
        assert_eq!(value(&tokenize(&good)), Some(true), "{n}");
        assert_eq!(value(&tokenize(&format!("{good})"))), None, "{n}");
        assert_eq!(value(&tokenize(&format!("{good}var(a)"))), None, "{n}");
        assert_eq!(value(&tokenize(&"min(1px)".repeat(n))), Some(false), "{n}");
    }
}
