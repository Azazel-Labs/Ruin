//! A front end's page is matched with the one it built before, and only what differs changes.

use super::*;
use crate::Change;
use crate::document::reconcile::{Element, Reconciler};

/// A page as a front end says it: elements with a key or none, and texts.
#[derive(Clone, Debug)]
enum Say {
    Text(String),
    El(&'static str, Option<u64>, Vec<(&'static str, String)>, Vec<Say>),
}

fn say(r: &mut Reconciler, doc: &mut Document, page: &[Say]) {
    for s in page {
        match s {
            Say::Text(t) => {
                r.text(doc, t).unwrap();
            }
            Say::El(tag, key, attrs, inside) => {
                let attrs: Vec<(&str, &str)> = attrs.iter().map(|(n, v)| (*n, v.as_str())).collect();
                let mut e = Element::new(tag).attrs(&attrs);
                if let Some(k) = key {
                    e = e.key(*k);
                }
                r.open(doc, &e).unwrap();
                say(r, doc, inside);
                r.close(doc);
            }
        }
    }
}

fn build(r: &mut Reconciler, doc: &mut Document, page: &[Say]) -> Change {
    r.begin(doc).unwrap();
    say(r, doc, page);
    r.end(doc)
}

/// What's in `node`, as markup with its attributes in order of name.
fn html(doc: &Document, node: NodeId) -> String {
    let mut out = String::new();
    for c in doc.tree().children(node) {
        match &doc.tree().node(c).kind {
            NodeKind::Text(t) => out.push_str(&format!("{:?}", t.as_str())),
            NodeKind::Element(e) => {
                let mut attrs: Vec<String> = e
                    .attrs
                    .iter()
                    .map(|a| format!(" {}={:?}", doc.atoms().name(a.name), a.value.as_str()))
                    .collect();
                attrs.sort();
                let tag = doc.atoms().name(e.tag);
                out.push_str(&format!("<{tag}{}>{}</{tag}>", attrs.concat(), html(doc, c)));
            }
            _ => {}
        }
    }
    out
}

fn page() -> (Document, NodeId, Reconciler) {
    let css =
        "<style>.a { color: red } .b { width: 50px; background: teal } li:nth-child(2) { font-weight: bold }</style>";
    let doc = Document::from_html("p.html", &format!("{css}<body><main id=\"main\"></main></body>"));
    let main = doc.element_by_id("main").unwrap();
    (doc, main, Reconciler::new(main))
}

/// The numbers a test's pages are made of: the same each run.
struct Numbers(u64);

impl Numbers {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(0x5851_f42d_4c95_7f2d)
            .wrapping_add(0x1405_7b7e_f767_814f);
        (self.0 >> 33) % n
    }

    fn page(&mut self, depth: u32) -> Vec<Say> {
        let mut keys: Vec<u64> = (0..8).collect();
        (0..self.below(6))
            .map(|_| match self.below(5) {
                0 => Say::Text(["one", "two words", ""][self.below(3) as usize].into()),
                kind => {
                    let key = (kind > 2).then(|| keys.remove(self.below(keys.len() as u64) as usize));
                    let mut attrs = Vec::new();
                    for (name, values) in [
                        ("class", ["a", "b"]),
                        ("title", ["x", "y"]),
                        ("style", ["", "height: 9px"]),
                    ] {
                        if self.below(3) == 0 {
                            attrs.push((name, values[self.below(2) as usize].to_owned()));
                        }
                    }
                    let inside = if depth < 3 { self.page(depth + 1) } else { Vec::new() };
                    Say::El(["div", "li", "span"][self.below(3) as usize], key, attrs, inside)
                }
            })
            .collect()
    }
}

#[test]
fn each_build_is_what_a_fresh_page_has_and_is_drawn_so() {
    let (mut doc, main, mut r) = page();
    let mut n = Numbers(7);
    doc.update(viewport());
    for i in 0..150 {
        let p = n.page(0);
        build(&mut r, &mut doc, &p);
        let (mut fresh, m, mut fr) = page();
        build(&mut fr, &mut fresh, &p);
        assert_eq!(html(&doc, main), html(&fresh, m), "build {i}");
        doc.update(viewport());
        let (live, fresh) = (doc.current().unwrap().clone(), fresh.frame(viewport()));
        assert_eq!(live.display_list, fresh.display_list, "build {i}");
        assert_eq!(
            doc.render(&live, 1.0).pixels,
            doc.render(&fresh, 1.0).pixels,
            "build {i} is drawn as a fresh page"
        );
        // The same again changes nothing.
        assert_eq!(build(&mut r, &mut doc, &p), Change::Unchanged, "build {i}");
        assert_eq!(doc.update(viewport()), Damage::None, "build {i}");
        assert!(r.diagnostics().is_empty());
    }
}

fn item(key: u64, text: &str) -> Say {
    Say::El("li", Some(key), vec![], vec![Say::Text(text.into())])
}

#[test]
fn an_element_with_a_key_is_the_same_node_wherever_it_goes() {
    let (mut doc, main, mut r) = page();
    let nodes = |doc: &Document| doc.tree().children(main).collect::<Vec<_>>();
    build(&mut r, &mut doc, &[item(1, "one"), item(2, "two"), item(3, "three")]);
    let was = nodes(&doc);
    doc.set_state(was[1], ElementState::HOVER, true);
    build(
        &mut r,
        &mut doc,
        &[item(3, "three"), item(4, "four"), item(2, "2"), item(1, "one")],
    );
    let is = nodes(&doc);
    assert_eq!([is[0], is[2], is[3]], [was[2], was[1], was[0]]);
    assert!(doc.tree().node(is[2]).state.contains(ElementState::HOVER));
    assert_eq!(html(&doc, is[2]), "\"2\"");
}

#[test]
fn what_the_app_does_to_the_page_stays_until_the_front_end_says_otherwise() {
    let (mut doc, main, mut r) = page();
    let el = |class: &str| Say::El("div", None, vec![("class", class.to_owned())], vec![]);
    build(&mut r, &mut doc, &[el("a"), el("b")]);
    let first = doc.tree().children(main).next().unwrap();
    doc.set_attr(first, "title", Some("mine"));
    doc.set_attr(first, "class", Some("mine"));
    let own = doc.create_element(main, Some(first), "p", &[]).unwrap();
    assert_eq!(build(&mut r, &mut doc, &[el("a"), el("b")]), Change::Unchanged);
    let first_html = r#"<p></p><div class="mine" title="mine"></div><div class="b"></div>"#;
    assert_eq!(html(&doc, main), first_html);
    assert_eq!(build(&mut r, &mut doc, &[el("b"), el("b")]), Change::Changed);
    assert_eq!(doc.attr(first, "class"), Some("b"));
    // What it takes away is made again.
    doc.remove(first).unwrap();
    assert_eq!(build(&mut r, &mut doc, &[el("b"), el("b")]), Change::Changed);
    let divs = r#"<div class="b"></div>"#.repeat(2);
    assert_eq!(html(&doc, main).replace("<p></p>", ""), divs);
    assert!(doc.tree().get(own).is_some());
    assert_eq!(build(&mut r, &mut doc, &[el("b"), el("b")]), Change::Unchanged);
    r.clear(&mut doc);
    assert_eq!(html(&doc, main), "<p></p>");
}

#[test]
fn a_text_the_app_sets_stays_until_the_front_end_says_another() {
    let (mut doc, main, mut r) = page();
    let text = |t: &str| [Say::Text(t.into())];
    build(&mut r, &mut doc, &text("one"));
    let node = doc.tree().children(main).next().unwrap();
    assert!(doc.set_text(node, "the app's").changed());
    assert_eq!(build(&mut r, &mut doc, &text("one")), Change::Unchanged);
    assert_eq!(html(&doc, main), "\"the app's\"");
    assert_eq!(build(&mut r, &mut doc, &text("two")), Change::Changed);
    assert_eq!(html(&doc, main), "\"two\"");
}

#[test]
fn a_node_the_app_moves_away_is_the_apps() {
    let (mut doc, main, mut r) = page();
    let body = doc.body().unwrap();
    build(&mut r, &mut doc, &[item(1, "one"), item(2, "two")]);
    let nodes: Vec<_> = doc.tree().children(main).collect();
    doc.move_node(nodes[0], body, None).unwrap();
    doc.move_node(nodes[1], body, None).unwrap();
    // One that's still said is made again, and one that isn't is left where the app put it.
    assert_eq!(build(&mut r, &mut doc, &[item(1, "one")]), Change::Changed);
    assert_eq!(html(&doc, main), r#"<li>"one"</li>"#);
    assert!(
        nodes
            .iter()
            .all(|&n| doc.tree().get(n).is_some_and(|n| n.parent() == Some(body)))
    );
    assert_eq!(build(&mut r, &mut doc, &[item(1, "one")]), Change::Unchanged);
}

#[test]
fn a_build_given_up_on_leaves_the_rest_as_it_was() {
    let (mut doc, main, mut r) = page();
    let list = |items: &[Say]| vec![Say::El("ul", None, vec![], items.to_vec()), Say::Text("after".into())];
    let all = list(&[item(1, "one"), item(2, "two"), item(3, "three")]);
    build(&mut r, &mut doc, &all);
    // The author's code fails in the list's second item.
    r.begin(&mut doc).unwrap();
    r.open(&mut doc, &Element::new("ul")).unwrap();
    r.open(&mut doc, &Element::new("li").key(5u64)).unwrap();
    r.text(&mut doc, "new").unwrap();
    r.close(&mut doc);
    r.open(&mut doc, &Element::new("li").key(3u64)).unwrap();
    assert_eq!(r.cancel(&mut doc), Change::Changed);
    assert_eq!(
        html(&doc, main),
        r#"<ul><li>"new"</li><li>"one"</li><li>"two"</li><li>"three"</li></ul>"after""#
    );
    assert_eq!(r.cancel(&mut doc), Change::Unchanged);
    // One that's never ended is given up on by the next.
    r.begin(&mut doc).unwrap();
    r.open(&mut doc, &Element::new("ul")).unwrap();
    assert_eq!(build(&mut r, &mut doc, &all), Change::Changed);
    assert_eq!(
        html(&doc, main),
        r#"<ul><li>"one"</li><li>"two"</li><li>"three"</li></ul>"after""#
    );
    assert_eq!(build(&mut r, &mut doc, &all), Change::Unchanged);
}

#[test]
fn what_is_wrong_is_told_at_the_authors_line() {
    let (mut doc, _, mut r) = page();
    let file = "return <ul>\n  <li key={1} clas=\"a\">\n  <li key={1} style=\"colr: red\">\n</ul>\n";
    doc.set_source_text("menu.luax", file);
    let build = |r: &mut Reconciler, doc: &mut Document| {
        r.begin(doc).unwrap();
        r.open(doc, &Element::new("ul").at("menu.luax", 1, 8)).unwrap();
        r.open(
            doc,
            &Element::new("li")
                .key("1")
                .attrs(&[("clas", "a")])
                .at("menu.luax", 2, 3),
        )
        .unwrap();
        r.close(doc);
        r.open(
            doc,
            &Element::new("li")
                .key("1")
                .attrs(&[("style", "colr: red")])
                .at("menu.luax", 3, 3),
        )
        .unwrap();
        r.close(doc);
        r.close(doc);
        r.end(doc)
    };
    assert_eq!(build(&mut r, &mut doc), Change::Changed);
    assert_eq!(build(&mut r, &mut doc), Change::Unchanged);
    let mut all = doc.diagnostics();
    all.extend(doc.frame(viewport()).diagnostics);
    all.extend_from_slice(r.diagnostics());
    assert_eq!(
        doc.render_diagnostics(&all),
        r#"menu.luax:2:3: warning[unknown-attribute]: `clas` isn't an attribute Ruin knows on `<li>`
  2 |   <li key={1} clas="a">
    |   ^^^
  help: did you mean `class`?
menu.luax:3:3: error[unknown-property]: `colr` isn't a property Ruin knows
  3 |   <li key={1} style="colr: red">
    |   ^^^
  help: did you mean `color`?
menu.luax:3:3: warning[duplicate-key]: two `<li>` in one parent have the key "1"
  3 |   <li key={1} style="colr: red">
    |   ^^^
  help: give each a key of its own: with the same one, either may be taken for the other
"#
    );
    // The file is changed, and what's placed in it shows its lines as they are now.
    doc.set_source_text("menu.luax", "\n<li clas=\"b\">");
    assert!(
        doc.render_diagnostics(&doc.diagnostics())
            .contains("2 | <li clas=\"b\">\n")
    );
}

#[test]
fn opens_and_closes_that_dont_pair_up_are_told() {
    let (mut doc, main, mut r) = page();
    assert_eq!(r.open(&mut doc, &Element::new("p")), Err(EditError::Stale));
    r.close(&mut doc);
    assert_eq!(r.end(&mut doc), Change::Unchanged);
    r.begin(&mut doc).unwrap();
    r.close(&mut doc);
    r.open(&mut doc, &Element::new("p").at("a.lua", 4, 0)).unwrap();
    assert_eq!(r.end(&mut doc), Change::Changed);
    let codes: Vec<_> = r.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["close-without-open", "unclosed-element"]);
    assert!(
        doc.render_diagnostics(r.diagnostics())
            .contains("a.lua:4:1: warning[unclosed-element]")
    );
    // What's open is removed by the app, and then the root.
    r.begin(&mut doc).unwrap();
    let p = r.open(&mut doc, &Element::new("p")).unwrap();
    doc.remove(p).unwrap();
    assert_eq!(r.text(&mut doc, "lost"), Err(EditError::Stale));
    r.close(&mut doc);
    r.end(&mut doc);
    doc.remove(main).unwrap();
    assert_eq!(r.begin(&mut doc), Err(EditError::Stale));
}

#[test]
fn one_can_build_after_what_others_made() {
    let (mut doc, main, mut app) = page();
    let p = |key, text: &str| Say::El("p", Some(key), vec![], vec![Say::Text(text.into())]);
    let mut first = Reconciler::at_end(main);
    let mut second = Reconciler::at_end(main);
    build(&mut app, &mut doc, &[p(1, "app")]);
    build(&mut first, &mut doc, &[p(1, "dialog")]);
    build(&mut second, &mut doc, &[p(1, "menu")]);
    assert_eq!(html(&doc, main), r#"<p>"app"</p><p>"dialog"</p><p>"menu"</p>"#);
    assert_eq!(build(&mut first, &mut doc, &[p(1, "dialog")]), Change::Unchanged);
    // Each keeps its place as it grows and shrinks.
    build(&mut app, &mut doc, &[p(1, "app"), p(2, "more")]);
    build(&mut first, &mut doc, &[p(2, "before"), p(1, "dialog")]);
    assert_eq!(
        html(&doc, main),
        r#"<p>"app"</p><p>"more"</p><p>"before"</p><p>"dialog"</p><p>"menu"</p>"#
    );
    build(&mut first, &mut doc, &[]);
    assert_eq!(html(&doc, main), r#"<p>"app"</p><p>"more"</p><p>"menu"</p>"#);
    build(&mut first, &mut doc, &[p(1, "again")]);
    assert_eq!(
        html(&doc, main),
        r#"<p>"app"</p><p>"more"</p><p>"menu"</p><p>"again"</p>"#
    );
}

#[test]
fn what_others_made_deep_in_a_page_stays_there() {
    let (mut doc, main, mut app) = page();
    let shelf = |class: &str| {
        let inside = vec![Say::Text("shelf".into())];
        Say::El("div", Some(1), vec![("class", class.into())], inside)
    };
    build(&mut app, &mut doc, &[shelf("a")]);
    let div = doc.tree().node(main).first_child().unwrap();
    let mut guest = Reconciler::at_end(div);
    build(&mut guest, &mut doc, &[Say::El("b", None, vec![], vec![])]);
    build(&mut app, &mut doc, &[shelf("b")]);
    assert_eq!(html(&doc, main), r#"<div class="b">"shelf"<b></b></div>"#);
    // It goes with the element that it's in.
    build(&mut app, &mut doc, &[]);
    assert_eq!(guest.begin(&mut doc), Err(EditError::Stale));
}
