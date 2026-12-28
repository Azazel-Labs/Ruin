//! What's wrong with elements code made, and where it's said to be.

use super::*;
use crate::document::CodeSite;

fn at(line: u32, column: u32) -> CodeSite {
    CodeSite {
        file: "menu.luax".into(),
        line,
        column,
        function: None,
    }
}

/// What's wrong with the page and with a frame of it, a line each: the place, the code and the message.
fn told(doc: &mut Document) -> Vec<String> {
    let mut all = doc.diagnostics();
    all.extend(doc.frame(viewport()).diagnostics);
    all.iter()
        .map(|d| {
            let source = doc.sources().get(d.source);
            let (line, column) = source.line_col(d.span.start);
            format!("{}:{line}:{column} {}: {}", source.name, d.code, d.message)
        })
        .collect()
}

#[test]
fn what_code_makes_is_checked_as_markup_is() {
    let mut doc = Document::from_html("page.html", "<body></body>");
    let body = doc.body().unwrap();
    let attrs = [
        ("clas", "x"),
        ("role", "buton"),
        ("title", "a"),
        ("Title", "b"),
        ("data-mine", "1"),
        ("style", "colr: red"),
    ];
    let dvi = doc.create_element(body, None, "dvi", &attrs).unwrap();
    assert!(doc.set_site(dvi, at(12, 3)).changed());
    let input = doc
        .create_element(body, None, "input", &[("type", "txt"), ("inputmode", "number")])
        .unwrap();
    assert!(doc.set_site(input, at(13, 5)).changed());
    // Custom elements have attributes of their own.
    doc.create_element(body, None, "my-dial", &[("angle", "3")]).unwrap();
    assert_eq!(
        told(&mut doc),
        [
            "menu.luax:12:3 duplicate-attribute: `title` is given twice",
            "menu.luax:12:3 unknown-attribute: `clas` isn't an attribute Ruin knows on `<dvi>`",
            "menu.luax:12:3 unknown-element: `<dvi>` isn't an element Ruin knows",
            "menu.luax:12:3 unknown-role: `buton` isn't a role Ruin knows",
            "menu.luax:13:5 unknown-input-hint: `inputmode=\"number\"` isn't a value Ruin knows; the field's keyboard \
             follows its `type`",
            "menu.luax:13:5 unknown-input-type: `type=\"txt\"` isn't an input type; the input is a text field",
            "menu.luax:12:3 unknown-property: `colr` isn't a property Ruin knows",
        ]
    );
    assert_eq!(doc.attr(dvi, "title"), Some("a"));
    assert_eq!(doc.written_at(dvi).as_deref(), Some("menu.luax:12:3"));
    let text = doc.render_diagnostics(&doc.diagnostics());
    assert!(text.contains("did you mean `<div>`?"), "{text}");

    // Put right, or gone, it's no longer told.
    doc.set_attr(dvi, "clas", None);
    doc.set_attr(dvi, "role", Some("button"));
    doc.set_attr(dvi, "title", None);
    doc.set_attr(dvi, "style", None);
    doc.remove(input).unwrap();
    assert_eq!(
        told(&mut doc),
        ["menu.luax:12:3 unknown-element: `<dvi>` isn't an element Ruin knows"]
    );
    // It's told where it's made now, when that moves.
    doc.set_site(dvi, at(20, 1));
    assert_eq!(
        told(&mut doc),
        ["menu.luax:20:1 unknown-element: `<dvi>` isn't an element Ruin knows"]
    );
    doc.clear_site(dvi);
    assert_eq!(
        told(&mut doc),
        ["made by code:1:1 unknown-element: `<dvi>` isn't an element Ruin knows"]
    );
    assert_eq!(doc.written_at(dvi), None);
}

#[test]
fn an_attribute_code_sets_on_markup_is_told_at_the_markup() {
    let mut doc = Document::from_html("page.html", "<body>\n  <p id='p'>x</p></body>");
    let p = doc.element_by_id("p").unwrap();
    // Many that are put right don't pile up.
    for i in 0..1000 {
        doc.set_attr(p, &format!("x{i}"), Some("1"));
        doc.set_attr(p, &format!("x{i}"), None);
    }
    assert_eq!(told(&mut doc), [""; 0]);
    doc.set_attr(p, "titel", Some("a"));
    doc.set_attr(p, "titel", Some("b"));
    // Its site doesn't take the place of where it's written.
    doc.set_site(p, at(4, 4));
    assert_eq!(
        told(&mut doc),
        ["page.html:2:3 unknown-attribute: `titel` isn't an attribute Ruin knows on `<p>` (set by code)"]
    );
    assert_eq!(doc.written_at(p).as_deref(), Some("page.html:2:3"));
}

#[test]
fn the_same_thing_made_many_times_at_one_place_is_told_once() {
    let mut doc = Document::from_html("page.html", "<body></body>");
    let body = doc.body().unwrap();
    for _ in 0..200 {
        let n = doc.create_element(body, None, "p", &[("clas", "x")]).unwrap();
        doc.set_site(n, at(2, 2));
    }
    assert_eq!(told(&mut doc).len(), 1);
    // A copy is reported where its original is.
    let n = doc.create_element(body, None, "p", &[("style", "widht: 1px")]).unwrap();
    doc.set_site(n, at(3, 3));
    let copy = doc.insert_clone(body, None, n).unwrap();
    doc.remove(n).unwrap();
    assert_eq!(doc.written_at(copy).as_deref(), Some("menu.luax:3:3"));
    assert_eq!(
        told(&mut doc)[1],
        "menu.luax:3:3 unknown-property: `widht` isn't a property Ruin knows"
    );
}

/// `disabled` is fine on a button, and does nothing on a fieldset, which code is told as markup is.
#[test]
fn a_fieldset_that_code_disables_is_told() {
    let mut doc = Document::from_html("page.html", "<body></body>");
    let body = doc.body().unwrap();
    doc.create_element(body, None, "button", &[("disabled", "")]).unwrap();
    let fieldset = doc.create_element(body, None, "fieldset", &[("disabled", "")]).unwrap();
    assert!(doc.set_site(fieldset, at(3, 1)).changed());
    assert_eq!(
        told(&mut doc),
        ["menu.luax:3:1 unsupported-attribute: `disabled` on a `<fieldset>` doesn't disable what's in it"]
    );
    doc.set_attr(fieldset, "disabled", None);
    assert_eq!(told(&mut doc), [""; 0]);
}
