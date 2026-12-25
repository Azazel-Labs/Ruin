//! `@scope`, `@function`, `if()` and `inherit()` in a live document: after each change, what's updated is what a
//! fresh page has ([`step`] compares the frames).

use super::*;
use crate::style::values::{Color, Length, Size};

fn id(d: &Document, name: &str) -> NodeId {
    d.element_by_id(name).unwrap()
}

fn color(d: &Document, name: &str) -> Color {
    d.current().unwrap().styles.get(id(d, name)).unwrap().color
}

fn width(d: &Document, name: &str) -> f32 {
    match d.current().unwrap().styles.get(id(d, name)).unwrap().width {
        Size::Length(Length::Px(w)) => w,
        ref w => panic!("{w:?}"),
    }
}

#[test]
fn scopes_start_end_and_move_with_the_page() {
    let (red, blue) = (Color::from_hex(0xff0000), Color::from_hex(0x0000ff));
    let mut d = Document::from_html(
        "scoped.html",
        r##"<style>
@scope (.card) to (.slot) { p { color: #ff0000 } :scope { background: #dddddd } }
@scope (.dark) { p { color: #0000ff } }
@scope (.list:hover) { p { width: 50px } }
</style>
<div id="outer" class="dark"><div id="inner" class="card list"><p id="a">a</p><div id="slot" class="slot"><p id="b">b</p></div></div></div>
<div id="other"><style>@scope { p { width: 10px } }</style><p id="c">c</p></div>"##,
    );
    let node = |d: &Document, n: &str| id(d, n);
    for n in 0..12 {
        step(&mut d, |d| match n {
            1 => {
                d.set_class(node(d, "inner"), "card", false);
            }
            2 => {
                d.set_class(node(d, "inner"), "card", true);
                d.set_class(node(d, "slot"), "slot", false);
            }
            3 => {
                d.set_class(node(d, "slot"), "slot", true);
            }
            4 => {
                // The nearer scope wins, whichever rule is later.
                d.set_class(node(d, "inner"), "dark", true);
                d.set_class(node(d, "outer"), "dark", false);
                d.set_class(node(d, "outer"), "card", true);
                d.set_class(node(d, "inner"), "card", false);
            }
            5 => {
                d.set_class(node(d, "outer"), "dark", true);
                d.set_class(node(d, "inner"), "dark", false);
                d.set_class(node(d, "inner"), "card", true);
            }
            6 => d.move_node(node(d, "a"), node(d, "other"), None).unwrap(),
            7 => d.move_node(node(d, "a"), node(d, "inner"), None).unwrap(),
            8 => {
                // The sheet's scope is of what it's in now.
                let sheet = d.tree().children(node(d, "other")).next().unwrap();
                d.move_node(sheet, node(d, "slot"), None).unwrap();
            }
            9 => d.remove(node(d, "slot")).unwrap(),
            _ => {}
        });
        match n {
            0 | 3 => {
                assert_eq!([color(&d, "a"), color(&d, "b")], [red, blue], "{n}");
                assert_eq!(width(&d, "c"), 10.0);
            }
            1 => assert_eq!([color(&d, "a"), color(&d, "b")], [blue, blue]),
            2 => assert_eq!([color(&d, "a"), color(&d, "b")], [red, red]),
            4 => assert_eq!([color(&d, "a"), color(&d, "b")], [blue, blue]),
            5 | 7 => assert_eq!(color(&d, "a"), red),
            6 => assert_eq!(width(&d, "a"), 10.0),
            8 => assert_eq!(width(&d, "b"), 10.0),
            _ => {}
        }
    }
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
}

#[test]
fn values_from_functions_conditions_and_parents_follow_changes() {
    let mut d = Document::from_html(
        "functions.html",
        r##"<style>
@function --space(--n <number>, --unit <length>: 4px) returns <length> {
  --scale: if(style(--dense: 1): 0.5; else: 1);
  result: calc(var(--n) * var(--unit) * var(--scale));
}
.nest { --depth: calc(inherit(--depth, 0) + 1); width: --space(var(--depth), 10px) }
.dense { --dense: 1; height: random(10px, 90px) }
.nest::before { content: ""; width: random(10px, 90px) }
#bar { --full: attr(data-full number); width: calc(attr(data-value px, 1px) * var(--full)) }
#bar::before { content: attr(data-value type(<number>), "none") "!"; height: attr(data-full px) }
#even { width: if(style(--depth: 2): 1px; media(width < 300px): 2px; else: 3px); }
</style>
<div id="a" class="nest"><div id="b" class="nest"><div id="c" class="nest">c</div></div></div><div id="even">e</div><div id="bar" data-value="10" data-full="2"></div>"##,
    );
    for n in 0..6 {
        step(&mut d, |d| match n {
            0 => {
                let bar = id(d, "bar");
                d.set_attr(bar, "data-value", Some("30"));
            }
            5 => {
                let bar = id(d, "bar");
                d.set_attr(bar, "data-value", None);
            }
            1 => {
                let a = id(d, "a");
                d.set_class(a, "dense", true);
            }
            2 => {
                let b = id(d, "b");
                d.set_class(b, "nest", false);
            }
            3 => {
                let (c, a) = (id(d, "c"), id(d, "a"));
                d.move_node(c, a, None).unwrap();
            }
            4 => {
                let c = id(d, "c");
                d.set_attr(c, "style", Some("--depth: 7"));
            }
            _ => {}
        });
        match n {
            0 => assert_eq!([width(&d, "a"), width(&d, "b"), width(&d, "c")], [10.0, 20.0, 30.0]),
            1 => assert_eq!([width(&d, "a"), width(&d, "b"), width(&d, "c")], [5.0, 10.0, 15.0]),
            2 | 3 => assert_eq!(width(&d, "c"), 10.0),
            4 => assert_eq!(width(&d, "c"), 35.0),
            _ => assert_eq!(width(&d, "even"), 3.0),
        }
        assert_eq!(width(&d, "bar"), if n < 5 { 60.0 } else { 2.0 });
    }
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
}

#[test]
fn a_function_asks_the_container_around_its_element() {
    let mut d = Document::from_html(
        "containers.html",
        r##"<style>
@function --size() {
  result: 1px;
  @container (width > 100px) { result: 2px; @container (height > 100px) { result: 3px } }
}
section { container-type: size; height: 50px; width: 90px }
section div { width: --size(); height: 5px; container-type: size }
section::before { content: ""; display: block; height: --size() }
</style>
<section id="s"><div id="a"></div></section><section id="t"><div id="b"></div></section><div id="out"></div>"##,
    );
    for (n, (style, a)) in [
        ("", 1.0),
        ("width: 120px", 2.0),
        ("width: 120px; height: 120px", 3.0),
        ("width: 80px", 1.0),
    ]
    .into_iter()
    .enumerate()
    {
        step(&mut d, |d| {
            let s = id(d, "s");
            d.set_attr(s, "style", Some(style));
        });
        assert_eq!([width(&d, "a"), width(&d, "b")], [a, 1.0], "{n}");
    }
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
}

/// What an element's keyframes come to is its own, and is worked out again as what they asked changes, whether or not
/// the element's style does.
#[test]
fn keyframes_work_out_calls_for_each_element() {
    let mut d = Document::from_html(
        "keyframes.html",
        r##"<style>
@property --deep { syntax: "<number>"; inherits: false; initial-value: 0 }
@property --size { syntax: "<number>"; inherits: true; initial-value: 0 }
@function --half(--n) { result: calc(var(--n) / 2) }
@function --wide() { result: .1; @container (width > 100px) { result: .2 } }
@keyframes function { to { opacity: --half(.6) } }
@keyframes index { to { opacity: calc(sibling-index() / 10) } }
@keyframes parent { to { opacity: inherit(--deep) } }
@keyframes attribute { to { opacity: attr(data-o type(<number>), .9) } }
@keyframes container { to { opacity: --wide() } }
@keyframes condition { to { opacity: if(style(--on): .7; else: .8) } }
@keyframes chance { to { opacity: random(.1, .9) } }
@keyframes item { to { opacity: random-item(fixed .5, .1, .4, .6) } }
@keyframes custom { from, to { --size: --half(4) } }
@keyframes nothing { to { opacity: --missing() } }
#box { container-type: inline-size; width: 90px }
p, #box::before { animation: 1s linear 0s both paused; animation-delay: -1s; height: 4px }
#function { animation-name: function }
#index { animation-name: index }
#parent { animation-name: parent }
#attribute { animation-name: attribute }
#container { animation-name: container }
#condition { animation-name: condition }
.chance { animation-name: chance }
#item { animation-name: item }
#custom { animation-name: custom; width: calc(var(--size) * 1px) }
#nothing { animation-name: nothing }
#box::before { content: ""; display: block; animation-name: attribute }
</style>
<div id="box" data-o=".3"><p id="function"></p><p id="index"></p><p id="parent"></p><p id="attribute"></p><p id="container"></p
><p id="condition"></p><p id="c1" class="chance"></p><p id="c2" class="chance"></p><p id="item"></p><p id="custom"></p
><p id="nothing"></p></div>"##,
    );
    let opacity = |d: &Document, node: NodeId| -> Option<f32> {
        let list = &d.current().unwrap().display_list;
        let track = list.tracks.iter().find(|t| t.node == node)?;
        match track.at(list.time) {
            AnimatedValue::Opacity(o) => Some(o),
            v => panic!("{v:?}"),
        }
    };
    let of = |d: &Document, name: &str| opacity(d, id(d, name)).unwrap_or_else(|| panic!("{name} has no track"));
    let mut chances = None;
    // What each step changes, and what's then so of the five that ask about what's around them.
    for (n, expected) in [
        [0.2, 0.0, 0.9, 0.1, 0.8],
        // A sibling before it, a property its parent has to itself, an attribute, the container's size, its own style.
        [0.3, 0.0, 0.9, 0.1, 0.8],
        [0.3, 0.5, 0.9, 0.1, 0.8],
        [0.3, 0.5, 0.25, 0.1, 0.8],
        [0.3, 0.5, 0.25, 0.2, 0.8],
        [0.3, 0.5, 0.25, 0.2, 0.7],
        [0.2, 0.5, 0.25, 0.2, 0.7],
    ]
    .into_iter()
    .enumerate()
    {
        step(&mut d, |d| {
            let (a, parent) = (id(d, "attribute"), id(d, "box"));
            match n {
                1 => {
                    let first = id(d, "function");
                    d.insert_html(parent, Some(first), "<i id='i'></i>").unwrap();
                }
                2 => {
                    d.set_attr(parent, "style", Some("--deep: .5"));
                }
                3 => {
                    d.set_attr(a, "data-o", Some(".25"));
                }
                4 => {
                    d.set_attr(parent, "style", Some("--deep: .5; width: 120px"));
                }
                5 => {
                    let c = id(d, "condition");
                    d.set_attr(c, "style", Some("--on: 1"));
                }
                6 => d.remove(id(d, "i")).unwrap(),
                _ => {}
            }
        });
        let got = ["index", "parent", "attribute", "container", "condition"].map(|i| of(&d, i));
        assert!(
            got.iter().zip(expected).all(|(a, b)| (a - b).abs() < 1e-5),
            "{n}: {got:?}, not {expected:?}"
        );
        assert_eq!(of(&d, "function"), 0.3, "{n}");
        assert!((of(&d, "item") - 0.4).abs() < 1e-5, "{n}");
        assert_eq!(width(&d, "custom"), 2.0, "{n}");
        assert_eq!(opacity(&d, id(&d, "nothing")), None);
        let before = d.tree().generated(id(&d, "box"))[0].unwrap();
        assert_eq!(opacity(&d, before), Some(0.3), "{n}");
        let now = [of(&d, "c1"), of(&d, "c2")];
        assert!(
            now[0] != now[1] && now.iter().all(|o| (0.1..=0.9).contains(o)),
            "{now:?}"
        );
        assert_eq!(*chances.get_or_insert(now), now, "{n}");
    }
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
    let lints: Vec<_> = d.lints().iter().map(|d| d.code).collect();
    assert_eq!(lints, ["undefined-function"]);
}

/// A number that an attribute gave is known as one while it's animated or in transition, by the element and by what
/// inherits it, so that no URL is chosen by it on the way. (As web-platform-tests' `attr-security-animation` and
/// `-transition-*`.)
#[test]
fn an_attribute_in_motion_chooses_no_url() {
    let page = |css: &str| {
        let d = Document::from_html(
            "told.html",
            &format!(
                r##"<style>
@property --n {{ syntax: "<number>"; inherits: true; initial-value: 0 }}
@property --o {{ syntax: "<number>"; inherits: false; initial-value: 0 }}
#a, #b {{ height: 9px; background-image: if(style(--n > 1): url(a.png); style(--u: 5): url(a.png); else: none) }}
{css}
</style><div id="a" data-n="40"><div id="b"></div></div>"##
            ),
        );
        d
    };
    let drawn = |d: &Document| {
        ["a", "b"].map(|n| {
            d.current()
                .unwrap()
                .styles
                .get(id(d, n))
                .unwrap()
                .background_image
                .is_some()
        })
    };
    for (allowed, css) in [
        (
            false,
            "@keyframes k { from { --n: attr(data-n number) } to { --n: 100 } } #a { animation: k 10s linear }",
        ),
        (
            false,
            "@keyframes k { from { --n: 2 } to { --n: attr(data-n number) } } #a { animation: k 10s linear }",
        ),
        (
            false,
            "@keyframes k { from { --n: 2 } } #a { --n: attr(data-n number); animation: k 10s linear }",
        ),
        (
            false,
            "@keyframes k { to { --n: 2 } } #a { --n: attr(data-n number); animation: k 10s linear }",
        ),
        (
            false,
            "@keyframes k { from, to { --n: var(--o) } } #a { --o: attr(data-n number); animation: k 10s linear }",
        ),
        (
            false,
            "@keyframes k { from, to { --n: calc(var(--v) + 1) } } #a { --v: attr(data-n number); animation: k 10s linear }",
        ),
        (
            false,
            "@keyframes k { from, to { --u: if(style(--v: 40): 5; else: 6) } } #a { --v: attr(data-n number); animation: k 10s linear }",
        ),
        (
            true,
            "@keyframes k { from { --n: 2 } to { --n: 100 } } #a { animation: k 10s linear }",
        ),
        (
            true,
            "@keyframes k { from, to { --u: 5 } } #a { --o: attr(data-n number); animation: k 10s linear }",
        ),
    ] {
        let mut d = page(css);
        for t in 0..3 {
            step(&mut d, |d| d.set_time(f64::from(t) * 3.0 + 0.5));
            assert_eq!(drawn(&d), [allowed; 2], "{css} at {t}");
        }
    }
    // Into an attribute's value, out of one, and to one that comes to the same number.
    let still = "#a { transition: --n 10s linear } ";
    for (css, before, during, after) in [
        ("#a { --n: 5 } #a.go { --n: attr(data-n number) }", true, false, false),
        ("#a { --n: attr(data-n number) } #a.go { --n: 5 }", false, false, true),
        ("#a { --n: 40 } #a.go { --n: attr(data-n number) }", true, false, false),
        ("#a { --n: 5 } #a.go { --n: 40 }", true, true, true),
    ] {
        let mut d = page(&format!("{still}{css}"));
        step(&mut d, |d| d.set_time(0.5));
        assert_eq!(drawn(&d), [before; 2], "{css}, before");
        step(&mut d, |d| {
            let a = id(d, "a");
            d.set_class(a, "go", true);
        });
        assert_eq!(drawn(&d), [during; 2], "{css}, at its start");
        for (t, expected) in [(1.0, during), (6.0, during), (20.0, after), (21.0, after)] {
            step(&mut d, |d| d.set_time(t));
            assert_eq!(drawn(&d), [expected; 2], "{css} at {t}");
        }
    }
    // Turned around on the way, the attribute's part in where it is stays known.
    let mut d = page(&format!("{still}#a {{ --n: 5 }} #a.go {{ --n: attr(data-n number) }}"));
    step(&mut d, |d| d.set_time(0.5));
    for (t, go) in [(1.0, true), (4.0, false)] {
        step(&mut d, |d| {
            d.set_time(t);
            let a = id(d, "a");
            d.set_class(a, "go", go);
        });
        assert_eq!(drawn(&d), [false; 2], "at {t}");
    }
    step(&mut d, |d| d.set_time(30.0));
    assert_eq!(drawn(&d), [true; 2]);
}
