use super::*;
use crate::document::{EventKind, Invalid};
use crate::dom::NodeKind;
use crate::layout::Viewport;

const VP: Viewport = Viewport {
    width: 600.0,
    height: 400.0,
    auto_height: false,
};

fn open(body: &str) -> Document {
    let mut doc = Document::from_html("t.html", &format!("<!doctype html><body>{body}</body>"));
    let found: Vec<_> = doc.diagnostics().iter().map(|d| d.message.clone()).collect();
    assert!(found.is_empty(), "{found:?}");
    doc.update(VP);
    doc
}

fn id(doc: &Document, name: &str) -> NodeId {
    doc.element_by_id(name).unwrap_or_else(|| panic!("no #{name}"))
}

#[test]
fn a_reset_puts_back_what_the_page_says() {
    let mut doc = open(
        r#"<form id="form"><input id="t" value="a"><textarea id="a">start</textarea><input id="c" type="checkbox">
        <input id="r1" type="radio" name="r" checked><input id="r2" type="radio" name="r">
        <input id="s" type="range" value="30"><select id="o"><option>x</option><option selected>y</option><option>z</option></select>
        <select id="m" multiple><option selected>x</option><option>y</option></select>
        <input id="f" type="file"><input id="b" type="reset"></form><input id="out" value="a">"#,
    );
    let n = |name: &str| doc.element_by_id(name).unwrap();
    let [form, t, a, c, r1, r2, s, o, m, f, b, out] =
        ["form", "t", "a", "c", "r1", "r2", "s", "o", "m", "f", "b", "out"].map(n);
    for (n, v) in [(t, "b"), (a, "more"), (s, "70"), (o, "z"), (out, "b")] {
        assert!(doc.set_value(n, v).changed());
    }
    let y = doc.selected_option(o).unwrap();
    doc.set_checked(c, true);
    doc.set_checked(r2, true);
    let second = doc
        .tree()
        .children(m)
        .filter(|&n| doc.tag_name(n) == Some("option"))
        .nth(1)
        .unwrap();
    doc.select_option(second);
    doc.choose_files(User::FIRST, f, &["x.png"]);
    doc.report_validity(User::FIRST, form);
    // What's logged from here is the reset's.
    doc.update(VP);
    doc.activate(User::FIRST, b);
    let edited: Vec<NodeId> = (doc.events().iter())
        .filter(|e| e.kind == EventKind::Edited)
        .map(|e| e.node)
        .collect();
    assert_eq!(edited, [t, a, c, r1, s, o, m, f], "each that changed says so");
    let values = [t, a, s, o, out].map(|n| doc.value(n).unwrap().to_string());
    assert_eq!(values, ["a", "start", "30", "y", "b"], "but not what's outside it");
    assert_eq!(
        [c, r1, r2].map(|n| doc.checked(n)),
        [Some(false), Some(true), Some(false)]
    );
    assert_eq!(doc.selected_options(m).len(), 1);
    assert_ne!(doc.selected_option(o), Some(y));
    assert!(doc.files(f).is_empty());
    assert!(!doc.reset_form(User::FIRST, form).changed(), "nothing's left to change");
    // The text area's starting text is its value again.
    let text = doc
        .tree()
        .descendants(a)
        .find(|&n| matches!(&doc.tree().node(n).kind, NodeKind::Text(t) if &**t == "start"))
        .unwrap();
    doc.set_text(text, "again");
    doc.update(VP);
    assert_eq!(doc.value(a), Some("again"));
}

#[test]
fn why_a_value_is_invalid() {
    for (field, value, want) in [
        (r#"required"#, "", Some(Invalid::ValueMissing)),
        (r#"pattern="[a-z]+""#, "", None),
        (r#"pattern="[a-z]+""#, "ab1", Some(Invalid::PatternMismatch)),
        (r#"pattern="[a-z]+" type="search""#, "ab", None),
        (
            r#"type="email" pattern=".+@example\.com""#,
            "a@b.com",
            Some(Invalid::PatternMismatch),
        ),
        (
            r#"type="email" pattern=".+@example\.com""#,
            "a",
            Some(Invalid::TypeMismatch),
        ),
        (
            r#"type="email" multiple pattern=".+@example\.com""#,
            "a@example.com, b@example.com",
            None,
        ),
        (r#"type="number" max="5""#, "6", Some(Invalid::RangeOverflow)),
        (r#"type="number" min="5""#, "4", Some(Invalid::RangeUnderflow)),
        (r#"type="number""#, "4.5", Some(Invalid::StepMismatch)),
        (r#"type="number""#, "four", Some(Invalid::BadInput)),
        (r#"type="date""#, "2026-02-30", Some(Invalid::BadInput)),
        (r#"type="date" min="2026-01-01" max="2026-12-31""#, "2026-12-25", None),
        (
            r#"type="date" min="2026-01-01""#,
            "2025-12-25",
            Some(Invalid::RangeUnderflow),
        ),
        (r#"type="date" min="2026-01-01" step="7""#, "2026-01-08", None),
        (
            r#"type="date" min="2026-01-01" step="7""#,
            "2026-01-09",
            Some(Invalid::StepMismatch),
        ),
        (r#"type="week""#, "2026-W07", None),
        (r#"type="month" step="3""#, "2026-02", Some(Invalid::StepMismatch)),
        (
            r#"type="time" min="09:00" max="17:00""#,
            "18:00",
            Some(Invalid::RangeOverflow),
        ),
        (r#"type="time" min="22:00" max="06:00""#, "23:30", None),
        (r#"type="time" min="22:00" max="06:00""#, "05:00", None),
        (
            r#"type="time" min="22:00" max="06:00""#,
            "12:00",
            Some(Invalid::RangeUnderflow),
        ),
        (r#"type="time""#, "12:00:30", Some(Invalid::StepMismatch)),
        (r#"type="time" step="1""#, "12:00:30", None),
        (r#"type="datetime-local" step="900""#, "2026-12-25T09:45", None),
        (r#"readonly required"#, "", None),
    ] {
        let mut doc = open(&format!(r#"<input id="i" {field}>"#));
        let i = id(&doc, "i");
        doc.set_value(i, value);
        assert_eq!(doc.why_invalid(i), want, "{field} with {value:?}");
        assert_eq!(doc.is_valid(i), Some(want.is_none()));
    }
}

#[test]
fn an_app_says_what_else_is_wrong() {
    let mut doc = open(r#"<form id="f"><input id="a"><button id="b">Go</button></form>"#);
    let [f, a, b] = ["f", "a", "b"].map(|n| id(&doc, n));
    assert!(doc.set_custom_validity(a, "That name is taken").changed());
    assert_eq!(
        (doc.is_valid(f), doc.custom_validity(a)),
        (Some(false), "That name is taken")
    );
    assert!(!doc.report_validity(User::FIRST, f));
    assert_eq!(doc.focused(User::FIRST), Some(a));
    assert!(doc.set_custom_validity(a, "").changed());
    assert!(doc.report_validity(User::FIRST, f));
    assert!(doc.set_custom_validity(b, "Not yet").changed());
    assert_eq!(doc.is_valid(f), Some(false));
    assert!(doc.set_custom_validity(f, "a form can't be").failed());
}

#[test]
fn a_pattern_that_cant_be_checked_is_reported() {
    for (pattern, code) in [("[a", "invalid-pattern"), ("(?=a)a", "unsupported-pattern")] {
        let mut doc = Document::from_html("t.html", &format!(r#"<input id="i" pattern="{pattern}">"#));
        assert_eq!(doc.diagnostics().iter().map(|d| d.code).collect::<Vec<_>>(), [code]);
        let i = id(&doc, "i");
        doc.set_value(i, "anything");
        assert_eq!(doc.is_valid(i), Some(true));
    }
}

#[test]
fn a_disabled_fieldset_disables_what_is_in_it() {
    let page = r#"<style>input:disabled { width: 40px } fieldset:disabled { width: 200px }</style>
        <form id="form"><fieldset id="f"><legend><input id="l"></legend><legend><input id="l2"></legend>
        <input id="a" required><button id="b">Go</button></fieldset></form>"#;
    let mut doc = open(page);
    let [form, f, l, l2, a, b] = ["form", "f", "l", "l2", "a", "b"].map(|n| id(&doc, n));
    assert_eq!(doc.is_valid(form), Some(false));
    assert!(doc.focus(User::FIRST, Some(a), FocusFrom::Keyboard).changed());
    doc.set_attr(f, "disabled", Some(""));
    assert_eq!(doc.focused(User::FIRST), None);
    assert_eq!([l, l2, a, b].map(|n| doc.is_focusable(n)), [true, false, false, false]);
    assert_eq!(doc.is_valid(form), Some(true));
    doc.update(VP);
    let live = [l, l2, a, f].map(|n| doc.current().unwrap().layout.box_of(n).unwrap().rect.w);
    let fresh = doc.frame(VP);
    let widths = [l, l2, a, f].map(|n| fresh.layout.box_of(n).unwrap().rect.w);
    assert_eq!(widths[..3], [158.0, 48.0, 48.0]);
    assert_eq!(live, widths);
    doc.set_attr(f, "disabled", None);
    assert!(doc.is_focusable(a));
}

#[test]
fn a_control_belongs_to_the_form_its_attribute_names() {
    let css = "form:invalid { color: #ff0000 } :default { color: #0000ff }";
    let page = format!(
        r#"<style>{css}</style><form id="f"><input id="a" value="1"><button id="in" form="g">In</button></form>
        <form id="g" method="dialog"></form><input id="b" form="f" value="2" required><button id="out" form="f">Out</button>
        <input type="radio" name="r" id="x" form="f" checked><input type="radio" name="r" id="y" form="g">"#
    );
    let mut doc = Document::from_html("t.html", &page);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let [f, g, a, b, inner, out, x, y] =
        ["f", "g", "a", "b", "in", "out", "x", "y"].map(|id| doc.element_by_id(id).unwrap());
    let vp = Viewport {
        width: 400.0,
        height: 100.0,
        auto_height: false,
    };
    let check = |doc: &mut Document| {
        doc.update(vp);
        let fresh = doc.frame(vp);
        let live = doc.current().unwrap().clone();
        for n in [f, g, a, b, inner, out, x, y] {
            let color = |s: &crate::style::cascade::Styles| s.get(n).map(|s| s.color);
            let id = doc.tree.get(n).and_then(|_| doc.attr(n, "id"));
            assert_eq!(color(&live.styles), color(&fresh.styles), "{id:?}");
        }
        assert_eq!(doc.render(&live, 1.0).pixels, doc.render(&fresh, 1.0).pixels);
    };
    check(&mut doc);
    assert_eq!(doc.controls_of(f), [a, b, out, x]);
    assert_eq!(doc.controls_of(g), [inner, y]);
    let blue = |doc: &Document, n| {
        doc.current().unwrap().styles.get(n).unwrap().color
            == crate::style::values::Color {
                r: 0.0,
                g: 0.0,
                b: 1.0,
                a: 1.0,
            }
    };
    assert!(blue(&doc, inner) && blue(&doc, out));
    // Radio buttons of the same name in different forms are apart.
    doc.set_checked(y, true);
    assert_eq!(doc.checked(x), Some(true));
    // A field elsewhere makes its form invalid, and is put back with it.
    doc.set_value(b, "");
    check(&mut doc);
    assert_eq!(doc.is_valid(f), Some(false));
    assert_eq!(doc.is_valid(g), Some(true));
    assert!(doc.reset_form(User::FIRST, f).changed());
    assert_eq!(doc.value(b), Some("2"));
    check(&mut doc);
    // It follows the attribute, the form's `id` and the form.
    doc.set_attr(out, "form", Some("g"));
    check(&mut doc);
    assert_eq!(doc.controls_of(g), [inner, out, y]);
    assert!(!blue(&doc, out), "`g` has a first button");
    doc.set_attr(f, "id", Some("h"));
    check(&mut doc);
    assert_eq!(doc.controls_of(f), [a]);
    doc.set_attr(b, "form", None);
    assert_eq!(doc.form_of(b), None);
    doc.remove(g).unwrap();
    check(&mut doc);
    assert_eq!(doc.form_of(inner), None, "it names one that's gone");
}
