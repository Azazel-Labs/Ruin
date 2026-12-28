//! `ui!`'s words that hold more than one place, build by name, or take what's named after their arguments. That each
//! builds what the method does is `ruin-capi`'s parity tests' to say.

use crate::components::dock::DockLayout;
use crate::document::{InputMode, TextInputHints, Viewport};

use super::*;

fn mounted() -> (Document, Ui) {
    let mut doc = Document::from_html("words.html", r#"<body><div id="ui"></div></body>"#);
    let root = doc.element_by_id("ui").unwrap();
    let ui = Ui::mount(&mut doc, root).unwrap();
    (doc, ui)
}

fn has_class(doc: &Document, node: NodeId, class: &str) -> bool {
    doc.selector(node).split('.').skip(1).any(|c| c == class)
}

#[test]
fn a_widgets_classes_go_on_it_and_not_on_what_it_holds() {
    let (mut doc, mut ui) = mounted();
    let root = ui.root();
    let (busy, share) = (ui.var(false), ui.var(0.5f32));
    ui! { &mut ui, &mut doc, root; [busy]
        body @ window("Files", class = "wide tall", class:busy = busy.get()) {
            button("Go")
        }
        split_h(share) {
            pane(class = "tools", class:busy = busy.get()) { label("L") }
            pane() { label("R") }
        }
        after @ button("After")
    }
    ui.update(&mut doc);
    let window = doc.tree().children(root).next().unwrap();
    assert_ne!(window, body);
    for class in ["ru-window", "wide", "tall"] {
        assert!(has_class(&doc, window, class), "{class}: {}", doc.selector(window));
    }
    let go = doc.tree().children(body).next().unwrap();
    assert!(!has_class(&doc, body, "wide") && !has_class(&doc, go, "wide") && !has_class(&doc, after, "tools"));
    let pane = |doc: &Document, class: &str| {
        doc.tree()
            .descendants(root)
            .filter(|&n| has_class(doc, n, "ru-pane") && has_class(doc, n, class))
            .count()
    };
    assert_eq!((pane(&doc, "tools"), pane(&doc, "busy")), (1, 0));
    busy.set(true);
    ui.update(&mut doc);
    assert!(has_class(&doc, window, "busy"));
    assert_eq!(pane(&doc, "busy"), 1);
    busy.set(false);
    ui.update(&mut doc);
    assert!(!has_class(&doc, window, "busy"));
}

#[test]
fn a_field_takes_hints_and_a_table_and_option_are_still_elements() {
    let (mut doc, mut ui) = mounted();
    let root = ui.root();
    let mail = ui.var(String::new());
    let hints = TextInputHints {
        mode: InputMode::Email,
        ..TextInputHints::default()
    };
    ui! { &mut ui, &mut doc, root; []
        field("Mail", mail, hints = hints)
        table { tbody { tr { td { "a" } } } }
        table(id = "t") { tbody { tr { td { "b" } } } }
        table.wide()
        text("{left} of {}", 3, left = 2)
    }
    ui.update(&mut doc);
    let input = doc
        .tree()
        .descendants(root)
        .find(|&n| doc.input_hints_of(n).is_some())
        .unwrap();
    assert_eq!(doc.input_hints_of(input).unwrap().mode, InputMode::Email);
    let made: Vec<String> = doc.tree().children(root).map(|n| doc.selector(n)).collect();
    assert_eq!(made[1..4], ["table", "table#t", "table.wide"]);
    let last = doc.tree().children(root).last().unwrap();
    let text: String = doc
        .tree()
        .descendants(last)
        .filter_map(|n| doc.tree().node(n).text())
        .collect();
    assert_eq!(text, "2 of 3");
}

#[test]
fn a_docks_panels_are_built_by_name() {
    let (mut doc, mut ui) = mounted();
    let root = ui.root();
    let layout = ui.var("[Scene|Log|doc 7|doc 8]".parse::<DockLayout>().unwrap());
    let fps = ui.var(60u32);
    ui! { &mut ui, &mut doc, root; [fps]
        dock(layout, class = "main") {
            "Scene" | "Game" => { text("{} fps", fps.get()) }
            other if other.starts_with("doc") => { text("file {}", other) }
            _ => { label("nothing") }
        }
    }
    ui.update(&mut doc);
    doc.frame(Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    });
    let page = |doc: &Document| -> String {
        doc.tree()
            .descendants(root)
            .filter_map(|n| doc.tree().node(n).text())
            .collect::<Vec<_>>()
            .join("|")
    };
    let text = page(&doc);
    for has in ["60 fps", "file doc 7", "file doc 8", "nothing"] {
        assert!(text.contains(has), "{has}: {text}");
    }
    assert!(has_class(&doc, doc.tree().children(root).next().unwrap(), "main"));
    fps.set(30);
    ui.update(&mut doc);
    assert!(page(&doc).contains("30 fps"));
}

/// The page that docs/guide.md shows.
#[test]
fn the_guides_page_builds() {
    let (mut doc, mut ui) = mounted();
    let app = ui.root();
    let (open, saving, share) = (ui.var(true), ui.var(false), ui.var(0.3f32));
    #[derive(Clone)]
    struct Thing {
        name: String,
        id: u32,
    }
    let thing = |name: &str, id| Thing {
        name: name.to_owned(),
        id,
    };
    let (world, sun) = (thing("World", 1), thing("Sun", 2));
    let chosen = ui.var(None::<u32>);
    let lines = ui.var(vec!["Started".to_owned()]);
    let layout = ui.var("[Scene|Log|Old]".parse::<DockLayout>().unwrap());
    ui! { &mut ui, &mut doc, app; [open, sun, saving]
        split_h(share) {
            pane(class = "side") {
                tree_view(chosen) {
                    tree_item(world.name, world.id, open, icon = "\u{25c9}") {
                        tree_item(sun.name, sun.id)
                    }
                }
            }
            pane() {
                dock(layout) {
                    "Scene" => { p { "The scene" } }
                    "Log" => { log(lines, |line, out| { out.push_str(line); Level::Info }) }
                    name => { label(name) }
                }
            }
        }
        save @ button("Save", class:busy = saving.get()) => saving.set(true)
        tooltip(save, "Writes the file")
    }
    ui.update(&mut doc);
    assert!(!has_class(&doc, save, "busy"));
    let words = |doc: &Document| -> String {
        let tree = doc.tree();
        tree.descendants(app).filter_map(|n| tree.node(n).text()).collect()
    };
    assert!(words(&doc).contains("World") && words(&doc).contains("Sun"));
    open.set(false);
    saving.set(true);
    ui.update(&mut doc);
    assert!(has_class(&doc, save, "busy") && !words(&doc).contains("Sun"));
}

#[test]
fn property_rows_take_options_and_name_what_they_edit() {
    let (mut doc, mut ui) = mounted();
    let root = ui.root();
    let (usable, open) = (ui.var(true), ui.var(true));
    let (a, b) = (ui.var(1), ui.var(2));
    let (waves, pairs) = (ui.var(vec![1, 2]), ui.var(vec![(3, 4)]));
    let tip = String::from("How fast");
    ui! { &mut ui, &mut doc, root; [usable, a]
        props() {
            prop("Speed", tip = tip, enabled = usable.get(), class = "mine") {
                text("{} at most", a.get())
            }
            prop_when("Fog", open, enabled = usable.get()) { label("on") }
            prop_node("Body", open, mixed = !usable.get()) { rows() { prop("Mass") { label("1") } } }
            prop_many("Both", [a, b], tip = "Of the two") {
                one => { text("{} for both", one.get()) button("Set") => one.set(7) }
            }
            prop_list("Waves", waves, || 1) { n => { text("{} high", n.get() * a.get()) } }
            prop_list("Pairs", pairs, || (0, 0)) {
                pair => {
                    value() { text("({})", pair.get().0) }
                    rows() { prop("Second") { text("({})", pair.get().1) } }
                }
            }
        }
    }
    ui.update(&mut doc);
    doc.update(Viewport {
        width: 600.0,
        height: 600.0,
        auto_height: false,
    });
    let text = |doc: &Document, n: NodeId| -> String {
        let tree = doc.tree();
        tree.descendants(n).filter_map(|n| tree.get(n)?.text()).collect()
    };
    let all = |doc: &Document, class: &str| -> Vec<NodeId> {
        let of = doc.tree().descendants(root);
        of.filter(|&n| has_class(doc, n, class)).collect()
    };
    let mine = all(&doc, "mine");
    assert!(mine.len() == 1 && has_class(&doc, mine[0], "ru-prop"));
    let page = text(&doc, root);
    for shown in [
        "1 at most",
        "How fast",
        "Of the two",
        "1 for both",
        "1 high",
        "2 high",
        "(3)",
        "(4)",
    ] {
        assert!(page.contains(shown), "{shown}: {page}");
    }
    assert_eq!((all(&doc, "disabled").len(), all(&doc, "mixed").len()), (0, 1));
    usable.set(false);
    ui.update(&mut doc);
    assert_eq!((all(&doc, "disabled").len(), all(&doc, "mixed").len()), (2, 2));
    let set = all(&doc, "ru-button")
        .into_iter()
        .find(|&n| text(&doc, n) == "Set")
        .unwrap();
    tests_tools::click_on(&mut doc, set);
    ui.update(&mut doc);
    assert_eq!((a.peek(), b.peek()), (7, 7));
    assert!(text(&doc, root).contains("14 high"));
}
