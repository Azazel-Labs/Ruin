//! A `<style>` right inside a component's `<template>`, which styles that component alone.
use super::*;
use crate::NodeId;
use crate::bind::ComponentLibrary;
use crate::cook::{self, Cooked};
use std::sync::Arc;

fn all(doc: &Document, name: &str) -> Vec<NodeId> {
    let main = doc.element_by_id("main").unwrap();
    let named = |&n: &NodeId| doc.tag_name(n) == Some(name);
    doc.tree().descendants(main).filter(named).collect()
}

/// How wide each `name` in `main` is, and 0 for one with no box.
fn widths(doc: &mut Document, name: &str) -> Vec<f32> {
    doc.update(viewport());
    let nodes = all(doc, name);
    nodes
        .iter()
        .map(|&n| doc.element_rect(n).map_or(0.0, |r| r.w))
        .collect()
}

/// `body`, bound in a page that has `head`, whose components are in `file` when there is one.
fn page(head: &str, file: Option<&str>, body: &str) -> (Document, Bindings, Model) {
    let link = file.map_or("", |_| "<link rel='components' href='ui/parts.html'>");
    let mut doc = open(&format!(
        "{link}{head}<main id='main' style='width: 400px'>{body}</main>"
    ));
    if let Some(file) = file {
        doc.load_components("ui/parts.html", file);
    }
    let mut binds = Bindings::new();
    let model = Model::new(&binds);
    bind(&model, &mut binds, &mut doc);
    (doc, binds, model)
}

const PART: &str = "<template name='a-part'><style>\
    p { width: 50px } .x { width: 60px } a-part { display: block; width: 90px } b::before { content: 'four' }\
    </style><p class='x'>in</p><p>too</p><b></b><slot></slot></template>";

#[test]
fn styles_stay_in_their_component() {
    for in_a_file in [false, true] {
        let (head, file) = if in_a_file { ("", Some(PART)) } else { (PART, None) };
        let (mut doc, ..) = page(head, file, "<a-part><p>given</p><b></b></a-part><p class='x'>out</p>");
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        assert_eq!(widths(&mut doc, "p"), [60.0, 50.0, 90.0, 400.0], "file: {in_a_file}");
        assert_eq!(widths(&mut doc, "a-part"), [90.0]);
        let b = widths(&mut doc, "b");
        assert!(b[0] > 0.0 && b[1] == 0.0, "the page's own has nothing before it: {b:?}");
        assert!(
            all(&doc, "style").is_empty(),
            "the style isn't one of the component's elements"
        );
    }
}

#[test]
fn a_component_wins_inside_and_the_page_wins_on_its_element() {
    for in_a_file in [false, true] {
        let (head, file) = if in_a_file { ("", Some(PART)) } else { (PART, None) };
        for late in [false, true] {
            let style = "p { width: 70px } a-part { width: 80px }";
            let own = format!("<style>{style}</style>");
            let head = if late { head.to_owned() } else { format!("{own}{head}") };
            let (mut doc, ..) = page(&head, file, "<a-part><p>given</p></a-part><p>out</p>");
            if late {
                doc.set_stylesheet("page.css", style);
            }
            let about = format!("file: {in_a_file}, late: {late}");
            assert_eq!(widths(&mut doc, "p"), [60.0, 50.0, 70.0, 70.0], "{about}");
            assert_eq!(widths(&mut doc, "a-part"), [80.0], "{about}");
            // A more specific rule of the page's still reaches in, as it always has.
            doc.set_stylesheet("more.css", "a-part p.x { width: 75px }");
            assert_eq!(widths(&mut doc, "p"), [75.0, 50.0, 70.0, 70.0], "{about}");
        }
    }
}

#[test]
fn components_in_one_file_and_in_each_other_have_their_own() {
    let file = "<template name='in-side'><style>i { display: block; width: 10px }</style><i>a</i><slot></slot></template>\
        <template name='out-side'><style>i { display: block; width: 20px } in-side { display: block; width: 200px }</style>\
        <i>b</i><in-side><i>c</i></in-side></template>\
        <template name='no-style'><i>d</i></template>";
    let (mut doc, ..) = page(
        "<style>i { display: block }</style>",
        Some(file),
        "<out-side></out-side><no-style></no-style>",
    );
    assert_eq!(widths(&mut doc, "i"), [20.0, 10.0, 20.0, 400.0]);
    assert_eq!(widths(&mut doc, "in-side"), [200.0]);
}

#[test]
fn what_comes_later_is_styled_as_a_fresh_page_is() {
    let file = "<template name='a-row'><style media='(min-width: 1px)'>p { color: rgb(1, 2, 3); width: 50px } \
        p:nth-child(2) { width: 30px } .on { height: 9px } a-row { display: block }</style>\
        <p class:on='{{on}}'>{{name}}</p>{{if on}}<p>more</p>{{/if}}</template>";
    let mut doc = open(
        "<link rel='components' href='ui.html'><main id='main'>{{for n in names}}<a-row name='{{n}}' on='{{on}}'></a-row>{{/for}}</main>",
    );
    doc.load_components("ui.html", file);
    let mut binds = Bindings::new();
    let names = binds.var(vec!["a"]);
    let on = binds.var(false);
    let model = Model::new(&binds);
    model.list("names", &names);
    model.value("on", &on);
    bind(&model, &mut binds, &mut doc);
    assert_eq!(widths(&mut doc, "p"), [50.0]);
    let fresh = |names: &[&str], on: bool| {
        let row = |n: &&str| {
            let (style, more) = match on {
                true => ("class='on' ", "<p>more</p>"),
                false => ("", ""),
            };
            format!("<a-row><p {style}>{n}</p>{more}</a-row>")
        };
        let rows: String = names.iter().map(row).collect();
        format!(
            "<style>a-row p {{ color: rgb(1, 2, 3); width: 50px }} a-row p:nth-child(2) {{ width: 30px }} \
             a-row .on {{ height: 9px }} a-row {{ display: block }}</style><main id='main'>{rows}</main>"
        )
    };
    names.set(vec!["a", "b", "c"]);
    binds.flush(&mut doc);
    assert_fresh(&mut doc, &fresh(&["a", "b", "c"], false));
    on.set(true);
    binds.flush(&mut doc);
    assert_eq!(widths(&mut doc, "p"), [50.0, 30.0, 50.0, 30.0, 50.0, 30.0]);
    assert_fresh(&mut doc, &fresh(&["a", "b", "c"], true));
    names.set(vec!["c"]);
    on.set(false);
    binds.flush(&mut doc);
    assert_fresh(&mut doc, &fresh(&["c"], false));
}

#[test]
fn a_scope_without_a_start_is_the_components_element() {
    let part = "<template name='a-part'><style>@scope { :scope { display: block; width: 90px } > p { width: 40px } }\
        </style><p>in</p><div><p>deep</p></div></template>";
    let (mut doc, ..) = page(part, None, "<a-part></a-part><p>out</p>");
    assert_eq!(widths(&mut doc, "a-part"), [90.0]);
    assert_eq!(widths(&mut doc, "p"), [40.0, 90.0, 400.0]);
}

#[test]
fn a_style_in_the_wrong_place_says_where_it_goes() {
    let says = |html: &str| {
        let mut doc = open(html);
        let mut binds = Bindings::new();
        let root = doc.tree().root();
        let bound = Model::new(&binds).bind(&mut binds, &mut doc, root);
        let errors: Vec<_> = bound.errors.iter().map(|e| e.message.clone()).collect();
        errors.join("\n")
    };
    for inside in [
        "<div><style>p {}</style></div>",
        "{{if true}}<style>p {}</style>{{/if}}",
    ] {
        let errors = says(&format!("<template name='a-part'>{inside}</template><a-part></a-part>"));
        assert!(errors.contains("right inside the `<template>`"), "{inside}: {errors}");
    }
    let mut doc = open("<link rel='components' href='ui.html'>");
    doc.load_components(
        "ui.html",
        "<style>p { width: 1px }</style><template name='a-part'></template>",
    );
    let found = doc.diagnostics();
    assert!(found.iter().any(|d| d.code == "component-file"), "{found:?}");
}

#[test]
fn a_rule_for_the_page_in_a_components_style_is_told() {
    let part = "<template name='a-part'><style>:root { --a: 1px } body { margin: 0 } p { width: 1px } p, body { top: 0 }\
        </style><p>in</p></template>";
    for in_a_file in [false, true] {
        let (head, file) = if in_a_file { ("", Some(part)) } else { (part, None) };
        let (doc, ..) = page(head, file, "<a-part></a-part>");
        let found = doc.diagnostics();
        assert_eq!(
            found.iter().filter(|d| d.code == "component-style").count(),
            2,
            "{found:?}"
        );
        assert_eq!(found.len(), 2, "{found:?}");
    }
}

#[test]
fn a_frontend_shows_a_component_with_its_style() {
    let mut doc = open("<link rel='components' href='ui.html'><main id='main' style='width: 400px'></main>");
    doc.load_components("ui.html", PART);
    let mut library = ComponentLibrary::new(&doc, doc.tree().root()).unwrap();
    let main = doc.element_by_id("main").unwrap();
    let host = doc.create_element(main, None, "a-part", &[]).unwrap();
    doc.create_element(main, None, "p", &[]).unwrap();
    library.show(&mut doc, host, &[]).unwrap();
    assert_eq!(widths(&mut doc, "p"), [60.0, 50.0, 400.0]);
    assert_eq!(widths(&mut doc, "a-part"), [90.0]);
}

#[test]
fn a_components_style_is_cooked_and_imports() {
    let html = "<link rel='components' href='ui.html'><style>p { height: 5px }</style>\
        <main id='main' style='width: 400px'><a-part></a-part><p>out</p></main>";
    let file = "<template name='a-part'><style>@import 'more.css'; p { height: 9px }</style><p>in</p></template>";
    let css = "p { width: 50px } a-part { display: block; width: 90px }";
    let text = |href: &str| Ok::<_, String>(if href == "ui.html" { file } else { css }.to_owned());
    let baked = cook::page("p.html", html, text);
    let cooked = Arc::new(Cooked::read(baked.bytes).unwrap());
    for cooked in [None, Some(&cooked)] {
        let mut doc = match cooked {
            Some(cooked) => Document::from_cooked("p.html", html, Some(cooked)),
            None => Document::from_html("p.html", html),
        };
        doc.load_links_with(|href| text(href).map(|text| (href.to_owned(), text)));
        let mut binds = Bindings::new();
        bind(&Model::new(&binds), &mut binds, &mut doc);
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        assert_eq!(widths(&mut doc, "p"), [50.0, 400.0]);
        let p = all(&doc, "p");
        assert_eq!(
            p.iter().map(|&n| doc.element_rect(n).unwrap().h).collect::<Vec<_>>(),
            [9.0, 5.0]
        );
        if let Some(cooked) = cooked {
            let (used, parsed) = cooked.used();
            assert_eq!(used, parsed, "nothing is parsed again");
        }
        // What's read again is still the component's.
        doc.set_stylesheet("more.css", "p { width: 20px }");
        assert_eq!(widths(&mut doc, "p"), [20.0, 400.0]);
    }
}
