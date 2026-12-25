//! `@function`, `if()` and `inherit()` in the cascade: what web-platform-tests (see `wpt`) don't cover, such as what's
//! reported, and what's shared and kept from restyle to restyle.

use super::*;

const WIDE: (f32, f32) = (800.0, 600.0);

fn width(d: &Doc, id: &str) -> f32 {
    let Size::Length(l) = d.by_id(id).width else {
        panic!("{:?}", d.by_id(id).width)
    };
    l.resolve(0.0, &d.by_id(id).length_ctx(d.styles.root, WIDE))
}

#[test]
fn says_why_a_call_came_to_nothing() {
    let f = "@function --size(--n <number>, --by: 2) returns <length> { result: calc(var(--n) * var(--by) * 1px) }";
    for (css, code, says) in [
        ("width: --sise(1)", "undefined-function", "`--sise`"),
        ("width: --size()", "function-arguments", "`--n`, which has no default"),
        (
            "width: --size(1, 2, 3)",
            "function-arguments",
            "takes 2 and this gives it 3",
        ),
        ("width: --size(1, red)", "wrong-type", "`<length>`"),
        (
            "--a: --size(var(--a)); width: var(--a, 1px)",
            "cyclic-value",
            "needs itself",
        ),
        ("width: inherit(--none)", "undefined-variable", "`--none`"),
        ("width: if(style(--none): 1px)", "invalid-value", "`width`"),
    ] {
        let d = doc("<div id='a'></div>", &format!("{f} #a {{ {css} }}"));
        let found: Vec<_> = d.diags.iter().map(|d| d.code).collect();
        assert!(found.contains(&code), "{css}: {:?}", d.diags);
        assert!(d.diags.iter().any(|d| d.message.contains(says)), "{css}: {:?}", d.diags);
    }
    let d = doc("<div id='a'></div>", &format!("{f} #a {{ width: --sise(1) }}"));
    assert_eq!(d.diags[0].help.as_deref(), Some("did you mean `--size()`?"));
}

/// Functions that call others twice double with every level: each takes a bounded amount of work.
#[test]
fn doubling_and_deep_calls_end() {
    let mut css = String::from("@function --f0(--x) { result: var(--x) var(--x) }");
    for i in 1..40 {
        css += &format!("@function --f{i}(--x) {{ result: --f{}(var(--x) var(--x)) }}", i - 1);
    }
    css += "#a { --v: --f39(aaaaaaaa); width: var(--v, 7px) }";
    let d = doc("<div id='a'></div>", &css);
    assert_eq!(width(&d, "a"), 7.0);
    assert!(d.diags.iter().any(|d| d.code == "value-too-long"), "{:?}", d.diags);
}

/// Elements with the same rules share styles, but not where a value is of their parents.
#[test]
fn inherit_isnt_shared_between_parents() {
    let d = doc(
        "<div style='--w: 1px'><p id='a'></p></div><div style='--w: 2px'><p id='b'></p><p id='c'></p></div>",
        "p { --w: 9px; width: calc(inherit(--w) * 10) }",
    );
    assert_eq!([width(&d, "a"), width(&d, "b"), width(&d, "c")], [10.0, 20.0, 20.0]);
    assert!(d.diags.is_empty(), "{:?}", d.diags);
}

/// A child inherits what a value came to on its parent, not the call.
#[test]
fn calls_are_worked_out_where_theyre_declared() {
    let d = doc(
        "<div id='p'><div id='a'></div></div>",
        "@function --twice(--x) { result: calc(var(--x) * var(--by)) }
         #p { --by: 2; --w: --twice(5px) } #a { --by: 10; width: var(--w) }",
    );
    assert_eq!(width(&d, "a"), 10.0);
}

#[test]
fn a_media_query_in_a_value_restyles_when_its_answer_changes() {
    let css = "@function --w() { result: 1px; @media (width < 500px) { result: 2px } }
               #a { width: --w() } #b { width: if(media(width < 500px): 3px; else: 4px) }";
    let mut d = doc("<div id='a'></div><div id='b'></div>", css);
    assert_eq!([width(&d, "a"), width(&d, "b")], [1.0, 4.0]);
    assert!(!d.index.update_media(&d.sheets, (700.0, 600.0)), "no answer changed");
    assert!(d.index.update_media(&d.sheets, (400.0, 600.0)));
    let start = d
        .tree
        .children(d.tree.root())
        .map(|node| RestyleRoot { node, deep: true })
        .collect::<Vec<_>>();
    restyle(
        CascadeInput {
            tree: &d.tree,
            atoms: &mut d.atoms,
            sheets: &d.sheets,
            index: &d.index,
            source: SourceId(0),
            viewport: (400.0, 600.0),
            fonts: None,
        },
        &mut d.styles,
        &start,
        &mut d.diags,
    );
    assert_eq!([width(&d, "a"), width(&d, "b")], [2.0, 3.0]);
}

#[test]
fn a_media_query_in_a_style_attribute_is_of_the_viewport() {
    let d = doc(
        "<div id='a' style='width: if(media(width < 500px): 3px; else: 4px)'></div>",
        "",
    );
    assert_eq!(width(&d, "a"), 4.0);
    assert!(d.styles.viewport_dependent && d.styles.reads_environment);
}

/// `style()` compares a registered property as its type, and an unregistered one as it's written.
#[test]
fn style_queries_compare_by_type() {
    let d = doc(
        "<div id='a'></div>",
        "@property --l { syntax: '<length>'; inherits: true; initial-value: 0px }
         #a { --l: 1in; --m: 1in;
              width: if(style(--l: 96px) and style(not (--m: 96px)): 1px; else: 2px);
              height: if(style(90px < --l <= 96px): 1px; else: 2px) }",
    );
    assert_eq!(width(&d, "a"), 1.0);
    assert_eq!(d.by_id("a").height, Size::Length(Length::Px(1.0)));
}

/// The sheet that docs/css-functions-and-scope.md opens with does what the page says.
#[test]
fn the_pages_example() {
    let page = include_str!("../../../../../../docs/css-functions-and-scope.md");
    let css = page.split("```css").nth(1).unwrap().split("```").next().unwrap();
    let html = "<div class='card' id='card'><img id='in' src='a.png'><div class='content'><img id='out' src='a.png'>\
        </div></div><ul><li id='one'>1<ul><li>2<ul><li id='three'>3</li></ul></li></ul></li></ul>";
    let d = doc(html, css);
    assert_eq!(d.diags, []);
    let same = doc(
        "<div id='a'></div><p id='b'></p>",
        "#a { padding: 12px; border-radius: 8px } #b { color: gray }",
    );
    assert_eq!(d.by_id("card").padding, same.by_id("a").padding);
    assert_eq!(d.by_id("in").border_radius, same.by_id("a").border_radius);
    assert_ne!(d.by_id("out").border_radius, same.by_id("a").border_radius);
    assert_eq!(d.by_id("three").color, same.by_id("b").color);
    assert_ne!(d.by_id("one").color, same.by_id("b").color);
}

#[test]
fn attributes_give_values_of_a_type() {
    let html = "<i id='a' data-w='12' data-c='#f00' data-s='say \"a\\b\"' data-u='url(a.png)' data-v='var(--n)'></i>";
    let of = |css: &str| {
        let d = doc(html, &format!("#a {{ --n: 7px; {css} }}"));
        let codes: Vec<_> = d.diags.iter().map(|d| d.code).collect();
        (width(&d, "a"), d.by_id("a").color, codes)
    };
    assert_eq!(of("width: attr(data-w px)").0, 12.0);
    assert_eq!(of("width: calc(attr(data-w number) * 2px)").0, 24.0);
    assert_eq!(of("width: attr(data-v type(<length>))").0, 7.0);
    assert_eq!(of("width: attr(data-none px, 3px)").0, 3.0);
    assert_eq!(of("width: attr(data-c px, attr(data-w px))").0, 12.0);
    let red = Color::from_hex(0xff0000);
    assert_eq!(of("width: 1px; color: attr(data-c type(<color>))").1, red);
    // Why it came to nothing.
    for (value, code) in [
        ("attr(data-none px)", "undefined-attribute"),
        ("attr(data-c px)", "wrong-type"),
        ("attr(data-w type(<image>), 1px)", "unsupported-value"),
        ("attr(data-w px 2)", "invalid-value"),
        ("attr()", "invalid-value"),
    ] {
        let css = format!("#a {{ width: {value} }}");
        let d = doc(html, &css);
        assert_eq!(d.diags.iter().map(|d| d.code).collect::<Vec<_>>(), [code], "{value}");
    }
    // An attribute neither gives a URL nor chooses one.
    for value in [
        "attr(data-u type(*))",
        "if(style(--w: 12): url(a.png))",
        "if(style(--n: attr(data-w px)): none; else: url(a.png))",
    ] {
        let d = doc(html, &format!("#a {{ --n: 7px; background-image: {value} }}"));
        let refused = d.diags.iter().any(|d| d.code == "attribute-url");
        assert_eq!(refused, value.contains("attr"), "{value}");
    }
    // Content that's only an attribute's text is read as it's drawn, and what's of one element is no other's.
    let d = doc(
        "<i id='a' data-w='1'></i><i id='b' data-w='2'></i>",
        "i { width: attr(data-w px); content: attr(data-w) }",
    );
    assert_eq!((width(&d, "a"), width(&d, "b")), (1.0, 2.0));
    assert_eq!(d.by_id("a").content, d.by_id("b").content);
}
