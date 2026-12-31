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

/// Text that's long and asked for many times, whatever asks: each value reads a bounded amount of it, and says so when it
/// would take more.
#[test]
fn long_text_isnt_read_again_and_again() {
    let long = "x ".repeat(30_000);
    let times = |n: usize, what: &str| what.repeat(n);
    let tests = |n: usize, test: &str| format!("if({} else: 5px)", times(n, &format!("style({test}): 1px; ")));
    for (what, value) in [
        ("a call", tests(1000, "--b: --b()")),
        ("a call beside another value", tests(1000, "--p: y --b()")),
        ("a call as a number", tests(1000, "--b() > 1")),
        ("a property", tests(1000, "--p: y")),
        ("a property as a number", tests(1000, "--p > 1")),
        ("a property and what it starts as", tests(1000, "--t: initial")),
        ("the parent's", tests(1000, "--none: inherit(--p)")),
        ("an attribute", tests(1000, "--none: attr(title)")),
        ("a typed function", tests(1000, "--none: --t()")),
        (
            "an argument",
            format!("calc({} 5px)", times(1000, "--first(1px, --b()) + ")),
        ),
        (
            "a fallback",
            format!("calc({} 5px)", times(1000, "0px * var(--none, --one()) + ")),
        ),
    ] {
        super::super::calls::ALL_READ.set(0);
        let d = doc(
            &format!("<div><p id='a' title='{long}'></p></div>"),
            &format!(
                "@function --b() {{ result: {long} }}
                 @function --t() returns <length> {{ result: {long} }}
                 @function --first(--x, --y) {{ result: var(--x) }}
                 @function --one() {{ --unused: {long}; result: 1 }}
                 @property --t {{ syntax: '*'; inherits: true; initial-value: {long} }}
                 div {{ --p: {long} }} #a {{ --t: y {long}; width: 3px; width: {value} }}"
            ),
        );
        let read = super::super::calls::ALL_READ.get();
        assert!(read < 9 << 20, "{what}: {read} bytes");
        assert!(
            d.diags.iter().any(|d| d.code == "value-too-long"),
            "{what}: {:?}",
            d.diags
        );
        assert!(
            matches!(d.by_id("a").width, Size::Auto),
            "{what}: {:?}",
            d.by_id("a").width
        );
    }
    // A few times is fine.
    let d = doc(
        "<p id='a'></p>",
        &format!(
            "@function --b() {{ result: {long} }} #a {{ --c: --b(); width: {} }}",
            tests(3, "--c: y --b()").replace("5px", "if(style(--c: --b()): 5px)")
        ),
    );
    assert_eq!(width(&d, "a"), 5.0);
    assert!(d.diags.is_empty(), "{:?}", d.diags);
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

/// A value that an attribute told stays told through custom properties, registered or not, what inherits them, functions
/// and conditions: no URL is of it, or is chosen by it. What isn't a URL can be, and so can a URL beside it.
#[test]
fn no_url_is_told_by_an_attribute() {
    let html = "<div id='p' data-n='7' data-u='url(a.png)'><div id='a' data-n='7' data-u='url(a.png)' data-s='a.png'></div></div>";
    let common = "@property --r { syntax: '<number>'; inherits: false; initial-value: 0 }
         @property --deep { syntax: '<number>'; inherits: true; initial-value: 0 }
         @property --l { syntax: '<length>'; inherits: true; initial-value: 0px }
         @function --pick(--v) { result: if(style(--v: 7): url(a.png); else: none) }
         @function --told() { --v: attr(data-n number); result: var(--v) }";
    for (refused, css) in [
        (true, "--u: attr(data-u type(*)); background-image: var(--u)"),
        (
            true,
            "--u: attr(data-u type(*)); --v: var(--u); background-image: var(--v)",
        ),
        (true, "--u: url(a.png) attr(data-n px); background: var(--u)"),
        (
            true,
            "--n: attr(data-n number); background-image: if(style(--n: 7): url(a.png); else: none)",
        ),
        (
            true,
            "--n: attr(data-n number); background-image: if(style(--n: 8): none; else: url(a.png))",
        ),
        (
            true,
            "--n: attr(data-n number); --m: var(--n); background-image: if(style(--m): url(a.png); else: none)",
        ),
        (
            true,
            "--r: attr(data-n type(<number>)); background-image: if(style(--r > 6): url(a.png); else: none)",
        ),
        (
            true,
            "--r: min(attr(data-n type(<number>)), 7); background-image: if(style(--r = 7): url(a.png); else: none)",
        ),
        (
            true,
            "--l: calc(1em * attr(data-n number)); background-image: if(style(--l > 1px): url(a.png); else: none)",
        ),
        (
            true,
            "--b: if(style(--n: attr(data-n number)): 1; else: 2); background-image: if(style(--b: 2): url(a.png); else: none)",
        ),
        (true, "--n: attr(data-n number); background-image: --pick(var(--n))"),
        (true, "background-image: --pick(--told())"),
        (
            true,
            "--n: --told(); background-image: var(--n, none) if(style(--n: 7): url(a.png))",
        ),
        (
            true,
            "--i: random-item(fixed calc(attr(data-n number) / 7), none, url(a.png)); background-image: var(--i)",
        ),
        (true, "background-image: if(style(--deep: 7): url(a.png); else: none)"),
        (true, "background-image: if(style(--plain: 7): url(a.png); else: none)"),
        (true, "background-image: if(style(--lazy: 7): url(a.png); else: none)"),
        (
            true,
            "background-image: if(style(--x: inherit(--gone)): none; else: url(a.png))",
        ),
        // The element's own value isn't its parent's.
        (
            false,
            "--deep: 7; background-image: if(style(--deep: 7): url(a.png); else: none)",
        ),
        (
            false,
            "--r: 7; background-image: if(style(--r: 7): url(a.png); else: none)",
        ),
        (
            false,
            "--n: attr(data-n number); background: url(a.png) calc(var(--n) * 1px) 0",
        ),
        (
            false,
            "--n: attr(data-n number); width: calc(var(--n) * 1px); background-image: url(a.png)",
        ),
        (
            false,
            "--n: attr(data-none number, 7); background-image: if(style(--n: 7): url(a.png); else: none)",
        ),
    ] {
        let css = format!(
            "{common} #p {{ --deep: attr(data-n type(<number>)); --plain: attr(data-n number); --lazy: var(--plain);
                --gone: attr(data-n number); --x: 1 }} #a {{ {css} }}"
        );
        let d = doc(html, &css);
        let said = d.diags.iter().any(|d| d.code == "attribute-url");
        let a = d.by_id("a");
        let drawn = a.background_image.is_some();
        assert_eq!((said, drawn), (refused, !refused), "{css}: {:?}", d.diags);
        assert!(d.diags.iter().all(|d| !d.message.contains('\u{1}')), "{:?}", d.diags);
    }
    // What reads a custom property sees no more than its value.
    let d = doc(
        html,
        "#p { --n: attr(data-n px); --m: 1px var(--n) } #a { --o: calc(var(--n) * 2) }",
    );
    let a = d.by_id("a");
    assert_eq!(a.custom_property("--n"), Some("7px"));
    assert_eq!(a.custom_property("--m"), Some("1px 7px"));
}
