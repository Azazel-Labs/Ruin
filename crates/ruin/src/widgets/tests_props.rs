//! Tests of property grids: the divider every row follows, the stripes as rows come, go and open, defaults,
//! checkboxes, and the search.

use crate::components::PropsView;
use crate::document::{Button, Input, Pointer, User};

use super::tests_tools::{mounted, run, viewport};
use super::*;

fn has_class(doc: &Document, n: NodeId, class: &str) -> bool {
    let atom = doc.atoms().get(class);
    atom.is_some_and(|a| doc.tree().element(n).is_some_and(|e| e.has_class(a)))
}

pub(super) fn all(doc: &Document, class: &str) -> Vec<NodeId> {
    let tree = doc.tree();
    tree.descendants(tree.root())
        .filter(|&n| has_class(doc, n, class))
        .collect()
}

pub(super) fn part(doc: &Document, n: NodeId, class: &str) -> NodeId {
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

pub(super) fn names(doc: &Document) -> Vec<String> {
    rows(doc).into_iter().map(|r| r.0).collect()
}

pub(super) fn row(doc: &Document, name: &str) -> NodeId {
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

#[test]
fn a_row_takes_any_name() {
    let (mut doc, mut ui) = mounted();
    let root = ui.root();
    let grid = ui.props(&mut doc, root);
    let owned = String::from("Owned");
    let on = ui.var(true);
    ui.prop(&mut doc, grid, "Plain");
    ui.prop(&mut doc, grid, &owned);
    ui.prop(&mut doc, grid, owned.clone());
    for name in &["Listed", "Another"] {
        ui.prop(&mut doc, grid, name);
    }
    ui.prop_or(&mut doc, grid, &owned, &on, true);
    ui.prop_when(&mut doc, grid, owned.clone(), &on);
    ui.prop_node(&mut doc, grid, owned, &on);
    ui.prop(&mut doc, grid, Prop::new("Made"));
    run(&mut ui, &mut doc);
    assert_eq!(
        names(&doc),
        [
            "Plain", "Owned", "Owned", "Listed", "Another", "Owned", "Owned", "Owned", "Made"
        ]
    );
}

fn disabled(doc: &Document, n: NodeId) -> bool {
    let atom = doc.atoms().get("disabled");
    atom.is_some_and(|a| doc.tree().element(n).unwrap().attr(a).is_some())
}

#[test]
fn a_row_with_a_tip_that_turns_off() {
    let (mut doc, mut ui) = mounted();
    let root = ui.root();
    let (usable, on, value) = (ui.var(true), ui.var(true), ui.var(2.0f32));
    let grid = ui.props(&mut doc, root);
    let (u, v, back) = (usable.clone(), value.clone(), value.clone());
    let prop = Prop::new("Density")
        .tip("How thick it is")
        .enabled(move || u.get())
        .modified(move || v.get() != 1.0, move || back.set(1.0))
        .when(&on);
    let at = ui.prop(&mut doc, grid, prop);
    ui.drag(&mut doc, at, "", &value, DragSpec::default());
    run(&mut ui, &mut doc);
    let density = row(&doc, "Density");
    let (name, field) = (part(&doc, density, "ru-key"), part(&doc, density, "ru-input"));
    let arrow = part(&doc, density, "ru-reset");
    assert!(has_class(&doc, density, "on") && has_class(&doc, density, "modified"));
    assert!(!disabled(&doc, field) && !has_class(&doc, density, "disabled"));

    // Turned off by the app, nothing in it answers, its checkbox and arrow included.
    usable.set(false);
    run(&mut ui, &mut doc);
    assert!(disabled(&doc, field) && has_class(&doc, density, "disabled"));
    assert!(doc.drawn_rect(arrow).is_none_or(|r| r.w == 0.0));
    click(&mut doc, name);
    run(&mut ui, &mut doc);
    assert!(on.peek());

    usable.set(true);
    run(&mut ui, &mut doc);
    assert!(!disabled(&doc, field));
    click(&mut doc, name);
    run(&mut ui, &mut doc);
    assert!(!on.peek() && disabled(&doc, field));
    click(&mut doc, arrow);
    run(&mut ui, &mut doc);
    assert_eq!(value.peek(), 1.0);
    assert!(!has_class(&doc, density, "modified"));

    // The tip comes once the pointer has rested on the name.
    let tip = all(&doc, "ru-tooltip")[0];
    let r = doc.drawn_rect(name).unwrap();
    doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(r.x + 8.0, r.y + 8.0)));
    for _ in 0..200 {
        ui.update(&mut doc);
        doc.update(viewport());
    }
    assert!(has_class(&doc, tip, "open"));
    run(&mut ui, &mut doc);
    // With nothing written, nothing runs.
    assert_eq!(ui.update(&mut doc), 0);
}

#[test]
fn one_row_edits_several_objects() {
    let (mut doc, mut ui) = mounted();
    let root = ui.root();
    let speeds = [ui.var(1.0f32), ui.var(1.0), ui.var(3.0)];
    let grid = ui.props(&mut doc, root);
    let (at, one) = ui.prop_many(&mut doc, grid, "Speed", &speeds).unwrap();
    ui.drag(&mut doc, at, "", &one, DragSpec::default());
    let values = |v: &[Var<f32>]| v.iter().map(Var::peek).collect::<Vec<_>>();
    run(&mut ui, &mut doc);
    let speed = row(&doc, "Speed");
    assert!(has_class(&doc, speed, "mixed"));
    assert_eq!(values(&speeds), [1.0, 1.0, 3.0], "showing them changes none");
    // The app's change to one is that one's alone.
    speeds[0].set(2.0);
    run(&mut ui, &mut doc);
    assert_eq!((one.peek(), values(&speeds)), (2.0, vec![2.0, 1.0, 3.0]));
    one.set(5.0);
    run(&mut ui, &mut doc);
    assert_eq!(values(&speeds), [5.0; 3]);
    assert!(!has_class(&doc, speed, "mixed"));
    speeds[2].set(4.0);
    run(&mut ui, &mut doc);
    assert!(has_class(&doc, speed, "mixed"));
    assert_eq!(ui.update(&mut doc), 0);
    assert!(ui.prop_many::<f32>(&mut doc, grid, "None", &[]).is_none());
}
