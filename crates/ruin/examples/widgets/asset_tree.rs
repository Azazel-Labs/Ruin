//! A game asset browser. Rename several assets, close a folder, then save all drafts together.
//!
//! Run in a window with `cargo run -p ruin --features widgets,window --example asset_tree`.
//! Leave out `window` to exercise a rename and collapse/expand sequence without a display.

use std::collections::HashMap;

use ruin::Document;
use ruin::collections::{Axis, Edits, Tree};
use ruin::widgets::{Grid, Ui, draft_field};

const GROUPS: [&str; 4] = ["Characters", "Levels", "Materials", "Props"];
const COUNT: usize = 2_048;

#[derive(Clone, Copy, Debug, Hash, Eq, PartialEq)]
enum Key {
    Group(usize),
    Asset(usize),
}

fn rows(tree: &Tree<Key>) -> Axis<Key> {
    let roots = (0..GROUPS.len()).map(Key::Group);
    let order = tree
        .rows(roots, |key| {
            let items = match *key {
                Key::Group(i) => (i * COUNT)..((i + 1) * COUNT),
                Key::Asset(_) => 0..0,
            };
            items.map(Key::Asset)
        })
        .unwrap();
    Axis::new(
        order
            .into_iter()
            .map(|row| (row.key, if row.depth == 0 { 40.0 } else { 32.0 })),
    )
    .unwrap()
}

fn build(doc: &mut Document) -> Ui {
    let mut ui = Ui::new(doc);
    let root = ui.root();
    doc.set_stylesheet(
        "assets",
        "
        .ru-grid { height: 360px; flex: none }
        .ru-grid-cell { padding: 4px; box-sizing: border-box }
        .ru-grid-cell.on { background-color: #28415a }
        .draft input { border-color: #e6b348 }
        .conflict input { border-color: #e06060 }
    ",
    );
    let names = ui.var(
        (0..GROUPS.len() * COUNT)
            .map(|id| (id, format!("Asset {id}")))
            .collect::<HashMap<_, _>>(),
    );
    let pending = ui.var(Edits::<usize, String>::default());
    let mut tree = Tree::default();
    tree.toggle(Key::Group(0));
    let grid = Grid::new(&ui, rows(&tree), Axis::new([("id", 165.0), ("name", 280.0)]).unwrap());
    let open = ui.var(tree);
    let (groups, axis) = (open.clone(), grid.rows.clone());
    ui.effect(doc, move |_| axis.set(groups.with(rows)));
    let (model, edits) = (names.clone(), pending.clone());
    let save = ui.button(doc, root, "Save all", move |_| {
        let changes = edits.update(|e| model.with(|m| e.commit_all(|id| m.get(id))));
        if let Ok(batch) = changes {
            model.update(|m| m.extend(batch.into_iter().map(|(id, edit)| (id, edit.after))));
        }
    });
    doc.set_attr(save, "id", Some("save"));
    let edits = pending.clone();
    ui.text(doc, root, move || edits.with(|e| format!("{} pending", e.iter().len())));
    grid.mount(&mut ui, doc, root, move |ui, doc, at, key, column| {
        match (key, column) {
            (Key::Group(i), "id") => {
                let groups = open.clone();
                let button = ui.button(doc, at, GROUPS[i], move |_| {
                    groups.update(|tree| tree.toggle(key));
                });
                if i == 0 {
                    doc.set_attr(button, "id", Some("characters"));
                }
            }
            (Key::Group(_), _) => {
                ui.static_text(doc, at, &format!("{COUNT} assets"));
            }
            (Key::Asset(id), "id") => {
                ui.static_text(doc, at, &format!("    #{id}"));
            }
            (Key::Asset(id), _) => {
                let model = names.clone();
                draft_field(ui, doc, at, "Name", id, &pending, move || {
                    model.with(|m| m.get(&id).cloned())
                });
            }
        }
    });
    ui
}

#[cfg(feature = "window")]
fn main() -> Result<(), String> {
    use ruin::window::{Options, run_app};

    run_app(
        "Asset browser",
        Document::new(),
        Options::default(),
        Box::new(|doc, _| {
            let mut ui = build(doc);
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
    let mut ui = build(&mut doc);
    let refresh = |ui: &mut Ui, doc: &mut Document| {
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
    let press = |ui: &mut Ui, doc: &mut Document, id: &str| {
        let node = doc.element_by_id(id).unwrap();
        ui.dispatch(doc, &Event::new(User::FIRST, node, EventKind::Activated));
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
