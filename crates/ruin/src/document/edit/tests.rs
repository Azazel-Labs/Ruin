
use super::*;
use crate::document::{Damage, ElementState, User, Viewport};

fn viewport() -> Viewport {
    Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: true,
    }
}

const STYLE: &str = "<style>body { margin: 0; font-size: 14px } .list { padding: 4px; border: 1px solid #ccc } \
        .list:hover { background: #eef } li { padding: 2px; border-bottom: 1px solid #ddd } li:hover { color: red } \
        li:first-child { font-weight: bold } li + li { margin-top: 1px }</style>";

fn page(lists: &[&[&str]]) -> String {
    let mut html = format!("<html><head>{STYLE}</head><body>");
    for (i, list) in lists.iter().enumerate() {
        html.push_str(&format!(r#"<ul class="list" id="l{i}">"#));
        for row in *list {
            html.push_str(&format!(r#"<li id="{row}">{row}</li>"#));
        }
        html.push_str("</ul>");
    }
    html.push_str("</body></html>");
    html
}

/// Updates `doc` and checks its frame against a fresh document read from `lists`' markup.
fn matches(doc: &mut Document, lists: &[&[&str]]) -> Damage {
    let damage = doc.update(viewport());
    let live = doc.current().unwrap().display_list.clone();
    let fresh = Document::from_html("fresh.html", &page(lists))
        .frame(viewport())
        .display_list;
    assert_eq!(live, fresh, "{lists:?}");
    damage
}

fn id(doc: &Document, id: &str) -> NodeId {
    doc.element_by_id(id).unwrap()
}

#[test]
fn built_nodes_draw_as_the_markup_they_stand_for() {
    let mut doc = Document::from_html("edit.html", &page(&[&["a", "b"], &[]]));
    matches(&mut doc, &[&["a", "b"], &[]]);
    let (l0, l1) = (id(&doc, "l0"), id(&doc, "l1"));
    // An element with its text, at the end; one before a child; a name written in capitals.
    let c = doc.create_element(l0, None, "li", &[("id", "c")]).unwrap();
    let text = doc.create_text(c, None, "c").unwrap();
    // The list's new item is drawn into it with the list, not the page built again.
    assert!(matches!(matches(&mut doc, &[&["a", "b", "c"], &[]]), Damage::Splice(_)));
    assert_eq!(id(&doc, "c"), c);
    let b = id(&doc, "b");
    let x = doc.create_element(l0, Some(b), "LI", &[("ID", "x")]).unwrap();
    doc.create_text(x, None, "x").unwrap();
    let y = doc.create_element(l1, None, "li", &[("id", "y")]).unwrap();
    doc.create_text(y, None, "y").unwrap();
    matches(&mut doc, &[&["a", "x", "b", "c"], &["y"]]);
    // The text node takes new text as markup's would.
    doc.set_text(text, "x");
    doc.update(viewport());
    doc.set_text(text, "c");
    matches(&mut doc, &[&["a", "x", "b", "c"], &["y"]]);
    // Refused as markup's edits are.
    assert_eq!(doc.create_element(text, None, "b", &[]), Err(EditError::NotAParent));
    assert_eq!(doc.create_text(l1, Some(b), "z"), Err(EditError::NotAChild));
    // An input made here is a field.
    let field = doc.create_element(l1, None, "input", &[("value", "hi")]).unwrap();
    doc.update(viewport());
    assert_eq!(doc.value(field), Some("hi"));
}

#[test]
fn edits_draw_as_the_markup_they_make() {
    let mut doc = Document::from_html("edit.html", &page(&[&["a", "b"], &[]]));
    matches(&mut doc, &[&["a", "b"], &[]]);
    let (l0, l1) = (id(&doc, "l0"), id(&doc, "l1"));
    // At the end, then before a child, several at once.
    let made = doc.insert_html(l0, None, r#"<li id="c">c</li>"#).unwrap();
    assert_eq!(made, vec![id(&doc, "c")]);
    // The list's new item is drawn into it with the list, not the page built again.
    assert!(matches!(matches(&mut doc, &[&["a", "b", "c"], &[]]), Damage::Splice(_)));
    let b = id(&doc, "b");
    let made = doc
        .insert_html(l0, Some(b), r#"<li id="x">x</li><li id="y">y</li>"#)
        .unwrap();
    assert_eq!(made.len(), 2);
    matches(&mut doc, &[&["a", "x", "y", "b", "c"], &[]]);
    // A copy, a move to the other list and back to the front, then removals.
    let c = id(&doc, "c");
    let copy = doc.insert_clone(l1, None, c).unwrap();
    matches(&mut doc, &[&["a", "x", "y", "b", "c"], &["c"]]);
    assert!(doc.remove(copy).is_ok());
    doc.move_node(b, l1, None).unwrap();
    matches(&mut doc, &[&["a", "x", "y", "c"], &["b"]]);
    let a = id(&doc, "a");
    doc.move_node(c, l0, Some(a)).unwrap();
    matches(&mut doc, &[&["c", "a", "x", "y"], &["b"]]);
    doc.remove(id(&doc, "x")).unwrap();
    doc.remove(id(&doc, "y")).unwrap();
    matches(&mut doc, &[&["c", "a"], &["b"]]);
    // Updates in place still work after.
    let text = doc.tree().children(a).next().unwrap();
    doc.set_text(text, "z");
    doc.set_attr(a, "id", Some("z"));
    let damage = matches(&mut doc, &[&["c", "z"], &["b"]]);
    assert!(matches!(damage, Damage::Paint(_)), "{damage:?}");
}

#[test]
fn templates_copy_in_without_parsing() {
    let mut doc = Document::from_html("edit.html", &page(&[&["a"], &[]]));
    matches(&mut doc, &[&["a"], &[]]);
    let t = doc
        .template(
            "
  <li id=\"t\">t</li>
",
        )
        .unwrap();
    // Kept out of the page: not drawn, not found.
    assert_eq!(doc.element_by_id("t"), None);
    assert!(matches!(matches(&mut doc, &[&["a"], &[]]), Damage::None));
    let (l0, l1) = (id(&doc, "l0"), id(&doc, "l1"));
    let first = doc.insert_template(l0, None, &t).unwrap();
    doc.insert_template(l1, None, &t).unwrap();
    doc.insert_template(l0, Some(id(&doc, "a")), &t).unwrap();
    assert_ne!(first, t.node());
    matches(&mut doc, &[&["t", "a", "t"], &["t"]]);
    // Copies stay when it's dropped, and edits to a copy are that copy's.
    doc.drop_template(t);
    assert!(doc.tree().get(t.node()).is_none());
    assert_eq!(doc.insert_template(l1, None, &t), Err(EditError::Stale));
    let text = doc.tree().children(first).next().unwrap();
    doc.set_text(text, "u");
    doc.set_attr(first, "id", Some("u"));
    matches(&mut doc, &[&["t", "a", "u"], &["t"]]);
    // One element, or it's refused.
    assert_eq!(doc.template("<li>a</li><li>b</li>"), Err(EditError::NotOneElement));
    assert_eq!(doc.template("text"), Err(EditError::NotOneElement));
    assert_eq!(doc.template(""), Err(EditError::NotOneElement));
    let live = doc.tree().len();
    doc.template("<p>x</p> y").unwrap_err();
    assert_eq!(doc.tree().len(), live, "a refused template leaves nothing behind");
}

#[test]
fn edits_are_spliced_into_the_layout() {
    // Without a selector that tests a child's place among its siblings, and with one.
    let plain = "<style>body { margin: 0 } li { padding: 2px; border-bottom: 1px solid #ddd }             .list > li { color: blue }</style>";
    for style in [plain, STYLE] {
        let page = |lists: &[&[&str]]| page(lists).replacen(STYLE, style, 1);
        let check = |doc: &mut Document, lists: &[&[&str]]| {
            let builds = doc.layouter.builds();
            doc.update(viewport());
            let live = doc.current().unwrap().display_list.clone();
            let fresh = Document::from_html("fresh.html", &page(lists))
                .frame(viewport())
                .display_list;
            assert_eq!(live, fresh, "{style} {lists:?}");
            assert_eq!(doc.layouter.builds(), builds, "built again: {style} {lists:?}");
        };
        let mut doc = Document::from_html("edit.html", &page(&[&["a", "b", "c"], &[]]));
        doc.update(viewport());
        let (l0, l1) = (id(&doc, "l0"), id(&doc, "l1"));
        // A feed: the newest at the top, the oldest let go of, the new row's text set before the update.
        let a = id(&doc, "a");
        doc.remove(id(&doc, "c")).unwrap();
        let row = doc.insert_clone(l0, Some(a), a).unwrap();
        doc.set_attr(row, "id", Some("n"));
        let text = doc.tree().children(row).next().unwrap();
        doc.set_text(text, "n");
        check(&mut doc, &[&["n", "a", "b"], &[]]);
        // Several at once, a move to the other list, and a removal in the same update.
        doc.insert_html(l0, None, r#"<li id="x">x</li><li id="y">y</li>"#)
            .unwrap();
        doc.move_node(a, l1, None).unwrap();
        doc.remove(id(&doc, "b")).unwrap();
        check(&mut doc, &[&["n", "x", "y"], &["a"]]);
        // Into what was just added, and out of the lists altogether.
        let y = id(&doc, "y");
        doc.remove(y).unwrap();
        let made = doc.insert_html(l1, Some(a), r#"<li id="z">z</li>"#).unwrap();
        doc.move_node(made[0], l0, None).unwrap();
        check(&mut doc, &[&["n", "x", "z"], &["a"]]);
    }
}

#[test]
fn a_feed_keeps_its_layout_tree() {
    let feed = |first: usize| {
        let mut html = String::from(
            "<style>body { margin: 0 } .list { height: 120px; overflow-y: scroll }                  .row { display: flex; justify-content: space-between; padding: 2px 6px }                  .v { color: #888 }</style><body><div class=\"list\" id=\"list\">",
        );
        for k in (first..first + 8).rev() {
            html.push_str(&format!(
                r#"<div class="row"><span>Row {k}</span><span class="v">{}</span></div>"#,
                k * 7
            ));
        }
        html.push_str("</div></body>");
        html
    };
    let mut doc = Document::from_html("feed.html", &feed(0));
    doc.update(viewport());
    let builds = doc.layouter.builds();
    let list = id(&doc, "list");
    for i in 1..40 {
        let tree = doc.tree();
        let (first, last) = (
            tree.node(list).first_child().unwrap(),
            tree.node(list).last_child().unwrap(),
        );
        doc.remove(last).unwrap();
        let row = doc.insert_clone(list, Some(first), first).unwrap();
        let spans: Vec<NodeId> = doc.tree().children(row).collect();
        let k = i + 7;
        for (span, text) in spans.into_iter().zip([format!("Row {k}"), format!("{}", k * 7)]) {
            let t = doc.tree().node(span).first_child().unwrap();
            doc.set_text(t, &text);
        }
        doc.update(viewport());
        let fresh = Document::from_html("fresh.html", &feed(i))
            .frame(viewport())
            .display_list;
        assert_eq!(doc.current().unwrap().display_list, fresh, "frame {i}");
    }
    // Built again only to let go of the boxes the removed rows left behind.
    let rebuilt = doc.layouter.builds() - builds;
    assert!((1..=8).contains(&rebuilt), "{rebuilt}");
}

#[test]
fn inline_edits_build_the_layout_again() {
    let mut doc = Document::from_html("edit.html", r#"<body><p id="p">one <b id="b">two</b></p></body>"#);
    doc.update(viewport());
    let builds = doc.layouter.builds();
    let p = id(&doc, "p");
    doc.insert_html(p, None, " <b>three</b>").unwrap();
    doc.remove(id(&doc, "b")).unwrap();
    doc.update(viewport());
    assert_eq!(doc.layouter.builds(), builds + 1);
    let fresh = Document::from_html("fresh.html", r#"<body><p id="p">one  <b>three</b></p></body>"#)
        .frame(viewport())
        .display_list;
    assert_eq!(doc.current().unwrap().display_list, fresh);
}

#[test]
fn bad_edits_are_refused() {
    let mut doc = Document::from_html("edit.html", &page(&[&["a", "b"], &["c"]]));
    doc.update(viewport());
    let (l0, l1, a, c) = (id(&doc, "l0"), id(&doc, "l1"), id(&doc, "a"), id(&doc, "c"));
    let text = doc.tree().children(a).next().unwrap();
    let root = doc.tree().root();
    assert_eq!(doc.insert_html(l0, Some(c), "<li>x</li>"), Err(EditError::NotAChild));
    assert_eq!(doc.insert_html(text, None, "<b>x</b>"), Err(EditError::NotAParent));
    assert_eq!(doc.move_node(l0, a, None), Err(EditError::IntoItself));
    assert_eq!(doc.move_node(l0, l0, None), Err(EditError::IntoItself));
    assert_eq!(doc.remove(root), Err(EditError::Root));
    assert_eq!(doc.insert_clone(l1, None, root), Err(EditError::Root));
    doc.remove(l1).unwrap();
    assert_eq!(doc.remove(l1), Err(EditError::Stale));
    assert_eq!(doc.remove(c), Err(EditError::Stale));
    assert_eq!(doc.insert_html(l1, None, "<li>x</li>"), Err(EditError::Stale));
    assert_eq!(doc.insert_clone(l0, None, c), Err(EditError::Stale));
    // Refused edits change nothing; the removal draws as markup without the list.
    matches(&mut doc, &[&["a", "b"]]);
    // Stale ids are refused by the other setters too.
    assert!(!doc.set_class(c, "x", true).changed());
    assert!(!doc.set_text(c, "x").changed());
}

#[test]
fn removing_what_users_are_on_lets_go_of_it() {
    let mut doc = Document::from_html("edit.html", &page(&[&["a", "b"], &["c"]]));
    doc.update(viewport());
    let (l0, l1, a, b, c) = (
        id(&doc, "l0"),
        id(&doc, "l1"),
        id(&doc, "a"),
        id(&doc, "b"),
        id(&doc, "c"),
    );
    let second = User::new(2).unwrap();
    doc.set_hovered(User::FIRST, Some(a));
    doc.set_pressed(second, Some(b));
    let state = |doc: &Document, n: NodeId| doc.tree().node(n).state;
    assert!(state(&doc, l0).contains(ElementState::HOVER));
    assert!(state(&doc, l0).contains(ElementState::ACTIVE));
    doc.remove(a).unwrap();
    assert_eq!(doc.hovered(User::FIRST), None);
    assert!(!state(&doc, l0).contains(ElementState::HOVER));
    assert!(state(&doc, l0).contains(ElementState::ACTIVE));
    // Moving keeps the press on what it's on, and moves it to the new ancestors.
    doc.move_node(b, l1, Some(c)).unwrap();
    assert!(!state(&doc, l0).contains(ElementState::ACTIVE));
    assert!(state(&doc, l1).contains(ElementState::ACTIVE));
    assert!(state(&doc, b).contains(ElementState::ACTIVE));
    doc.remove(l1).unwrap();
    doc.update(viewport());
    let body = doc.tree().node(l0).parent().unwrap();
    assert!(!state(&doc, body).contains(ElementState::ACTIVE));
}

#[test]
fn inserted_fields_and_styles() {
    let mut doc = Document::from_html("edit.html", &page(&[&["a"]]));
    doc.update(viewport());
    let l0 = id(&doc, "l0");
    let made = doc
        .insert_html(
            l0,
            None,
            r#"<li><input id="f" value="hi"></li><style>li { color: red }</style><li><input type="date"></li>"#,
        )
        .unwrap();
    assert_eq!(made.len(), 3);
    let f = id(&doc, "f");
    assert_eq!(doc.value(f), Some("hi"));
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert!(codes.contains(&"inserted-style"), "{codes:?}");
    assert!(codes.contains(&"planned-input-type"), "{codes:?}");
    doc.update(viewport());
    // Focused and edited, then removed: its field is let go of.
    assert!(
        doc.focus(User::FIRST, Some(f), crate::document::FocusFrom::Pointer)
            .changed()
    );
    doc.update(viewport());
    doc.remove(made[0]).unwrap();
    assert_eq!(doc.focused(User::FIRST), None);
    assert_eq!(doc.value(f), None);
    doc.update(viewport());
}

#[test]
fn removed_scrollers_forget_their_offsets() {
    let mut doc = Document::from_html(
        "edit.html",
        r#"<body><div id="s" style="height: 20px; overflow-y: scroll"><p>a</p><p>b</p><p>c</p></div></body>"#,
    );
    doc.update(viewport());
    let s = id(&doc, "s");
    assert!(doc.scroll_to(s, (0.0, 10.0)).changed());
    doc.update(viewport());
    doc.remove(s).unwrap();
    assert!(doc.media.scroll.is_empty());
    assert_eq!(doc.update(viewport()), Damage::Full);
}

#[test]
fn text_set_on_an_empty_element_is_its_content() {
    const HEAD: &str = "<style>p:empty { height: 9px; background: red } p { color: green }</style>";
    let page = |p: &str, area: &str, label: &str| {
        format!(
            r#"{HEAD}<body><p id="p">{p}</p><textarea id="area">{area}</textarea><svg width="80" height="20"><text id="label" y="15">{label}</text><rect id="r" width="4" height="4"/></svg><ul id="list"><li>a</li></ul><img id="i"><select id="s"></select></body>"#
        )
    };
    let mut doc = Document::from_html("edit.html", &page("", "", ""));
    doc.update(viewport());
    let same = |doc: &mut Document, html: String| {
        doc.update(viewport());
        let live = doc.current().unwrap().display_list.clone();
        let fresh = Document::from_html("fresh.html", &html).frame(viewport()).display_list;
        assert_eq!(live, fresh, "{html}");
    };
    let (p, area, label) = (id(&doc, "p"), id(&doc, "area"), id(&doc, "label"));
    // Nothing put into nothing makes no text, so it's still `:empty`.
    assert!(!doc.set_text(p, "").changed());
    assert_eq!(doc.tree().children(p).count(), 0);
    assert!(doc.set_text(p, "Gold: 5").changed());
    assert!(!doc.set_text(p, "Gold: 5").changed());
    same(&mut doc, page("Gold: 5", "", ""));
    // The next one changes the text that was made, and one emptied takes text again.
    assert!(doc.set_text(p, "Gold: 6").changed());
    assert_eq!(doc.tree().children(p).count(), 1);
    assert!(doc.set_text(p, "").changed());
    same(&mut doc, page("", "", ""));
    assert!(doc.set_text(p, "Gold: 7").changed());
    assert!(doc.set_text(area, "a note").changed());
    assert!(doc.set_text(label, "42").changed());
    same(&mut doc, page("Gold: 7", "a note", "42"));
    assert_eq!(doc.value(area), Some("a note"));
    // A text area with a starting value changes to the new one, until a user or the program sets what it holds.
    assert!(doc.set_text(area, "another").changed());
    same(&mut doc, page("Gold: 7", "another", "42"));
    assert!(doc.set_value(area, "typed").changed() && doc.set_text(area, "a third").changed());
    doc.update(viewport());
    assert_eq!(doc.value(area), Some("typed"));
    // Set before the first update too.
    let mut early = Document::from_html("early.html", &page("", "", ""));
    let p = id(&early, "p");
    assert!(early.set_text(p, "now").changed());
    same(&mut early, page("now", "", ""));

    for none in ["list", "i", "s", "r"] {
        let n = id(&doc, none);
        assert!(!doc.takes_text(n) && !doc.set_text(n, "x").changed(), "{none}");
    }
    assert!(!doc.takes_text(doc.tree().root()));
    let gone = id(&doc, "p");
    doc.remove(gone).unwrap();
    assert!(!doc.takes_text(gone) && !doc.set_text(gone, "x").changed());
}
