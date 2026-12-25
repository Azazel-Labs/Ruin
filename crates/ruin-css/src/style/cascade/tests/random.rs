//! `random()`: what shares a number, and that it stays the same.

use super::*;

fn width(d: &Doc, id: &str) -> f32 {
    let Size::Length(l) = d.by_id(id).width else {
        panic!("{:?}", d.by_id(id).width)
    };
    l.resolve(0.0, &d.by_id(id).length_ctx(d.styles.root, (800.0, 600.0)))
}

fn height(d: &Doc, id: &str) -> f32 {
    let Size::Length(l) = d.by_id(id).height else {
        panic!("{:?}", d.by_id(id).height)
    };
    l.resolve(0.0, &d.by_id(id).length_ctx(d.styles.root, (800.0, 600.0)))
}

const LIST: &str = "<ul><li id='a'></li><li id='b'></li><li id='c'></li></ul>";

#[test]
fn each_element_and_property_has_its_own_unless_named() {
    let d = doc(LIST, "li { width: random(10px, 1000px); height: random(10px, 1000px) }");
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    let all = ["a", "b", "c"].map(|i| [width(&d, i), height(&d, i)]).concat();
    for (i, w) in all.iter().enumerate() {
        assert!((10.0..=1000.0).contains(w), "{all:?}");
        assert!(!all[..i].contains(w), "{all:?}");
    }
    let d = doc(
        LIST,
        "li { width: random(--x, 10px, 1000px); height: random(--x element-scoped, 10px, 1000px) }",
    );
    assert_eq!([width(&d, "a"); 2], [width(&d, "b"), width(&d, "c")]);
    assert_ne!(height(&d, "a"), height(&d, "b"));
    // Styled again, each has what it had.
    let again = doc(
        LIST,
        "li { width: random(--x, 10px, 1000px); height: random(--x element-scoped, 10px, 1000px) }",
    );
    assert_eq!(height(&d, "b"), height(&again, "b"));
}

#[test]
fn steps_limits_and_fixed_numbers() {
    for (value, expected) in [
        ("random(fixed 0, 10px, 20px)", 10.0),
        ("random(fixed 0.5, 10px, 20px)", 15.0),
        ("random(fixed 0.5, 20px, 10px)", 20.0),
        ("random(fixed 0, 10px, 21px, 5px)", 10.0),
        ("random(fixed 0.5, 10px, 21px, 5px)", 15.0),
        ("random(fixed 1, 10px, 21px, 5px)", 20.0),
        ("random(fixed 0.5, 10px, 21px, -5px)", 15.5),
        ("calc(random(fixed 0.5, 1, 3) * 1px)", 2.0),
        ("random(fixed 0.5, random(fixed 0.5, 0px, 4px), 1em)", 9.0),
        ("random(fixed 1, 0px, 100px, 33.333px)", 100.0),
    ] {
        let d = doc(LIST, &format!("li {{ width: {value} }}"));
        assert!(d.diags.is_empty(), "{value}: {:?}", d.diags);
        assert!((width(&d, "a") - expected).abs() < 0.01, "{value}: {}", width(&d, "a"));
    }
}

/// An unregistered custom property has a `random()` as it's written, each use its own; a registered one has one number,
/// which its children inherit.
#[test]
fn a_registered_property_keeps_its_number() {
    let d = doc(
        "<div id='a'><div id='b'></div></div>",
        "@property --r { syntax: '<length>'; inherits: true; initial-value: 0px }
         #a { --r: random(0px, 1000px); --u: random(0px, 1000px); }
         div { width: var(--r); height: var(--u) }",
    );
    assert_eq!(width(&d, "a"), width(&d, "b"));
    assert_ne!(height(&d, "a"), height(&d, "b"));
}

#[test]
fn says_what_it_cant_do() {
    for css in [
        "random(1px)",
        "random(1px, 2px, 3px, 4px)",
        "random(fixed 2, 1px, 2px)",
        "random(1px, 2deg)",
        "random(,1px)",
    ] {
        let d = doc(LIST, &format!("li {{ width: {css} }}"));
        assert_eq!(
            d.diags.iter().map(|d| d.code).collect::<Vec<_>>(),
            ["invalid-value"],
            "{css}"
        );
    }
    let d = doc(LIST, "@keyframes k { to { opacity: random(0, 1) } }");
    assert_eq!(d.diags[0].code, "unsupported-value");
}
