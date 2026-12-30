//! Tests of a property grid's lists: what's added, taken out, copied and moved, by the rows and by the app.

use std::cell::RefCell;
use std::rc::Rc;

use crate::document::{Button, Input, Pointer, User};

use super::tests_props::{all, names, part, row};
use super::tests_tools::{center, click_on, down, has_class, hover_on, mounted, run, up};
use super::*;

fn text(doc: &Document, n: NodeId) -> String {
    let tree = doc.tree();
    tree.descendants(n).filter_map(|n| tree.get(n)?.text()).collect()
}

/// What each item's row shows, in the order drawn.
fn shown(doc: &Document) -> Vec<String> {
    names(doc)[1..]
        .iter()
        .map(|name| text(doc, part(doc, row(doc, name), "ru-text")))
        .collect()
}

/// The values the rows were given, in the order they were built.
type Given = Rc<RefCell<Vec<Var<i32>>>>;

/// A list of numbers, each shown as text; the values the rows were given are put in `given`.
fn numbers(items: Vec<i32>) -> (Document, Ui, Var<Vec<i32>>, Given) {
    let (mut doc, mut ui) = mounted();
    let root = ui.root();
    let waves = ui.var(items);
    let grid = ui.props(&mut doc, root);
    let given = Given::default();
    let g = given.clone();
    ui.prop_list(
        &mut doc,
        grid,
        "Waves",
        &waves,
        || 9,
        move |ui, doc, at, n| {
            g.borrow_mut().push(n.clone());
            ui.text(doc, at, move || n.get());
        },
    );
    run(&mut ui, &mut doc);
    (doc, ui, waves, given)
}

fn tools(doc: &Document) -> Vec<NodeId> {
    all(doc, "ru-tool")
}

fn open(doc: &mut Document, ui: &mut Ui) {
    let name = part(doc, row(doc, "Waves"), "ru-key");
    click_on(doc, name);
    run(ui, doc);
}

#[test]
fn items_are_added_and_taken_out() {
    let (mut doc, mut ui, waves, given) = numbers(vec![3]);
    assert_eq!(names(&doc), ["Waves"]);
    assert_eq!(text(&doc, part(&doc, row(&doc, "Waves"), "ru-text")), "1 item");
    // Adding one opens the list.
    let add = tools(&doc)[0];
    click_on(&mut doc, add);
    run(&mut ui, &mut doc);
    assert_eq!(waves.peek(), [3, 9]);
    assert_eq!(names(&doc), ["Waves", "0", "1"]);
    assert_eq!(shown(&doc), ["3", "9"]);
    assert_eq!(text(&doc, part(&doc, row(&doc, "Waves"), "ru-text")), "2 items");
    // A row's value and the list follow each other.
    given.borrow()[0].set(4);
    run(&mut ui, &mut doc);
    assert_eq!(waves.peek(), [4, 9]);
    waves.update(|w| w[1] = 8);
    run(&mut ui, &mut doc);
    assert_eq!(
        (given.borrow()[1].peek(), shown(&doc)),
        (8, vec!["4".into(), "8".into()])
    );

    let cross = part(&doc, row(&doc, "0"), "ru-remove");
    hover_on(&mut doc, cross);
    click_on(&mut doc, cross);
    run(&mut ui, &mut doc);
    assert_eq!(waves.peek(), [8]);
    assert_eq!(
        (names(&doc), shown(&doc)),
        (vec!["Waves".into(), "0".into()], vec!["8".into()])
    );
    // The row that's left is the one there was: it wasn't built again.
    assert_eq!(given.borrow().len(), 2);
    given.borrow()[1].set(7);
    run(&mut ui, &mut doc);
    assert_eq!(waves.peek(), [7]);

    let clear = tools(&doc)[1];
    click_on(&mut doc, clear);
    run(&mut ui, &mut doc);
    assert!(waves.peek().is_empty());
    assert_eq!(names(&doc), ["Waves"]);
    assert_eq!(ui.update(&mut doc), 0);
}

#[test]
fn the_app_changes_the_list_itself() {
    let (mut doc, mut ui, waves, given) = numbers(vec![1, 2, 3]);
    open(&mut doc, &mut ui);
    waves.set(vec![5, 6]);
    run(&mut ui, &mut doc);
    assert_eq!(shown(&doc), ["5", "6"]);
    waves.set(vec![5, 6, 7, 8]);
    run(&mut ui, &mut doc);
    assert_eq!(shown(&doc), ["5", "6", "7", "8"]);
    assert_eq!(given.borrow().len(), 5);
    waves.set(Vec::new());
    run(&mut ui, &mut doc);
    assert_eq!(names(&doc), ["Waves"]);
    assert_eq!(ui.update(&mut doc), 0);
}

#[test]
fn an_item_is_dragged_to_another_place() {
    let (mut doc, mut ui, waves, given) = numbers(vec![1, 2, 3]);
    open(&mut doc, &mut ui);
    let grab = |doc: &Document, name: &str| center(doc, part(doc, row(doc, name), "ru-grab"));
    let within = |doc: &Document, name: &str, part: f32| {
        let r = doc.drawn_rect(row(doc, name)).unwrap();
        r.y + r.h * part
    };
    // The first, past the second.
    let from = grab(&doc, "0");
    let to = (from.0, within(&doc, "1", 0.75));
    down(&mut doc, from, Button::Primary);
    run(&mut ui, &mut doc);
    doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(to.0, to.1)));
    run(&mut ui, &mut doc);
    assert!(has_class(&doc, row(&doc, "0"), "dragging"));
    assert!(has_class(&doc, row(&doc, "2"), "drop-before"));
    up(&mut doc, to, Button::Primary);
    run(&mut ui, &mut doc);
    assert_eq!(waves.peek(), [2, 1, 3]);
    assert_eq!(shown(&doc), ["2", "1", "3"]);
    assert_eq!(names(&doc), ["Waves", "0", "1", "2"]);
    for class in ["dragging", "drop-before", "drop-after"] {
        assert!(all(&doc, class).is_empty(), "{class}");
    }
    // Its row went with it.
    assert_eq!(given.borrow().len(), 3);
    given.borrow()[0].set(4);
    run(&mut ui, &mut doc);
    assert_eq!(waves.peek(), [2, 4, 3]);

    // The first, past the last.
    let from = grab(&doc, "0");
    let to = (from.0, within(&doc, "2", 0.9));
    down(&mut doc, from, Button::Primary);
    doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(to.0, to.1)));
    run(&mut ui, &mut doc);
    assert!(has_class(&doc, row(&doc, "2"), "drop-after"));
    up(&mut doc, to, Button::Primary);
    run(&mut ui, &mut doc);
    assert_eq!(waves.peek(), [4, 3, 2]);
    // And put back where it was, nothing changes.
    let from = grab(&doc, "1");
    down(&mut doc, from, Button::Primary);
    up(&mut doc, (from.0, from.1 + 6.0), Button::Primary);
    run(&mut ui, &mut doc);
    assert_eq!(waves.peek(), [4, 3, 2]);
    assert_eq!(ui.update(&mut doc), 0);
}

#[test]
fn an_items_menu_copies_moves_and_removes_it() {
    let (mut doc, mut ui, waves, _) = numbers(vec![1, 2]);
    open(&mut doc, &mut ui);
    let mut choose = |name: &str, item: &str| {
        let at = center(&doc, part(&doc, row(&doc, name), "ru-key"));
        down(&mut doc, at, Button::Secondary);
        up(&mut doc, at, Button::Secondary);
        run(&mut ui, &mut doc);
        let item = all(&doc, "ru-mitem")
            .into_iter()
            .find(|&n| text(&doc, n) == item)
            .expect(item);
        click_on(&mut doc, item);
        run(&mut ui, &mut doc);
        assert_eq!(shown(&doc), waves.peek().iter().map(i32::to_string).collect::<Vec<_>>());
        waves.peek()
    };
    assert_eq!(choose("1", "Insert above"), [1, 9, 2]);
    assert_eq!(choose("2", "Duplicate"), [1, 9, 2, 2]);
    assert_eq!(choose("1", "Move up"), [9, 1, 2, 2]);
    assert_eq!(choose("0", "Move up"), [9, 1, 2, 2]);
    assert_eq!(choose("1", "Move down"), [9, 2, 1, 2]);
    assert_eq!(choose("3", "Move down"), [9, 2, 1, 2]);
    assert_eq!(choose("0", "Remove"), [2, 1, 2]);
}

#[test]
fn an_item_with_rows_opens() {
    let (mut doc, mut ui) = mounted();
    let root = ui.root();
    let waves = ui.var(vec![(1, 2), (3, 4)]);
    let grid = ui.props(&mut doc, root);
    ui.prop_list_nodes(
        &mut doc,
        grid,
        "Waves",
        &waves,
        || (0, 0),
        |ui, doc, at, w| _ = ui.text(doc, at, move || w.with(|w| w.0)),
        |ui, doc, under, w| {
            let at = ui.prop(doc, under, "Delay");
            ui.text(doc, at, move || w.with(|w| w.1));
        },
    );
    run(&mut ui, &mut doc);
    open(&mut doc, &mut ui);
    assert_eq!(names(&doc), ["Waves", "0", "1"]);
    let name = part(&doc, row(&doc, "0"), "ru-key");
    click_on(&mut doc, name);
    run(&mut ui, &mut doc);
    assert_eq!(names(&doc), ["Waves", "0", "Delay", "1"]);
    // Dragged, it stays open and takes its rows along: letting go is no click.
    let from = center(&doc, part(&doc, row(&doc, "0"), "ru-grab"));
    let r = doc.drawn_rect(row(&doc, "1")).unwrap();
    let to = (from.0, r.y + r.h * 0.9);
    down(&mut doc, from, Button::Primary);
    run(&mut ui, &mut doc);
    up(&mut doc, to, Button::Primary);
    run(&mut ui, &mut doc);
    assert_eq!(waves.peek(), [(3, 4), (1, 2)]);
    assert_eq!(names(&doc), ["Waves", "0", "1", "Delay"]);
}
