//! Tests of the page's own elements and styles in immediate mode.

use super::tests_tools::{click_on, mounted, update};
use super::*;

/// The style attribute of element `n`.
fn style(doc: &Document, n: NodeId) -> &str {
    doc.attr(n, "style").unwrap_or_default()
}

fn tag(doc: &Document, n: NodeId) -> &str {
    doc.atoms().name(doc.tree().element(n).unwrap().tag)
}

#[test]
fn an_element_holds_widgets_and_is_the_same_one_in_each_frame() {
    let (mut doc, mut cx) = mounted();
    let mut text = String::new();
    let build = |ui: &mut Ui<'_>, text: &mut String| {
        ui.class("bag").element("ul", |ui| {
            let (item, field) = ui.element("li", |ui| ui.input_text("Name", text).node());
            (item.node(), field)
        })
    };
    let (list, (item, field)) = cx.frame(&mut doc, |ui| build(ui, &mut text));
    update(&mut doc);
    assert_eq!((tag(&doc, list.node()), tag(&doc, item)), ("ul", "li"));
    assert_eq!(doc.attr(item, "class"), None, "it has no class of Ruin's");
    assert_eq!(doc.tree().node(item).parent(), Some(list.node()));
    let again = cx.frame(&mut doc, |ui| build(ui, &mut text));
    assert_eq!((again.0.node(), again.1), (list.node(), (item, field)));
    assert!(cx.problems().is_empty());
}

#[test]
fn another_tag_is_another_element() {
    let (mut doc, mut cx) = mounted();
    let mut nodes = Vec::new();
    for name in ["li", "li", "section", "li"] {
        let (r, ()) = cx.frame(&mut doc, |ui| ui.id("same").element(name, |ui| _ = ui.text("In it")));
        update(&mut doc);
        assert_eq!(tag(&doc, r.node()), name);
        nodes.push(r.node());
    }
    assert_eq!(nodes[0], nodes[1]);
    assert_ne!(nodes[1], nodes[2]);
    assert!(doc.tree().get(nodes[2]).is_none(), "the one of the last tag is gone");
    assert_eq!(cx.len(), 2);
}

#[test]
fn a_click_on_what_a_button_holds_is_the_buttons() {
    let (mut doc, mut cx) = mounted();
    let mut other = 0;
    let mut frame = |doc: &mut Document, cx: &mut Context| {
        cx.frame(doc, |ui| {
            let (card, words) = ui.element("button", |ui| ui.text("Iron sword").node());
            let (plain, inner) = ui.element("li", |ui| {
                let b = ui.button("Buy");
                other += u32::from(b.clicked());
                b.node()
            });
            (card.clicked(), words, plain.clicked(), inner, other)
        })
    };
    let (_, words, _, buy, _) = frame(&mut doc, &mut cx);
    update(&mut doc);
    click_on(&mut doc, words);
    let r = frame(&mut doc, &mut cx);
    assert_eq!((r.0, r.2, r.4), (true, false, 0));
    update(&mut doc);
    assert!(!frame(&mut doc, &mut cx).0, "once");
    click_on(&mut doc, buy);
    let r = frame(&mut doc, &mut cx);
    assert_eq!(
        (r.0, r.2, r.4),
        (false, false, 1),
        "a button in an element keeps its click"
    );
}

#[test]
fn what_isnt_a_tag_is_a_problem_and_a_div() {
    let (mut doc, mut cx) = mounted();
    for (bad, says) in [
        ("<li>", "not markup"),
        ("LI", "small letters"),
        ("", "small letters"),
        ("body", "isn't an element"),
        ("script", "isn't an element"),
        ("img", "holds nothing"),
        ("br", "holds nothing"),
    ] {
        let (r, ()) = cx.frame(&mut doc, |ui| ui.element(bad, |ui| _ = ui.text("Still here")));
        assert_eq!(tag(&doc, r.node()), "div", "{bad}");
        let [p] = cx.problems() else {
            panic!("{bad}: {:?}", cx.problems())
        };
        assert!(
            p.message.contains(says) && p.location.file().contains("tests_elements"),
            "{p}"
        );
    }
    // The app's own are fine, defined yet or not.
    cx.frame(&mut doc, |ui| _ = ui.element("my-knob2", |_| ()));
    assert!(cx.problems().is_empty());
}

#[test]
fn a_style_comes_last_and_goes_when_it_isnt_given() {
    let (mut doc, mut cx) = mounted();
    let mut frame = |doc: &mut Document, columns: u16, styles: &[&str]| {
        let n = cx.frame(doc, |ui| {
            for s in styles {
                ui.style(s);
            }
            ui.grid(columns, |ui| ui.text("A").node());
            ui.text("After").node()
        });
        update(doc);
        let grid = doc.tree().node(n).prev_sibling().unwrap();
        assert_eq!(style(doc, n), "", "the next widget has none of it");
        style(doc, grid).to_owned()
    };
    let own = "grid-template-columns: repeat(2, 1fr)";
    assert_eq!(frame(&mut doc, 2, &[]), own);
    assert_eq!(frame(&mut doc, 2, &["color: red"]), format!("{own}; color: red"));
    // The widget's own changes under it, and so does the page's.
    let three = "grid-template-columns: repeat(3, 1fr)";
    assert_eq!(frame(&mut doc, 3, &["color: red"]), format!("{three}; color: red"));
    assert_eq!(
        frame(&mut doc, 3, &["color: red", "gap: 4px"]),
        format!("{three}; color: red; gap: 4px")
    );
    assert_eq!(frame(&mut doc, 3, &[]), three);
    assert_eq!(frame(&mut doc, 2, &[]), own);
}

#[test]
fn a_style_that_stays_costs_nothing_and_a_gone_widgets_isnt_the_nexts() {
    let (mut doc, mut cx) = mounted();
    let mut frame = |doc: &mut Document, css: &str, shown: bool| {
        cx.frame(doc, |ui| {
            if shown {
                ui.style(css).text("Styled");
            } else {
                ui.button("Plain");
            }
        });
        doc.update(tests_tools::viewport())
    };
    frame(&mut doc, "width: 80px; nonsense: 3; color: red", true);
    frame(&mut doc, "width: 80px; nonsense: 3; color: red", true);
    let still = frame(&mut doc, "width: 80px; nonsense: 3; color: red", true);
    assert_eq!(still, crate::document::Damage::None);
    // Its slot goes to the next widget, which has no style.
    frame(&mut doc, "", false);
    let root = doc.element_by_id("ui").unwrap();
    let button = doc.tree().node(root).first_child().unwrap();
    assert_eq!((tag(&doc, button), style(&doc, button)), ("button", ""));
    update(&mut doc);
}

/// Every widget with a style of its own keeps it beside the page's.
#[test]
fn widgets_with_a_style_of_their_own_keep_it() {
    let (mut doc, mut cx) = mounted();
    let mut at = 0.5;
    let mut nodes = Vec::new();
    for css in ["", "opacity: 0.5"] {
        for _ in 0..2 {
            nodes = cx.frame(&mut doc, |ui| {
                let mut nodes = vec![ui.style(css).space(8.0).node()];
                ui.split_h("split", &mut at, |ui| {
                    let first = ui.style(css).pane(|ui| ui.text("Left").node());
                    nodes.push(ui.document().tree().node(first).parent().unwrap());
                    ui.pane(|ui| _ = ui.text("Right"));
                });
                ui.tree_view("tree", |ui| {
                    nodes.push(
                        ui.style(css)
                            .tree_item("Root", Selected::No, TreeNode::Leaf, |_| ())
                            .node(),
                    )
                });
                nodes
            });
            update(&mut doc);
        }
    }
    for n in nodes {
        let s = style(&doc, n);
        assert!(s.len() > "; opacity: 0.5".len() && s.ends_with("; opacity: 0.5"), "{s}");
    }
}
