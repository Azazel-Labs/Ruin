use super::*;
use crate::dom::{SourceId, parse};
use crate::style::token::tokenize;

/// Which of the elements with an `id` the selector matches, in tree order, as `id`s joined by spaces.
fn matched(html: &str, css: &str, set: impl Fn(&mut Tree, &Atoms)) -> String {
    let mut atoms = Atoms::default();
    let mut m = parse(SourceId(0), html, &mut atoms);
    set(&mut m.tree, &atoms);
    let sel = parse_list(&tokenize(css), &mut atoms).unwrap().remove(0);
    let ma = MatchAtoms::new(&mut atoms);
    let id = atoms.get("id").unwrap();
    let t = &m.tree;
    t.descendants(t.root())
        .filter(|&n| crate::style::selector::matches(&sel, t, n, &ma))
        .filter_map(|n| Some(t.element(n)?.attr(id)?.value.to_string()))
        .collect::<Vec<_>>()
        .join(" ")
}

fn by_id(tree: &Tree, atoms: &Atoms, id: &str) -> NodeId {
    let a = atoms.get("id").unwrap();
    tree.descendants(tree.root())
        .find(|&n| tree.element(n).and_then(|e| e.attr(a)).is_some_and(|v| v.value == id))
        .unwrap()
}

fn set(tree: &mut Tree, n: NodeId, state: ElementState) {
    tree.get_mut(n).unwrap().state.set(state, true);
}

#[test]
fn empty_counts_elements_and_text_but_not_comments() {
    let html = r#"<div id="a"></div><div id="b"> </div><div id="c"><!-- x --></div><div id="d"><i></i></div>
        <p id="e">t</p><input id="f"><textarea id="g"></textarea><textarea id="h">x</textarea>"#;
    assert_eq!(matched(html, ":empty", |_, _| {}), "a c f g");
    assert_eq!(matched(html, "div:not(:empty)", |_, _| {}), "b d");
}

#[test]
fn links_scope_and_defined() {
    let html = r#"<a id="a" href="x">x</a><a id="b">y</a><div id="c"><my-widget id="d"></my-widget><span id="e"></span></div>"#;
    assert_eq!(matched(html, ":any-link", |_, _| {}), "a");
    assert_eq!(matched(html, ":link", |_, _| {}), "a");
    assert_eq!(matched(html, ":visited", |_, _| {}), "");
    assert_eq!(matched(html, "#c > :not(:defined)", |_, _| {}), "d");
    assert_eq!(matched(html, "span:defined", |_, _| {}), "e");
    // No `@scope`: the scoping root is the root element, as `:root` is, with a class's specificity.
    assert_eq!(
        matched("<html id=\"r\"><body id=\"b\"></body></html>", ":scope", |_, _| {}),
        "r"
    );
    assert_eq!(
        matched(
            "<html id=\"r\"><body id=\"b\"></body></html>",
            ":scope > body",
            |_, _| {}
        ),
        "b"
    );
    let mut atoms = Atoms::default();
    assert_eq!(
        parse_list(&tokenize(":scope"), &mut atoms).unwrap()[0].specificity,
        1 << 10
    );
}

#[test]
fn directions_inherit_from_the_nearest_ltr_or_rtl() {
    let html = r#"<div id="a"><p id="b" dir="RTL"><span id="c"></span><span id="d" dir="ltr"></span>
        <span id="e" dir="auto"></span><span id="f" dir="sideways"></span></p></div>"#;
    assert_eq!(matched(html, ":dir(rtl)", |_, _| {}), "b c e f");
    assert_eq!(matched(html, ":dir(ltr)", |_, _| {}), "a d");
    let mut atoms = Atoms::default();
    for bad in [":dir()", ":dir(auto)", ":dir(ltr rtl)", ":dir(\"rtl\")"] {
        assert!(parse_list(&tokenize(bad), &mut atoms).is_err(), "{bad}");
    }
    assert_eq!(
        parse_list(&tokenize("p:dir(rtl)"), &mut atoms).unwrap()[0].specificity,
        (1 << 10) | 1
    );
}

#[test]
fn required_optional_and_mutability_follow_what_applies() {
    let html = r#"<input id="a" required><input id="b"><input id="c" type="range" required>
        <input id="d" type="checkbox" required><select id="e" required></select><textarea id="f"></textarea>
        <input id="g" readonly><input id="h" disabled><input id="i" type="radio"><div id="j"></div>
        <input id="k" type="hidden" required>"#;
    assert_eq!(matched(html, ":required", |_, _| {}), "a d e");
    assert_eq!(matched(html, ":optional", |_, _| {}), "b f g h i");
    assert_eq!(matched(html, ":read-write", |_, _| {}), "a b f");
    assert_eq!(matched(html, "[id]:read-only", |_, _| {}), "c d e g h i j k");
}

#[test]
fn defaults_are_markup_checks_selections_and_first_submit_buttons() {
    let html = r#"<input id="a" type="checkbox" checked><input id="b" type="radio"><select><option id="c" selected>x</option>
        <option id="d">y</option></select><form><button id="e" type="button">no</button><div><button id="f">go</button></div>
        <button id="g" type="submit">too</button></form><button id="h">outside</button>"#;
    assert_eq!(matched(html, ":default", |_, _| {}), "a c f");
}

#[test]
fn validity_reads_the_documents_states_of_candidates() {
    let html = r#"<form id="form"><input id="a"><input id="b"><input id="c" disabled><input id="d" readonly>
        <input id="e" type="checkbox"><button id="f">go</button><button id="g" type="reset">r</button></form>
        <form id="ok"><input id="h"></form><div id="i"></div>"#;
    let invalid = |t: &mut Tree, a: &Atoms| {
        for id in ["b", "c", "d", "e"] {
            let n = by_id(t, a, id);
            set(t, n, ElementState::INVALID);
        }
        let e = by_id(t, a, "e");
        set(t, e, ElementState::USER_INTERACTED);
        let a = by_id(t, a, "a");
        set(t, a, ElementState::USER_INTERACTED);
    };
    assert_eq!(matched(html, ":valid", invalid), "a f ok h");
    assert_eq!(matched(html, ":invalid", invalid), "form b e");
    assert_eq!(matched(html, ":user-valid", invalid), "a");
    assert_eq!(matched(html, ":user-invalid", invalid), "e");
}

#[test]
fn ranges_need_limits_and_indeterminate_needs_a_check() {
    let html = r#"<input id="a" type="number" min="1"><input id="b" type="number"><input id="c" type="range">
        <input id="d" type="number" max="x"><input id="e" type="number" max="3" disabled>
        <input id="f" type="checkbox"><input id="g" type="radio"><div id="h"></div>"#;
    let states = |t: &mut Tree, a: &Atoms| {
        let n = by_id(t, a, "a");
        set(t, n, ElementState::OUT_OF_RANGE);
        for id in ["f", "g", "h"] {
            let n = by_id(t, a, id);
            set(t, n, ElementState::INDETERMINATE);
        }
        let h = by_id(t, a, "h");
        set(t, h, ElementState::TARGET);
    };
    assert_eq!(matched(html, ":in-range", states), "c");
    assert_eq!(matched(html, ":out-of-range", states), "a");
    assert_eq!(matched(html, ":indeterminate", states), "f g");
    assert_eq!(matched(html, ":target", states), "h");
}
