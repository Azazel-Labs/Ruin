//! A game asset browser. Rename several assets, close a folder, then save all drafts together.
//!
//! Run in a window with `cargo run -p ruin --features widgets,window --example asset_tree`.
//! Leave out `window` to exercise a rename and collapse/expand sequence without a display.

include!("../playground/asset_tree.rs");

#[cfg(feature = "window")]
fn main() -> Result<(), String> {
    use ruin::window::{Options, run_app};

    run_app(
        "Asset browser",
        Document::new(),
        Options::default(),
        Box::new(|doc, _| {
            let mut ui = AssetTree::new(doc);
            Box::new(move |doc, _| {
                ui.update(doc);
            })
        }),
    )
}

#[cfg(not(feature = "window"))]
fn main() {
    use ruin::document::{FocusFrom, User};
    use ruin::{Event, EventKind, Input, Viewport};

    let mut doc = Document::new();
    let mut ui = AssetTree::new(&mut doc);
    let refresh = |ui: &mut AssetTree, doc: &mut Document| {
        for _ in 0..3 {
            ui.update(doc);
            doc.update(Viewport {
                width: 700.0,
                height: 550.0,
                auto_height: false,
            });
        }
    };
    let input = |doc: &Document, text: &str| {
        doc.tree()
            .descendants(doc.tree().root())
            .find(|&node| doc.value(node) == Some(text))
    };
    let press = |ui: &mut AssetTree, doc: &mut Document, id: &str| {
        let node = doc.element_by_id(id).unwrap();
        ui.ui
            .dispatch(doc, &Event::new(User::FIRST, node, EventKind::Activated));
        refresh(ui, doc);
    };
    refresh(&mut ui, &mut doc);
    let field = input(&doc, "Asset 0").unwrap();
    doc.focus(User::FIRST, Some(field), FocusFrom::Script);
    doc.select_all(User::FIRST);
    doc.input(User::FIRST, Input::Text("Player"));
    refresh(&mut ui, &mut doc);
    press(&mut ui, &mut doc, "characters");
    assert!(input(&doc, "Player").is_none());
    press(&mut ui, &mut doc, "save");
    press(&mut ui, &mut doc, "characters");
    assert!(input(&doc, "Player").is_some());
    assert!(input(&doc, "Asset 1").is_some());
    println!("Saved the hidden rename and reopened the folder.");
}
