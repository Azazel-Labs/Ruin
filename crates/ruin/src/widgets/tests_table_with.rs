//! Tests of a table whose cells hold widgets: an edit goes to its own row's item and no other, whatever the app
//! does to the rows and wherever they scroll, and every frame changed live draws as one from scratch.

use crate::document::{FocusFrom, Input, Pointer, User};

use super::tests_props::all;
use super::tests_tools::{click_on, has_class, mounted, run};
use super::*;

type Item = (u32, String);

fn table(count: u32) -> (Document, Ui, Var<Vec<Item>>, TableVars) {
    let (mut doc, mut ui) = mounted();
    doc.set_stylesheet("sizes", ".ru-table { height: 240px; flex: none }");
    let rows = ui.var((0..count).map(|i| (i, format!("n{i}"))).collect::<Vec<_>>());
    let columns = vec![Column::new("Name", 160.0), Column::new("Number", 80.0)];
    let vars = TableVars::new(&ui, columns);
    let root = ui.root();
    ui.table_with(
        &mut doc,
        root,
        &rows,
        &vars,
        |ui, doc, at, item, col| {
            if col == 1 {
                ui.text(doc, at, move || item.get().0);
                return;
            }
            // A field of the item's name, which writes to it as it's typed.
            let name = ui.var(item.peek().1);
            let (n, i) = (name.clone(), item.clone());
            ui.effect(doc, move |_| {
                let n = n.get();
                if i.peek().1 != n {
                    i.update(|i| i.1 = n);
                }
            });
            let (n, i) = (name.clone(), item);
            ui.effect(doc, move |_| {
                let to = i.get().1;
                if n.peek() != to {
                    n.set(to);
                }
            });
            ui.field(doc, at, "", &name);
        },
        |a, b, col| if col == 0 { a.1.cmp(&b.1) } else { a.0.cmp(&b.0) },
    );
    for _ in 0..3 {
        run(&mut ui, &mut doc);
    }
    (doc, ui, rows, vars)
}

fn steady(ui: &mut Ui, doc: &mut Document) {
    for _ in 0..3 {
        run(ui, doc);
    }
}

fn text(doc: &Document, n: NodeId) -> String {
    let tree = doc.tree();
    tree.descendants(n).filter_map(|n| tree.get(n)?.text()).collect()
}

/// The built row that shows `number`.
fn row(doc: &Document, number: u32) -> Option<NodeId> {
    all(doc, "ru-tr").into_iter().find(|&r| {
        all(doc, "ru-td")
            .iter()
            .any(|&c| popups::contains(doc, r, c) && text(doc, c) == number.to_string())
    })
}

fn field(doc: &Document, number: u32) -> NodeId {
    let r = row(doc, number).expect("a built row");
    let found = doc.tree().descendants(r).find(|&n| doc.value(n).is_some());
    found.expect("its field")
}

/// Focuses the field of `number` with the caret at its end.
fn enter(doc: &mut Document, number: u32) -> NodeId {
    let f = field(doc, number);
    doc.focus(User::FIRST, Some(f), FocusFrom::Script);
    doc.input(
        User::FIRST,
        Input::Nav {
            key: crate::document::Key::End,
            down: true,
            shift: false,
        },
    );
    f
}

fn write(doc: &mut Document, s: &str) {
    doc.input(User::FIRST, Input::Text(s));
}

fn names(rows: &Var<Vec<Item>>) -> Vec<String> {
    rows.peek_with(|r| r.iter().map(|r| r.1.clone()).collect())
}

#[test]
fn an_edit_goes_to_its_row_and_does_not_sort_again() {
    let (mut doc, mut ui, rows, vars) = table(4);
    vars.sort.set(Sort {
        column: Some(0),
        descending: true,
    });
    steady(&mut ui, &mut doc);
    let f = enter(&mut doc, 3);
    write(&mut doc, "a");
    steady(&mut ui, &mut doc);
    assert_eq!(names(&rows), ["n0", "n1", "n2", "n3a"]);
    // Typed to where it would sort last, it stays, and so does the focus.
    doc.input(
        User::FIRST,
        Input::Nav {
            key: crate::document::Key::Home,
            down: true,
            shift: false,
        },
    );
    write(&mut doc, "a");
    steady(&mut ui, &mut doc);
    assert_eq!(names(&rows)[3], "an3a");
    assert_eq!((field(&doc, 3), doc.focused(User::FIRST)), (f, Some(f)));
    let top = |doc: &Document, n| doc.drawn_rect(row(doc, n).unwrap()).unwrap().y;
    assert!(top(&doc, 3) < top(&doc, 2));
    vars.sort.set(Sort {
        column: Some(0),
        descending: false,
    });
    steady(&mut ui, &mut doc);
    assert!(top(&doc, 3) < top(&doc, 0));
}

#[test]
fn rows_the_app_changes_keep_their_fields_with_their_items() {
    let (mut doc, mut ui, rows, _) = table(5);
    let f = enter(&mut doc, 3);
    // One above goes, and the typing comes in the same update.
    rows.update(|r| _ = r.remove(0));
    write(&mut doc, "x");
    steady(&mut ui, &mut doc);
    assert_eq!(names(&rows), ["n1", "n2", "n3x", "n4"]);
    assert_eq!((field(&doc, 3), doc.focused(User::FIRST)), (f, Some(f)));
    // Turned around, it's found again.
    rows.update(|r| r.reverse());
    steady(&mut ui, &mut doc);
    write(&mut doc, "y");
    steady(&mut ui, &mut doc);
    assert_eq!(names(&rows), ["n4", "n3xy", "n2", "n1"]);
    assert_eq!(doc.focused(User::FIRST), Some(f));
    // Changed by the app, it shows what the app said.
    rows.update(|r| r[1].1 = "new".into());
    steady(&mut ui, &mut doc);
    assert_eq!(doc.value(field(&doc, 3)), Some("new"));
    // Taken out while it's typed in, what's typed goes nowhere.
    write(&mut doc, "z");
    rows.update(|r| _ = r.remove(1));
    steady(&mut ui, &mut doc);
    assert_eq!(names(&rows), ["n4", "n2", "n1"]);
    assert!(row(&doc, 3).is_none());
    rows.set(Vec::new());
    steady(&mut ui, &mut doc);
    assert!(all(&doc, "ru-tr").is_empty());
}

#[test]
fn a_field_scrolled_away_leaves_its_text_to_no_other_row() {
    let (mut doc, mut ui, rows, _) = table(10_000);
    assert!(all(&doc, "ru-tr").len() < 14);
    enter(&mut doc, 2);
    write(&mut doc, "x");
    let body = all(&doc, "ru-tbody")[0];
    let b = doc.drawn_rect(body).unwrap();
    doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(b.x + 5.0, b.y + 50.0)));
    doc.scroll_to(body, (0.0, 9000.0));
    steady(&mut ui, &mut doc);
    write(&mut doc, "lost");
    steady(&mut ui, &mut doc);
    assert!(row(&doc, 2).is_none() && all(&doc, "ru-tr").len() < 14);
    let changed: Vec<Item> = rows.peek_with(|r| r.iter().filter(|r| r.1 != format!("n{}", r.0)).cloned().collect());
    assert_eq!(changed, [(2, "n2x".to_owned())]);
    doc.scroll_to(body, (0.0, 0.0));
    steady(&mut ui, &mut doc);
    assert_eq!(doc.value(field(&doc, 2)), Some("n2x"));
}

#[test]
fn a_press_in_a_cell_chooses_its_row() {
    let (mut doc, mut ui, _, vars) = table(4);
    vars.sort.set(Sort {
        column: Some(1),
        descending: true,
    });
    steady(&mut ui, &mut doc);
    let f = field(&doc, 1);
    click_on(&mut doc, f);
    steady(&mut ui, &mut doc);
    assert_eq!(vars.selected.peek(), Some(1));
    assert!(has_class(&doc, row(&doc, 1).unwrap(), "on"));
    assert_eq!(
        all(&doc, "ru-tr").iter().filter(|&&r| has_class(&doc, r, "on")).count(),
        1
    );
}
