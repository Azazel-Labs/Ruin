
use super::{INLINE, Repr, SmallString};
use std::fmt::Write;

#[test]
fn holds_short_strings_in_place_and_longer_ones_in_a_string() {
    let mut s = SmallString::from("héllo");
    assert!(matches!(s.0, Repr::Inline { len: 6, .. }));
    assert_eq!(s, "héllo");
    s.push(' ');
    s.push_str("wörld");
    assert_eq!(&*s, "héllo wörld");
    assert!(matches!(s.0, Repr::Inline { .. }));
    // Past the room in place, it moves to a String with everything so far.
    s.push_str(" and then some");
    assert!(matches!(s.0, Repr::Heap(_)));
    assert_eq!(&*s, "héllo wörld and then some");
    // Set short again, it keeps the String's memory.
    s.set("ok");
    assert!(matches!(&s.0, Repr::Heap(h) if h.capacity() > INLINE));
    assert_eq!(s, SmallString::from("ok"));
    assert_eq!(s.clone().into_string(), "ok");

    let exact = "x".repeat(INLINE);
    let e = SmallString::from(exact.as_str());
    assert!(matches!(e.0, Repr::Inline { .. }));
    assert_eq!(e.into_string(), exact);

    let mut w = SmallString::default();
    write!(w, "{} items", 12).unwrap();
    assert_eq!(w.to_string(), "12 items");
    assert_eq!(format!("{w:?}"), "\"12 items\"");
    assert!(SmallString::new().is_empty());
}

#[test]
fn bytes_length_hash_and_copies_agree_with_the_str() {
    use std::hash::{BuildHasher, RandomState};
    let state = RandomState::new();
    for text in ["", "12.50", "héllo wörld", "a label longer than fits in place"] {
        let s = SmallString::from(text);
        assert_eq!(s.as_bytes(), text.as_bytes());
        assert_eq!(s.len(), text.len());
        assert_eq!(s.is_empty(), text.is_empty());
        assert_eq!(state.hash_one(&s), state.hash_one(text));
        assert!(s == *text && s == text);
        for start in ["", "ab", "x".repeat(INLINE).as_str()] {
            let mut joined = SmallString::from(start);
            joined.push_small(&s);
            assert_eq!(&*joined, format!("{start}{text}"));
        }
    }
}
