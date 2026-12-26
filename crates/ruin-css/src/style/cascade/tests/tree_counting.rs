//! `sibling-index()` and `sibling-count()` in the cascade.
use super::*;
use crate::style::values::TransformFn;

const LIST: &str = "<ul id='u'><li id='a'></li><li id='b'></li> text <li id='c'></li></ul>";

fn width(d: &Doc, id: &str) -> Size {
    d.by_id(id).width
}

#[test]
fn each_element_has_its_own_place() {
    let mut d = doc(
        LIST,
        "li { width: calc(sibling-index() * 10px); height: calc(100px / sibling-count()); z-index: sibling-index(); \
         transition-delay: calc(sibling-index() * 100ms); rotate: calc(sibling-index() * 30deg) }",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    for (id, i) in [("a", 1.0), ("b", 2.0), ("c", 3.0)] {
        let s = d.by_id(id);
        assert_eq!(s.width, Size::Length(Length::Px(10.0 * i)), "{id}");
        assert_eq!(s.height, Size::Length(Length::Px(100.0 / 3.0)), "{id}");
        assert_eq!(s.z_index, Some(i as i32));
        assert!((s.transitions.as_ref().unwrap().delay[0] - 0.1 * i).abs() < 1e-6);
        let all = s.transforms();
        assert!(
            matches!(all[..], [TransformFn::Rotate(r)] if (r - 30.0 * i).abs() < 1e-4),
            "{all:?}"
        );
    }
    assert!(d.styles.tree_counting);
    assert_same_as_unshared(&mut d);
}

#[test]
fn a_custom_property_counts_where_it_is_used() {
    let d = doc(
        LIST,
        "@property --at { syntax: '<integer>'; inherits: true; initial-value: 0 } \
         ul { --n: sibling-count(); --at: sibling-index() } \
         li { width: calc(var(--n) * 1px); height: calc(var(--at) * 1px) }",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    // An unregistered property is its tokens, counted on the element that reads it; a registered one is
    // computed where it's set, and inherited as the number.
    assert_eq!(width(&d, "b"), Size::Length(Length::Px(3.0)));
    assert_eq!(d.by_id("b").height, Size::Length(Length::Px(1.0)));
    assert_eq!(d.by_id("u").custom_property("--at"), Some("1"));
}

#[test]
fn pseudo_elements_count_as_their_element() {
    let d = doc(LIST, "li::before { content: ''; width: calc(sibling-index() * 1px) }");
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    let before = |id| d.by_id(id).generated.as_ref().unwrap().before.as_ref().unwrap().width;
    assert_eq!(before("a"), Size::Length(Length::Px(1.0)));
    assert_eq!(before("c"), Size::Length(Length::Px(3.0)));
}

#[test]
fn inline_styles_count_too() {
    let d = doc(
        "<p><b id='x' style='width: calc(sibling-index() * 5px)'></b><b id='y' style='width: calc(sibling-index() * 5px)'></b></p>",
        "",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    assert_eq!(width(&d, "x"), Size::Length(Length::Px(5.0)));
    assert_eq!(width(&d, "y"), Size::Length(Length::Px(10.0)));
}

#[test]
fn bad_uses_are_reported_as_they_are_parsed() {
    let d = doc(
        LIST,
        "li { width: sibling-index(1) } li { width: calc(sibling-index() * 1px 2) } \
         li { width: sibling-index() } @keyframes k { to { opacity: calc(1 / sibling-index()) } } \
         @position-try --t { top: calc(sibling-index() * 1px) }",
    );
    let codes: Vec<_> = d.diags.iter().map(|d| d.code).collect();
    assert_eq!(
        codes,
        [
            "invalid-value",
            "invalid-value",
            "invalid-value",
            "unsupported-value",
            "unsupported-value"
        ],
        "{:?}",
        d.diags
    );
    assert_eq!(width(&d, "a"), Size::Auto);
}

#[test]
fn random_is_planned() {
    let d = doc(LIST, "li { width: calc(random(10px, 20px) + 1px) }");
    assert_eq!(d.diags.len(), 1);
    assert_eq!(d.diags[0].code, "planned-value");
    assert_eq!(width(&d, "a"), Size::Auto);
}
