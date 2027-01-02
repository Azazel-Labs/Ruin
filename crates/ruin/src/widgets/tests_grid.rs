//! Drive real fields through reuse, simultaneous server edits, scrolling, sorting and removal.
//! Each live frame is compared with a fresh one by `run`.

use super::tests_props::all;
use super::tests_tools::{click_on, has_class, mounted, run};
use super::*;
use crate::collections::{Axis, Edit, EditError as DraftError, Edits};
use crate::document::{FocusFrom, Input, Key, KeyEvent, Modifiers};

const KEY: u32 = 52_341;

fn settle(ui: &mut Ui, doc: &mut Document) {
    for _ in 0..3 {
        run(ui, doc);
    }
}

fn field(doc: &Document, value: &str) -> NodeId {
    doc.tree()
        .descendants(doc.tree().root())
        .find(|&n| doc.value(n) == Some(value))
        .unwrap()
}

fn enter(doc: &mut Document, n: NodeId) {
    doc.focus(User::FIRST, Some(n), FocusFrom::Script);
    doc.input(
        User::FIRST,
        Input::Nav {
            key: Key::End,
            down: true,
            shift: false,
        },
    );
}

fn rows(order: impl Iterator<Item = u32>) -> Axis<u32> {
    Axis::new(order.map(|id| (id, 32.0 + (id % 3) as f32 * 4.0))).unwrap()
}

#[test]
fn focus_and_drafts_follow_identity_across_both_axes_and_server_updates() {
    let (mut doc, mut ui) = mounted();
    let root = ui.root();
    doc.set_stylesheet("grid", ".ru-grid { width: 480px; height: 144px; flex: none }");
    let cols = Axis::new((0..10_000).map(|i| (i, 200.0 + (i % 4) as f32 * 8.0))).unwrap();
    let grid = Grid::new(&ui, rows(0..100_000), cols);
    let edits = ui.var(Edits::<u32, String>::default());
    let name = ui.var(Some("book".to_string()));
    let (pending, model) = (edits.clone(), name.clone());
    let body = grid.mount(&mut ui, &mut doc, root, move |ui, doc, at, id, column| {
        if column == 0 {
            let model = model.clone();
            draft_field(ui, doc, at, "", id, &pending, move || {
                if id == KEY {
                    model.get()
                } else {
                    Some(format!("row {id}"))
                }
            });
        } else {
            ui.static_text(doc, at, &format!("{id},{column}"));
        }
    });
    settle(&mut ui, &mut doc);
    assert_eq!(grid.window.peek().columns, 0..3);
    assert!(all(&doc, "ru-grid-cell").len() <= 15);
    let y = grid.rows.with(|r| r.offset(KEY as usize));
    doc.scroll_to(body, (0.0, y));
    settle(&mut ui, &mut doc);
    assert_eq!(grid.window.peek().rows.start, KEY as usize);
    let n = field(&doc, "book");
    click_on(&mut doc, n);
    settle(&mut ui, &mut doc);
    assert!(grid.selection.with(|s| s.contains(&KEY)));
    enter(&mut doc, n);
    doc.input(User::FIRST, Input::Text("s"));
    // The model changed in the same frame as the first edit.
    name.set(Some("news".into()));
    settle(&mut ui, &mut doc);
    assert_eq!(
        edits.peek().get(&KEY).unwrap(),
        &Edit {
            before: "book".into(),
            after: "books".into()
        }
    );
    assert_eq!(all(&doc, "conflict").len(), 1);
    assert_eq!(
        edits.update(|e| e.commit(&KEY, name.peek().as_ref())),
        Err(DraftError::Conflict)
    );
    doc.scroll_to(body, (980_000.0, 100_000.0));
    settle(&mut ui, &mut doc);
    assert!(grid.window.peek().columns.start > 4_000);
    assert!(all(&doc, "ru-grid-cell").len() <= 25);
    assert_eq!(doc.focused(User::FIRST), Some(n));
    grid.rows.set(rows((0..100_000).rev()));
    settle(&mut ui, &mut doc);
    assert_eq!(doc.focused(User::FIRST), Some(n));
    doc.input(User::FIRST, Input::Text("!"));
    settle(&mut ui, &mut doc);
    assert_eq!(doc.value(n), Some("books!"));
    assert_eq!(edits.peek().get(&KEY).unwrap().after, "books!");
    // Release the focused cell. Its node can be recycled, but its draft survives and comes back.
    doc.focus(User::FIRST, None, FocusFrom::Script);
    doc.scroll_to(body, (0.0, 0.0));
    settle(&mut ui, &mut doc);
    assert!(all(&doc, "draft").is_empty());
    let top = grid.rows.with(|r| r.offset(r.index(&KEY).unwrap()));
    doc.scroll_to(body, (0.0, top));
    settle(&mut ui, &mut doc);
    let restored = field(&doc, "books!");
    assert_ne!(doc.focused(User::FIRST), Some(restored));
    assert!(all(&doc, "ru-grid-cell").iter().any(|&n| has_class(&doc, n, "on")));
    name.set(None);
    settle(&mut ui, &mut doc);
    assert_eq!(doc.value(restored), Some("books!"));
    grid.rows.set(rows(0..3));
    settle(&mut ui, &mut doc);
    assert_eq!(edits.update(|e| e.commit(&KEY, None)), Err(DraftError::Missing));
    assert_eq!(edits.peek().get(&KEY).unwrap().after, "books!");
    assert!(all(&doc, "draft").is_empty());
    assert_eq!(edits.peek().iter().len(), 1);
}

#[test]
fn a_text_put_back_as_it_was_is_no_draft() {
    let (mut doc, mut ui) = mounted();
    let root = ui.root();
    let edits = ui.var(Edits::<u32, String>::default());
    let wrapper = draft_field(&mut ui, &mut doc, root, "", KEY, &edits, || Some("book".into()));
    settle(&mut ui, &mut doc);
    let n = field(&doc, "book");
    enter(&mut doc, n);
    for _ in 0..2 {
        doc.input(User::FIRST, Input::Text("s"));
        settle(&mut ui, &mut doc);
        assert_eq!(edits.peek().get(&KEY).unwrap().after, "books");
        assert!(has_class(&doc, wrapper, "draft"));
        doc.input(
            User::FIRST,
            Input::Key(KeyEvent::down("z", "KeyZ").with_mods(Modifiers::CTRL)),
        );
        settle(&mut ui, &mut doc);
        assert_eq!(edits.peek().iter().len(), 0);
        assert!(!has_class(&doc, wrapper, "draft"));
        assert_eq!(doc.value(n), Some("book"));
    }
}

#[test]
fn edit_and_reorder_before_the_next_frame_do_not_retarget_a_draft() {
    let (mut doc, mut ui) = mounted();
    let root = ui.root();
    doc.set_stylesheet("grid", ".ru-grid { width: 220px; height: 150px; flex: none }");
    let grid = Grid::new(&ui, rows(0..3), Axis::new([("name", 215.0)]).unwrap());
    let edits = ui.var(Edits::default());
    let pending = edits.clone();
    let original = ui.var(None::<String>);
    let model = original.clone();
    grid.mount(&mut ui, &mut doc, root, move |ui, doc, at, id, _| {
        let model = model.clone();
        draft_field(ui, doc, at, "", id, &pending, move || {
            if id == 1 {
                model.get()
            } else {
                Some(format!("row {id}"))
            }
        });
    });
    settle(&mut ui, &mut doc);
    let n = field(&doc, "");
    enter(&mut doc, n);
    assert_ne!(doc.focused(User::FIRST), Some(n));
    original.set(Some("one".into()));
    settle(&mut ui, &mut doc);
    assert_eq!(doc.value(n), Some("one"));
    enter(&mut doc, n);
    doc.input(User::FIRST, Input::Text("+"));
    grid.rows.set(rows([1, 2, 0].into_iter()));
    settle(&mut ui, &mut doc);
    assert_eq!(doc.focused(User::FIRST), Some(n));
    let draft = edits.update(|e| e.commit(&1, original.peek().as_ref())).unwrap();
    assert_eq!(draft.after, "one+");
    original.set(Some(draft.after));
    settle(&mut ui, &mut doc);
    assert_eq!(doc.value(n), Some("one+"));
    doc.input(User::FIRST, Input::Text("+"));
    settle(&mut ui, &mut doc);
    assert_eq!(edits.update(|e| e.cancel(&1)).unwrap().after, "one++");
    settle(&mut ui, &mut doc);
    assert_eq!(doc.value(n), Some("one+"));
    let mut press = Event::new(User::FIRST, n, EventKind::Press { x: 0.0, y: 0.0 });
    ui.dispatch(&mut doc, &press);
    press.mods = Modifiers::SHIFT;
    press.node = field(&doc, "row 0");
    ui.dispatch(&mut doc, &press);
    assert_eq!(grid.selection.peek().iter().len(), 3);
    press.mods = Modifiers::CTRL;
    ui.dispatch(&mut doc, &press);
    settle(&mut ui, &mut doc);
    assert!(!grid.selection.peek().contains(&0));
    let selected = all(&doc, "ru-grid-cell")
        .into_iter()
        .filter(|&n| has_class(&doc, n, "on"))
        .collect::<Vec<_>>();
    assert_eq!(selected.len(), 2, "{selected:?}, {:?}", grid.selection.peek());
    assert_eq!(ui.update(&mut doc), 0);
}
