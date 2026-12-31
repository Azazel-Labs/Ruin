
use super::*;

#[test]
fn a_value_says_which_attribute_told_it() {
    let told = mark("data-x", "1px");
    assert_eq!((by(&told), plain(&told), &*bare(&told)), (Some("data-x"), "1px", "1px"));
    assert_eq!(by("1px /* data-x */"), None);
    // Said again of what it's put in, and once.
    let both = settled(format!("0 {told} {}", mark("b", "2px")));
    assert_eq!((by(&both), plain(&both)), (Some("data-x"), "0 1px 2px"));
    assert_eq!(kept(&both, "3px".into()), mark("data-x", "3px"));
    assert_eq!(kept("1px", "3px".into()), "3px");
    // Tokens apart stay apart, and a name can't end the comment.
    assert_eq!(bare(&format!("a{}", mark("x", "b"))), "a/**/b");
    assert_eq!(plain(&mark("x*/y", "1")), "1");
    // One cut short still counts.
    assert_eq!(by("\u{1}"), None);
    assert_eq!(by("/*\u{1}abc"), Some(""));
    assert_eq!(mark("x", " "), mark("x", ""));
}
