//! Tests of docking: tabs chosen and dragged between stacks, the hint while dragging, and that a layout changed
//! live draws as the same layout built from scratch.

use sprig_components::dock::DockLayout;
use sprig_document::Button;

use super::tests_tools::{center, click_on, down, has_class, hover, mounted, same, up, update, viewport};
use super::*;

fn run(doc: &mut Document, cx: &mut Context, layout: &mut DockLayout) -> bool {
    let mut changed = false;
    cx.frame(doc, |ui| {
        ui.app(|ui| {
            changed = ui
                .dock("dock", layout, |ui, panel| {
                    ui.text(panel);
                })
                .changed();
        });
    });
    update(doc);
    changed
}

/// The element of the widget of `kind` labeled `label` built last frame.
fn node(cx: &Context, doc: &Document, kind: Kind, label: &str) -> NodeId {
    cx.slots
        .iter()
        .filter(|s| s.kind == kind && s.seen == cx.frame)
        .find(|s| {
            s.label
                .and_then(|l| doc.tree().get(l))
                .is_some_and(|n| n.text() == Some(label))
        })
        .unwrap_or_else(|| panic!("no {kind:?} {label}"))
        .node
}

/// The stack element the tab of `panel` is in.
fn stack_of(cx: &Context, doc: &Document, panel: &str) -> NodeId {
    let tab = node(cx, doc, Kind::DockTab, panel);
    let tabs = doc.tree().node(tab).parent().unwrap();
    doc.tree().node(tabs).parent().unwrap()
}

fn hint_of(doc: &Document, stack: NodeId) -> NodeId {
    doc.tree().node(stack).last_child().unwrap()
}

fn ghost(cx: &Context) -> NodeId {
    cx.slots.iter().find(|s| s.kind == Kind::DockGhost).unwrap().node
}

/// Drags `panel`'s tab to `to`, a frame for each step, and checks the hint on the way.
fn drag(doc: &mut Document, cx: &mut Context, layout: &mut DockLayout, panel: &str, to: (f32, f32)) -> bool {
    let tab = node(cx, doc, Kind::DockTab, panel);
    let from = center(doc, tab);
    down(doc, from, Button::Primary);
    run(doc, cx, layout);
    hover(doc, ((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0));
    run(doc, cx, layout);
    hover(doc, to);
    run(doc, cx, layout);
    assert!(has_class(doc, tab, "dragging"));
    assert!(has_class(doc, ghost(cx), "on"));
    up(doc, to);
    let changed = run(doc, cx, layout);
    hover(doc, (-10.0, -10.0));
    run(doc, cx, layout);
    assert!(!has_class(doc, ghost(cx), "on"));
    changed
}

/// The layout built in one frame from scratch, to compare with one changed live.
fn fresh(layout: &DockLayout) -> sprig_document::DisplayList {
    let (mut doc, mut cx) = mounted();
    let mut layout = layout.clone();
    run(&mut doc, &mut cx, &mut layout);
    doc.frame(viewport()).display_list
}

#[test]
fn tabs_dragged_between_stacks_dock_where_they_are_let_go() {
    let (mut doc, mut cx) = mounted();
    let mut layout: DockLayout = "h0.3([Hierarchy],[Scene|Log])".parse().unwrap();
    run(&mut doc, &mut cx, &mut layout);
    run(&mut doc, &mut cx, &mut layout);

    // A tab's click shows its panel.
    let log = node(&cx, &doc, Kind::DockTab, "Log");
    click_on(&mut doc, log);
    assert!(run(&mut doc, &mut cx, &mut layout));
    assert_eq!(layout.to_string(), "h0.3([Hierarchy],[Scene|*Log])");
    assert!(has_class(&doc, log, "on"));

    // Over the bottom of the hierarchy's stack, the hint shows the bottom half; let go, the log goes there.
    let hierarchy = stack_of(&cx, &doc, "Hierarchy");
    let r = doc.drawn_rect(hierarchy).unwrap();
    let to = (r.x + r.w / 2.0, r.y + r.h - 20.0);
    let tab = node(&cx, &doc, Kind::DockTab, "Log");
    let at = center(&doc, tab);
    down(&mut doc, at, Button::Primary);
    run(&mut doc, &mut cx, &mut layout);
    hover(&mut doc, to);
    run(&mut doc, &mut cx, &mut layout);
    let hint = hint_of(&doc, hierarchy);
    assert!(has_class(&doc, hint, "on") && has_class(&doc, hint, "bottom"));
    let h = doc.drawn_rect(hint).unwrap();
    assert_eq!((h.y, h.h), (r.y + r.h / 2.0, r.h / 2.0));
    up(&mut doc, to);
    assert!(run(&mut doc, &mut cx, &mut layout));
    assert_eq!(layout.to_string(), "h0.3(v0.5([Hierarchy],[Log]),[Scene])");
    hover(&mut doc, (-10.0, -10.0));
    run(&mut doc, &mut cx, &mut layout);
    same(&doc.current().unwrap().display_list, &fresh(&layout));

    // Over another stack's tabs, it joins them; the stack it leaves empty goes, and its split.
    let tabs = doc.tree().node(stack_of(&cx, &doc, "Hierarchy")).first_child().unwrap();
    let to = center(&doc, tabs);
    assert!(drag(&mut doc, &mut cx, &mut layout, "Scene", (to.0 + 60.0, to.1)));
    assert_eq!(layout.to_string(), "v0.5([Hierarchy|*Scene],[Log])");
    same(&doc.current().unwrap().display_list, &fresh(&layout));
}

#[test]
fn a_tab_dropped_where_it_is_changes_nothing() {
    let (mut doc, mut cx) = mounted();
    let mut layout: DockLayout = "h0.3([Hierarchy],[Scene|Log])".parse().unwrap();
    run(&mut doc, &mut cx, &mut layout);
    run(&mut doc, &mut cx, &mut layout);
    let before = layout.clone();
    // Alone in its stack, it can't split it.
    let r = doc.drawn_rect(stack_of(&cx, &doc, "Hierarchy")).unwrap();
    let edge = (r.x + 10.0, r.y + r.h / 2.0);
    let tab = node(&cx, &doc, Kind::DockTab, "Hierarchy");
    let at = center(&doc, tab);
    down(&mut doc, at, Button::Primary);
    run(&mut doc, &mut cx, &mut layout);
    hover(&mut doc, edge);
    run(&mut doc, &mut cx, &mut layout);
    assert!(!has_class(&doc, hint_of(&doc, stack_of(&cx, &doc, "Hierarchy")), "on"));
    up(&mut doc, edge);
    assert!(!run(&mut doc, &mut cx, &mut layout));
    // Its own stack's middle neither.
    let r = doc.drawn_rect(stack_of(&cx, &doc, "Scene")).unwrap();
    assert!(!drag(
        &mut doc,
        &mut cx,
        &mut layout,
        "Log",
        (r.x + r.w / 2.0, r.y + r.h / 2.0)
    ));
    assert_eq!(layout, before);
    // But its own stack's edge splits it.
    assert!(drag(
        &mut doc,
        &mut cx,
        &mut layout,
        "Log",
        (r.x + r.w - 10.0, r.y + r.h / 2.0)
    ));
    assert_eq!(layout.to_string(), "h0.3([Hierarchy],h0.5([Scene],[Log]))");
    same(&doc.current().unwrap().display_list, &fresh(&layout));
}

#[test]
fn a_panel_keeps_its_widgets_state_when_it_moves() {
    let (mut doc, mut cx) = mounted();
    let mut layout: DockLayout = "h0.5([A],[B])".parse().unwrap();
    let frame = |doc: &mut Document, cx: &mut Context, layout: &mut DockLayout| {
        cx.frame(doc, |ui| {
            ui.app(|ui| {
                ui.dock("dock", layout, |ui, panel| {
                    if panel == "A" {
                        ui.default_open();
                        ui.collapsing("Section", |ui| ui.text("inside"));
                    }
                });
            });
        });
        update(doc);
        cx.slots
            .iter()
            .find(|s| s.kind == Kind::Collapse && s.seen == cx.frame)
            .unwrap()
            .node
    };
    frame(&mut doc, &mut cx, &mut layout);
    let section = frame(&mut doc, &mut cx, &mut layout);
    assert!(has_class(&doc, section, "open"));
    let head = doc.tree().node(section).first_child().unwrap();
    click_on(&mut doc, head);
    frame(&mut doc, &mut cx, &mut layout);
    assert!(!has_class(&doc, section, "open"), "closed");
    // A moved under B: its section is still closed.
    assert!(layout.dock("A", "B", DropZone::Bottom));
    let section = frame(&mut doc, &mut cx, &mut layout);
    assert!(!has_class(&doc, section, "open"), "still closed after moving");
}

#[test]
fn a_tab_dragged_along_tabs_goes_where_the_bar_shows() {
    let (mut doc, mut cx) = mounted();
    let mut layout: DockLayout = "h0.3([Hierarchy],[Scene|Game|Log])".parse().unwrap();
    run(&mut doc, &mut cx, &mut layout);
    run(&mut doc, &mut cx, &mut layout);
    // Log, dragged to the left of Scene: the bar stands there, then it's first.
    let scene = doc.drawn_rect(node(&cx, &doc, Kind::DockTab, "Scene")).unwrap();
    let stack = stack_of(&cx, &doc, "Scene");
    let to = (scene.x + 4.0, scene.y + scene.h / 2.0);
    let tab = node(&cx, &doc, Kind::DockTab, "Log");
    let at = center(&doc, tab);
    down(&mut doc, at, Button::Primary);
    run(&mut doc, &mut cx, &mut layout);
    hover(&mut doc, to);
    run(&mut doc, &mut cx, &mut layout);
    let hint = hint_of(&doc, stack);
    assert!(has_class(&doc, hint, "on") && has_class(&doc, hint, "tab"));
    let bar = doc.drawn_rect(hint).unwrap();
    assert_eq!(bar.x, scene.x - 1.0);
    up(&mut doc, to);
    assert!(run(&mut doc, &mut cx, &mut layout));
    assert_eq!(layout.to_string(), "h0.3([Hierarchy],[Log|Scene|Game])");
    hover(&mut doc, (-10.0, -10.0));
    run(&mut doc, &mut cx, &mut layout);
    assert!(!has_class(&doc, hint, "on"));
    same(&doc.current().unwrap().display_list, &fresh(&layout));
    // Onto the hierarchy's tabs, after it.
    let h = doc.drawn_rect(node(&cx, &doc, Kind::DockTab, "Hierarchy")).unwrap();
    assert!(drag(
        &mut doc,
        &mut cx,
        &mut layout,
        "Game",
        (h.x + h.w + 20.0, h.y + h.h / 2.0)
    ));
    assert_eq!(layout.to_string(), "h0.3([Hierarchy|*Game],[Log|Scene])");
    same(&doc.current().unwrap().display_list, &fresh(&layout));
    // Let go where it is, nothing moves.
    let g = doc.drawn_rect(node(&cx, &doc, Kind::DockTab, "Game")).unwrap();
    assert!(!drag(
        &mut doc,
        &mut cx,
        &mut layout,
        "Game",
        (g.x + g.w - 3.0, g.y + g.h / 2.0)
    ));
}
