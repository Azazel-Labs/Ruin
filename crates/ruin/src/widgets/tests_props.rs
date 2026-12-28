//! Tests of property grids: the divider every row follows, the stripes as rows come, go and open, defaults,
//! checkboxes, and the search.

use crate::components::PropsView;
use crate::document::{Button, Input, Pointer, User};

use super::tests_tools::{mounted, run};
use super::*;

fn has_class(doc: &Document, n: NodeId, class: &str) -> bool {
    let atom = doc.atoms().get(class);
    atom.is_some_and(|a| doc.tree().element(n).is_some_and(|e| e.has_class(a)))
}

fn all(doc: &Document, class: &str) -> Vec<NodeId> {
    let tree = doc.tree();
    tree.descendants(tree.root())
        .filter(|&n| has_class(doc, n, class))
        .collect()
}

fn part(doc: &Document, n: NodeId, class: &str) -> NodeId {
    let tree = doc.tree();
    tree.descendants(n)
        .find(|&n| has_class(doc, n, class))
        .unwrap_or_else(|| panic!("no .{class}"))
}

/// The rows drawn, by name, each other one checked to be striped.
fn rows(doc: &Document) -> Vec<(String, NodeId)> {
    let shown = |&n: &NodeId| doc.drawn_rect(n).is_some_and(|r| r.h > 0.0);
    let rows: Vec<NodeId> = all(doc, "ru-prop").into_iter().filter(shown).collect();
    let tree = doc.tree();
    let name = |n: NodeId| -> String {
        if has_class(doc, n, "wide") {
            return "(wide)".into();
        }
        let key = part(doc, n, "ru-key");
        tree.descendants(key).filter_map(|n| tree.get(n)?.text()).collect()
    };
    let rows: Vec<(String, NodeId)> = rows.into_iter().map(|n| (name(n), n)).collect();
    for (i, (name, n)) in rows.iter().enumerate() {
        assert_eq!(has_class(doc, *n, "alt"), i % 2 == 1, "row {i}, {name}, of {rows:?}");
    }
    rows
}

fn names(doc: &Document) -> Vec<String> {
    rows(doc).into_iter().map(|r| r.0).collect()
}

fn row(doc: &Document, name: &str) -> NodeId {
    rows(doc).into_iter().find(|r| r.0 == name).expect(name).1
}

fn point(doc: &mut Document, n: NodeId, by: f32, down: bool) {
    let r = doc.drawn_rect(n).unwrap();
    let pointer = Pointer::mouse(r.x + r.w / 2.0 + by, r.y + r.h / 2.0);
    let button = Button::Primary;
    doc.input(User::FIRST, Input::PointerMove(pointer));
    doc.input(
        User::FIRST,
        match down {
            true => Input::PointerDown { pointer, button },
            false => Input::PointerUp { pointer, button },
        },
    );
}

fn click(doc: &mut Document, n: NodeId) {
    point(doc, n, 0.0, true);
    point(doc, n, 0.0, false);
}

struct Model {
    view: Var<PropsView>,
    speed: Var<f32>,
    fog: Var<bool>,
    density: Var<f32>,
    more: Var<bool>,
    node: Var<bool>,
    extra: Var<bool>,
}

fn build(doc: &mut Document, ui: &mut Ui) -> Model {
    let m = Model {
        view: ui.var(PropsView::default()),
        speed: ui.var(1.0),
        fog: ui.var(false),
        density: ui.var(0.5),
        more: ui.var(true),
        node: ui.var(false),
        extra: ui.var(false),
    };
    let root = ui.root();
    let Model {
        view,
        speed,
        fog,
        density,
        more,
        node,
        extra,
    } = &m;
    ui! { ui, doc, root; [view, speed, fog, density, more, extra]
        props_bar(view)
        grid @ props_with(view) {
            prop_or("Speed", speed, 1.0) { drag("", speed, DragSpec::default()) }
            if extra.get() {
                prop("Extra") { label("here") }
            }
            prop_when("Fog", fog) { drag("", density, DragSpec::default()) }
            prop_group("More", more) {
                prop("Name") { label("Lamp") }
                prop_wide() { button("Bake") => |_| {} }
            }
        }
    }
    let (value, under) = ui.prop_node(doc, grid, "Position", node);
    ui.label(doc, value, "0, 0");
    let x = ui.prop(doc, under, "X");
    ui.label(doc, x, "0");
    m
}

#[test]
fn stripes_follow_rows_that_come_and_go() {
    let (mut doc, mut ui) = mounted();
    let m = build(&mut doc, &mut ui);
    run(&mut ui, &mut doc);
    assert_eq!(names(&doc), ["Speed", "Fog", "Name", "(wide)", "Position"]);
    m.extra.set(true);
    run(&mut ui, &mut doc);
    assert_eq!(names(&doc), ["Speed", "Extra", "Fog", "Name", "(wide)", "Position"]);
    let head = part(&doc, all(&doc, "ru-pgroup")[0], "ru-head");
    click(&mut doc, head);
    run(&mut ui, &mut doc);
    assert_eq!(names(&doc), ["Speed", "Extra", "Fog", "Position"]);
    let name = part(&doc, row(&doc, "Position"), "ru-key");
    click(&mut doc, name);
    run(&mut ui, &mut doc);
    assert!(m.node.peek());
    assert_eq!(names(&doc), ["Speed", "Extra", "Fog", "Position", "X"]);
    m.extra.set(false);
    run(&mut ui, &mut doc);
    assert_eq!(names(&doc), ["Speed", "Fog", "Position", "X"]);
    // With nothing written, nothing runs.
    assert_eq!(ui.update(&mut doc), 0);
}

#[test]
fn a_divider_moves_every_row() {
    let (mut doc, mut ui) = mounted();
    let m = build(&mut doc, &mut ui);
    m.node.set(true);
    run(&mut ui, &mut doc);
    let parting = |doc: &Document| {
        let mut at: Vec<f32> = all(doc, "ru-divide")
            .iter()
            .map(|&n| doc.drawn_rect(n).unwrap().x)
            .collect();
        at.dedup();
        assert_eq!(at.len(), 1, "{at:?}");
        at[0]
    };
    let before = parting(&doc);
    let divider = part(&doc, row(&doc, "X"), "ru-divide");
    let grid = all(&doc, "ru-props")[0];
    point(&mut doc, divider, 0.0, true);
    run(&mut ui, &mut doc);
    assert!(has_class(&doc, grid, "dividing"));
    point(&mut doc, divider, 90.0, false);
    run(&mut ui, &mut doc);
    let after = parting(&doc);
    assert!(
        (after - before - 90.0).abs() < 1.5,
        "from {before} to {after}, {:?}",
        m.view.peek()
    );
    assert!(!has_class(&doc, grid, "dividing"));
    // It lights up under a pointer that only rests on it, too.
    let on = doc.drawn_rect(divider).unwrap();
    for (x, lit) in [(on.x + 3.0, true), (on.x + 40.0, false)] {
        doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(x, on.y + 2.0)));
        run(&mut ui, &mut doc);
        assert_eq!(has_class(&doc, grid, "dividing"), lit);
    }
    assert!(m.view.peek().split.is_some());
}

#[test]
fn defaults_and_checkboxes() {
    let (mut doc, mut ui) = mounted();
    let m = build(&mut doc, &mut ui);
    run(&mut ui, &mut doc);
    let arrow = part(&doc, row(&doc, "Speed"), "ru-reset");
    assert!(doc.drawn_rect(arrow).is_none_or(|r| r.w == 0.0));
    m.speed.set(4.0);
    run(&mut ui, &mut doc);
    click(&mut doc, arrow);
    run(&mut ui, &mut doc);
    assert_eq!(m.speed.peek(), 1.0);
    let fog = row(&doc, "Fog");
    let field = part(&doc, fog, "ru-input");
    let disabled = |doc: &Document| {
        let atom = doc.atoms().get("disabled").unwrap();
        doc.tree().element(field).unwrap().attr(atom).is_some()
    };
    assert!(disabled(&doc) && has_class(&doc, fog, "disabled"));
    let name = part(&doc, fog, "ru-key");
    click(&mut doc, name);
    run(&mut ui, &mut doc);
    assert!(m.fog.peek() && !disabled(&doc) && !has_class(&doc, fog, "disabled"));
}

#[test]
fn a_search_opens_what_it_finds() {
    let (mut doc, mut ui) = mounted();
    let m = build(&mut doc, &mut ui);
    m.more.set(false);
    m.speed.set(2.0);
    run(&mut ui, &mut doc);
    let search = |text: &str| m.view.update(|v| v.filter = text.into());
    search("NAME");
    run(&mut ui, &mut doc);
    assert_eq!(names(&doc), ["Name"]);
    search("x");
    run(&mut ui, &mut doc);
    assert_eq!(names(&doc), ["Position", "X"]);
    search("more");
    run(&mut ui, &mut doc);
    assert_eq!(names(&doc), ["Name", "(wide)"]);
    // It says so when it finds none, for as long as it finds none.
    for _ in 0..2 {
        search("nothing like it");
        run(&mut ui, &mut doc);
        assert!(names(&doc).is_empty() && all(&doc, "ru-none").len() == 1);
    }
    search("");
    run(&mut ui, &mut doc);
    assert!(all(&doc, "ru-none").is_empty());
    assert_eq!(names(&doc), ["Speed", "Fog", "Position"]);
    let funnel = part(&doc, all(&doc, "ru-propbar")[0], "ru-tool");
    click(&mut doc, funnel);
    run(&mut ui, &mut doc);
    assert!(m.view.peek().modified_only);
    assert_eq!(names(&doc), ["Speed"]);
    m.speed.set(1.0);
    run(&mut ui, &mut doc);
    assert!(names(&doc).is_empty());
}
