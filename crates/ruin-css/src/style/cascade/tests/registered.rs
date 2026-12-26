use super::*;
use crate::style::values::{Length, Size};

const REGISTERED: &str = r"
    @property --gap { syntax: '<length>'; inherits: false; initial-value: 3px }
    @property --tint { syntax: '<color>'; inherits: true; initial-value: red }
    @property --size { syntax: '<length>'; inherits: true; initial-value: 1px }
";

#[test]
fn unset_registered_properties_have_their_initial_values() {
    let d = doc(
        "<div id='p'><span id='c'></span></div>",
        &format!("{REGISTERED} #c {{ width: var(--gap); height: var(--size) }}"),
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    let c = d.by_id("c");
    assert_eq!(c.custom_property("--gap"), Some("3px"));
    assert_eq!(c.custom_property("--tint"), Some("rgb(255 0 0)"));
    assert_eq!(c.width, Size::Length(Length::Px(3.0)));
    assert_eq!(c.height, Size::Length(Length::Px(1.0)));
}

#[test]
fn registered_properties_that_dont_inherit_start_over() {
    let d = doc(
        "<div id='p'><span id='c'></span><span id='i'></span></div>",
        &format!("{REGISTERED} #p {{ --gap: 9px; --size: 7px }} #i {{ --gap: inherit }}"),
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    assert_eq!(d.by_id("p").custom_property("--gap"), Some("9px"));
    assert_eq!(d.by_id("c").custom_property("--gap"), Some("3px"));
    assert_eq!(d.by_id("c").custom_property("--size"), Some("7px"));
    assert_eq!(d.by_id("i").custom_property("--gap"), Some("9px"));
}

#[test]
fn registered_values_are_computed() {
    let d = doc(
        "<div id='p'><span id='c'></span></div>",
        &format!(
            "{REGISTERED} #p {{ font-size: 10px; --size: 2em; --tint: blue }}
             #c {{ font-size: 20px; width: var(--size) }}"
        ),
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    // In pixels on the element that sets it, so its children inherit pixels, not `em`s of their own.
    assert_eq!(d.by_id("p").custom_property("--size"), Some("20px"));
    assert_eq!(d.by_id("c").custom_property("--size"), Some("20px"));
    assert_eq!(d.by_id("c").width, Size::Length(Length::Px(20.0)));
    assert_eq!(d.by_id("c").custom_property("--tint"), Some("rgb(0 0 255)"));
}

#[test]
fn invalid_registered_values_fall_back_with_a_diagnostic() {
    let d = doc(
        "<div id='p'><span id='c'></span><span id='g'></span></div>",
        &format!(
            "{REGISTERED} #p {{ --size: 5px }} #c {{ --size: red; --gap: blue }}
             #g {{ --gap: var(--nothing) }}"
        ),
    );
    // An inheriting property takes its parent's value; one that doesn't, its initial value.
    assert_eq!(d.by_id("c").custom_property("--size"), Some("5px"));
    assert_eq!(d.by_id("c").custom_property("--gap"), Some("3px"));
    assert_eq!(d.by_id("g").custom_property("--gap"), Some("3px"));
    let codes: Vec<_> = d.diags.iter().map(|d| d.code).collect();
    assert_eq!(codes, ["invalid-registered-value"; 3], "{:?}", d.diags);
    assert!(d.diags.iter().all(|d| d.help.is_some()));
}

#[test]
fn registered_values_take_var_from_the_element() {
    let d = doc(
        "<div id='p'><span id='c'></span></div>",
        &format!("{REGISTERED} #p {{ --base: 4px; --size: calc(var(--base) * 3) }} #c {{ --base: 1px }}"),
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    assert_eq!(d.by_id("p").custom_property("--size"), Some("12px"));
    // Computed on the parent: the child's --base doesn't change it.
    assert_eq!(d.by_id("c").custom_property("--size"), Some("12px"));
}

#[test]
fn registered_styles_match_unshared_ones_after_restyles() {
    let mut d = doc(
        "<div id='p'><span class='x'></span><span class='x'></span><b id='b'></b></div>",
        &format!("{REGISTERED} .on {{ --gap: 1em; --tint: green; font-size: 30px }} .x {{ width: var(--gap) }}"),
    );
    assert_same_as_unshared(&mut d);
    d.add_class("p", "on");
    assert_same_as_unshared(&mut d);
    assert_eq!(d.by_id("p").custom_property("--gap"), Some("30px"));
    assert_eq!(d.by_id("b").custom_property("--gap"), Some("3px"));
}

#[test]
fn unregistered_pages_keep_their_sets_shared() {
    let d = doc("<div id='p'><span id='c'></span></div>", "#p { --a: 1px }");
    assert!(d.index.registry().is_empty());
    assert!(Arc::ptr_eq(&d.by_id("p").custom, &d.by_id("c").custom));
    assert!(d.by_id("c").custom_base.is_none());
}

#[test]
fn a_variable_joins_no_tokens() {
    let d = doc(
        "<div id='a'></div><div id='b'></div>",
        "#a { --n: 20; width: 7px; width: var(--n)px } #b { --a: 1; --b: 5px; width: 9px; width: var(--a)var(--b) }",
    );
    // `20 px` and `1 5px`, not `20px` and `15px`: both invalid, so the width is `auto`.
    for id in ["a", "b"] {
        assert_eq!(d.by_id(id).width, Size::Auto, "{id}");
    }
}
