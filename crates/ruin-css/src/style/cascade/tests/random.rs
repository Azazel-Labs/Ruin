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
        ("random(fixed 0.5, 1em, 32px)", 24.0),
        ("random(fixed 0.5, 10px, 100px, infinity * 1px)", 10.0),
        ("random(fixed 0.5, 10px, 20px, -infinity * 1px)", 15.0),
        ("random(fixed 0.5, 10px, infinity * 1px)", 0.0),
        ("random(fixed 0.5, infinity * 1px, 10px)", 1e9),
        ("random(fixed calc(1 / 4), 0px, 100px)", 25.0),
    ] {
        let d = doc(LIST, &format!("li {{ width: {value} }}"));
        assert!(d.diags.is_empty(), "{value}: {:?}", d.diags);
        assert!((width(&d, "a") - expected).abs() < 0.01, "{value}: {}", width(&d, "a"));
    }
}

/// One in another is worked out before it, each argument once, so that nesting them takes no more than writing them. The
/// deepest are dropped as math that nests too deep is, wherever they're written.
#[test]
fn numbers_in_each_other() {
    let nest = |depth: usize, start: &str, end: &str| {
        format!("{}{start}{}", "random(fixed 0.5, ".repeat(depth), end.repeat(depth))
    };
    // Halfway from the last to 16px, again and again.
    for (depth, expected) in [(1, 8.0), (2, 12.0), (14, 15.999), (32, 16.0)] {
        for end in [", 16px)", ", 1em)", ", 16px, 0px)"] {
            let value = nest(depth, "0px", end);
            for css in [
                format!("li {{ width: {value} }}"),
                format!("li {{ --w: {value}; width: var(--w) }}"),
                format!("@function --f() {{ result: {value} }} li {{ width: --f() }}"),
            ] {
                let d = doc(LIST, &css);
                assert_eq!(d.diags, [], "{css}");
                assert!((width(&d, "a") - expected).abs() < 0.01, "{css}: {}", width(&d, "a"));
            }
        }
    }
    for depth in [33, 1000, 20_000] {
        let value = nest(depth, "0px", ", 16px)");
        for (css, codes) in [
            (format!("li {{ width: {value} }}"), &["invalid-value"][..]),
            (
                format!("li {{ --w: {value}; width: var(--w) }}"),
                &["invalid-value", "undefined-variable"],
            ),
        ] {
            let d = doc(LIST, &css);
            assert_eq!(d.diags.iter().map(|d| d.code).collect::<Vec<_>>(), codes, "{depth}");
            assert_eq!(d.by_id("a").width, Size::Auto, "{depth}");
        }
    }
    // Each has a number of its own, the one inside too.
    let d = doc(LIST, "li { width: random(random(0px, 1000px), 2000px) }");
    assert_ne!(width(&d, "a"), width(&d, "b"));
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
        "random(fixed random(0, 1), 1px, 2px)",
        "random(,1px)",
    ] {
        let d = doc(LIST, &format!("li {{ width: {css} }}"));
        assert_eq!(
            d.diags.iter().map(|d| d.code).collect::<Vec<_>>(),
            ["invalid-value"],
            "{css}"
        );
    }
    let d = doc(LIST, "@position-try --k { width: random(1px, 2px) }");
    assert_eq!(d.diags[0].code, "unsupported-value");
}

/// What web-platform-tests' `random-item-computed`, `-nested`, `-attr-taint` and `-unresolvable-argument` ask, a color
/// from `#010000` to `#030000` being the first to the third item.
#[test]
fn an_item_is_picked_by_its_key() {
    let html = "<div id='p'><div id='a' data-idx='0' data-url='url(x.png)'></div></div>";
    let abc = "#010000, #020000, #030000";
    for (key, expected) in [
        ("fixed 0", 1),
        ("fixed 0.5", 2),
        ("fixed 0.999", 3),
        ("fixed 1", 3),
        ("fixed calc(0.5)", 2),
        ("fixed calc(1 / 4)", 1),
        ("{fixed 0}", 1),
        ("var(--key)", 1),
        ("{ var(--key) }", 1),
        ("fixed attr(data-idx type(<number>))", 1),
    ] {
        let css = format!("#p {{ --key: fixed 0 }} #a {{ color: random-item({key}, {abc}) }}");
        let d = doc(html, &css);
        assert_eq!(d.diags, [], "{key}");
        assert_eq!(d.by_id("a").color, Color::from_hex(expected << 16), "{key}");
    }
    for (value, expected) in [
        ("random-item(auto, #010000)", 1),
        ("random-item(fixed 1, #010000)", 1),
        ("random-item(fixed 0, random-item(fixed 0.999, red, #010000), blue)", 1),
        ("var(--missing, random-item(fixed 0, #010000, blue))", 1),
        ("random-item(fixed 0.999, var(--missing), #010000)", 1),
        ("random-item(fixed 0, var(--missing, #010000), blue)", 1),
        ("var(--list)", 1),
        ("--pick(#010000)", 1),
    ] {
        let css = format!(
            "@function --pick(--c) {{ result: random-item(fixed 0, var(--c), blue) }}
             #a {{ --list: random-item(fixed 0, #010000, blue); color: {value} }}"
        );
        let d = doc(html, &css);
        assert_eq!(d.diags, [], "{value}");
        assert_eq!(d.by_id("a").color, Color::from_hex(expected << 16), "{value}");
    }
    let d = doc(html, "#a { margin: random-item(fixed 0, 1px 2px, 3px 4px) }");
    assert_eq!(d.by_id("a").margin[1], LengthAuto::Length(Length::Px(2.0)));
    // What's wrong once it's picked. An attribute doesn't choose a URL either.
    for (value, code) in [
        ("color: random-item(fixed 0.5, red, , blue)", "invalid-value"),
        (
            "color: random-item(fixed 0, var(--missing), blue)",
            "undefined-variable",
        ),
        ("color: random-item(foo, red, blue)", "invalid-value"),
        ("color: random-item(fixed -0.5, red, blue)", "invalid-value"),
        (
            "background-image: random-item(fixed attr(data-idx type(<number>)), url(a.png), none)",
            "attribute-url",
        ),
    ] {
        let d = doc(html, &format!("#a {{ {value} }}"));
        assert_eq!(d.diags.iter().map(|d| d.code).collect::<Vec<_>>(), [code], "{value}");
    }
}

/// What `random-item-valid` and `-invalid` ask: only how it's written is checked before an element is at hand.
#[test]
fn an_items_list_is_checked_as_written() {
    for valid in [
        "auto, serif",
        "auto ,serif ,sans-serif",
        "auto, serif,",
        "auto, , serif",
        "auto, {Times, serif}, sans-serif, { monospace }",
        "auto, {Times, serif} ",
        "{--x}, serif, sans-serif",
        "foo, serif",
        "var(--key), serif",
    ] {
        let d = doc(LIST, &format!("#none {{ font-family: random-item({valid}) }}"));
        assert_eq!(d.diags, [], "{valid}");
    }
    for invalid in [
        "",
        " ",
        "auto",
        ", serif, sans-serif",
        "auto, !",
        "auto, ;",
        "auto, ]",
        "auto, {Times, serif} extra",
        "auto, extra {Times, serif}",
    ] {
        let d = doc(LIST, &format!("#none {{ font-family: random-item({invalid}) }}"));
        assert_ne!(d.diags, [], "{invalid}");
    }
}

/// What `random-item-in-shorthand` and the end of `random-item-computed` ask of twelve elements and eight items.
#[test]
fn items_are_shared_as_the_key_says() {
    let html: String = (0..12).map(|i| format!("<i id='e{i}'></i>")).collect();
    let picked = |value: &str| -> Vec<[f32; 4]> {
        let d = doc(&html, &format!("i {{ {value} }}"));
        assert_eq!(d.diags, [], "{value}");
        (0..12)
            .map(|i| {
                d.by_id(&format!("e{i}")).padding.map(|l| match l {
                    Length::Px(v) => v,
                    _ => panic!("{l:?}"),
                })
            })
            .collect()
    };
    let items = "1px, 2px, 3px, 4px, 5px, 6px, 7px, 8px";
    let differ = |all: &[[f32; 4]], side: usize| all.iter().any(|p| p[side] != all[0][side]);
    for (key, each) in [
        ("auto", true),
        ("--x", false),
        ("property-scoped", false),
        ("element-scoped", true),
        ("--x element-scoped", true),
    ] {
        let all = picked(&format!("padding: random-item({key}, {items})"));
        assert!(all.iter().all(|p| p.iter().all(|v| *v == p[0])), "{key}: {all:?}");
        assert_eq!(differ(&all, 0), each, "{key}: {all:?}");
    }
    // Two in a value are two choices, and so are the one inside another and the one it's in.
    let all = picked(&format!(
        "padding: random-item(auto, {items}) random-item(auto, {items})"
    ));
    assert!(all.iter().any(|p| p[0] != p[1]));
    let all = picked("padding: random-item(auto, random-item(auto, 1px, 2px), random-item(auto, 2px, 1px))");
    assert!(differ(&all, 0), "{all:?}");
    // A custom property's choice is its own, and the same from wherever it's read.
    let a = picked(&format!(
        "--b: random-item(auto, {items}); --a: var(--b) var(--b); padding: var(--b)"
    ));
    let b = picked(&format!(
        "--c: if(style(--b: 0): 1; else: 2); --b: random-item(auto, {items}); padding: var(--b)"
    ));
    assert_eq!(a, b);
}
