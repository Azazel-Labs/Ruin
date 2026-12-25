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
