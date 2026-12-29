//! `ui!`'s components of the app's own, `on:` handlers and `style:` declarations.

use std::cell::Cell;
use std::rc::Rc;

use crate::document::{User, Viewport};

use super::*;

fn mounted() -> (Document, Ui) {
    let mut doc = Document::from_html("macro.html", r#"<body><div id="ui"></div></body>"#);
    let root = doc.element_by_id("ui").unwrap();
    let ui = Ui::mount(&mut doc, root).unwrap();
    (doc, ui)
}

fn text(doc: &Document, node: NodeId) -> String {
    doc.tree()
        .descendants(node)
        .filter_map(|n| doc.tree().node(n).text())
        .collect()
}

fn attr(doc: &Document, node: NodeId, name: &str) -> Option<String> {
    let e = doc.tree().element(node)?;
    Some(e.attr(doc.atoms().get(name)?)?.value.to_string())
}

/// A card of the app's own: a function given the UI, the page, the parent and its arguments, that returns what
/// its children go into.
fn card(ui: &mut Ui, doc: &mut Document, parent: NodeId, title: &str, gold: Var<u32>) -> NodeId {
    let title = title.to_owned();
    ui! { ui, doc, parent; [gold, title]
        card @ div.card {
            h2 { text("{}", title) }
            span.gold { text("{} gold", gold.get()) }
        }
    }
    card
}

mod parts {
    use super::*;

    /// A component called by its path.
    pub fn badge(ui: &mut Ui, doc: &mut Document, parent: NodeId) -> NodeId {
        ui.element(doc, parent, "<b class=\"badge\"></b>")
    }
}

/// Those listed are the app's own whatever widgets Ruin has, and the widgets are there where they aren't listed.
#[test]
fn a_listed_component_goes_before_a_widget_of_its_name() {
    fn pane(ui: &mut Ui, doc: &mut Document, parent: NodeId) -> NodeId {
        ui.element(doc, parent, "<section class=\"mine\"></section>")
    }
    fn tooltip(ui: &mut Ui, doc: &mut Document, parent: NodeId, text: &str) -> NodeId {
        let text = text.to_owned();
        ui! { ui, doc, parent; [text] tip @ i { text("{}", text) } }
        tip
    }
    fn button(ui: &mut Ui, doc: &mut Document, parent: NodeId) -> NodeId {
        ui.element(doc, parent, "<b></b>")
    }
    let (mut doc, mut ui) = mounted();
    let root = ui.root();
    ui! { &mut ui, &mut doc, root; [] use [pane, tooltip, button]
        pane() { p { "in it" } }
        tooltip("Writes the file")
        div { button() }
        button.plain { "an element" }
    }
    ui! { &mut ui, &mut doc, root; [] button("Save") }
    let of = |n: NodeId| -> Vec<String> { doc.tree().children(n).map(|n| doc.selector(n)).collect() };
    let made: Vec<NodeId> = doc.tree().children(root).collect();
    assert_eq!(of(root)[..4], ["section.mine", "i", "div", "button.plain"]);
    assert_eq!(of(made[0]), ["p"]);
    assert_eq!(of(made[2]), ["b"]);
    assert!(of(root)[4].starts_with("button.ru-"), "{:?}", of(root));
}

#[test]
fn components_of_the_apps_own_take_arguments_children_and_handlers() {
    let (mut doc, mut ui) = mounted();
    let root = ui.root();
    let gold = ui.var(5u32);
    let opened = Rc::new(Cell::new(0));
    ui! { &mut ui, &mut doc, root; [gold, opened] use [card]
        c @ card("Quests", gold) {
            parts::badge()
            "inside"
        } => opened.set(opened.get() + 1)
        card("Again", gold)
    }
    ui.update(&mut doc);
    let cards: Vec<NodeId> = doc.tree().children(root).collect();
    assert_eq!(cards.len(), 2);
    assert_eq!(cards[0], c);
    let kids: Vec<String> = doc.tree().children(c).map(|n| doc.selector(n)).collect();
    assert_eq!(kids, ["h2", "span.gold", "b.badge", "#text"]);
    assert_eq!(text(&doc, c), "Quests5 goldinside");
    gold.set(7);
    ui.flush(&mut doc);
    assert_eq!(text(&doc, cards[1]), "Again7 gold");
    let activated = Event {
        user: User::FIRST,
        node: c,
        kind: EventKind::Activated,
    };
    ui.dispatch(&mut doc, &activated);
    assert_eq!(opened.get(), 1);
}

#[test]
fn on_handlers_take_their_events_and_the_pointer_coming_and_going() {
    let (mut doc, mut ui) = mounted();
    let root = ui.root();
    let presses = ui.var(0u32);
    let keys = Rc::new(Cell::new(0));
    let over = ui.var(false);
    ui! { &mut ui, &mut doc, root; [presses, keys, over]
        pad @ div.pad(
            on:press = presses.update(|p| *p += 1),
            on:key = |_doc, e| if matches!(e.kind, EventKind::Key { .. }) { keys.set(keys.get() + 1) },
            on:hover = |_doc, on| over.set(on),
        ) {
            span { "in" }
        }
    }
    ui.update(&mut doc);
    let inner = doc.tree().children(pad).next().unwrap();
    let at = |node, kind| Event {
        user: User::FIRST,
        node,
        kind,
    };
    // Events from inside come up to the handler; others go by it.
    assert!(ui.dispatch(&mut doc, &at(inner, EventKind::Press { x: 1.0, y: 1.0 })));
    assert!(!ui.dispatch(&mut doc, &at(pad, EventKind::Release)));
    assert_eq!(presses.get(), 1);
    let key = EventKind::Key {
        key: crate::document::Key::Down,
        shift: false,
    };
    assert!(ui.dispatch(&mut doc, &at(pad, key)));
    assert_eq!(keys.get(), 1);
    // Hover follows `:hover`, at the update after it changed.
    doc.set_hovered(User::FIRST, Some(inner));
    ui.update(&mut doc);
    assert!(over.get());
    doc.set_hovered(User::FIRST, None);
    ui.update(&mut doc);
    assert!(!over.get());
}

#[test]
fn on_takes_events_of_the_apps_own_by_their_names() {
    let (mut doc, mut ui) = mounted();
    let root = ui.root();
    let turned = Rc::new(RefCell::new(String::new()));
    let presses = ui.var(0u32);
    ui! { &mut ui, &mut doc, root; [turned, presses]
        dial @ div.dial(
            on:dial-turn = |_doc, e| if let EventKind::Custom { detail, .. } = &e.kind {
                turned.borrow_mut().push_str(detail)
            },
            on:press = presses.update(|p| *p += 1),
        ) {
            span { "knob" }
        }
    }
    ui.update(&mut doc);
    let knob = doc.tree().children(dial).next().unwrap();
    doc.set_event_log(true);
    assert!(doc.emit(User::FIRST, knob, "dial-turn", "0.5"));
    assert!(doc.emit(User::FIRST, knob, "dial-spin", "9"));
    let events = doc.events().to_vec();
    // The named one comes up to its handler; another name goes by it.
    assert!(ui.dispatch(&mut doc, &events[0]));
    assert!(!ui.dispatch(&mut doc, &events[1]));
    assert_eq!(*turned.borrow(), "0.5");
    assert_eq!(presses.get(), 0);
}

#[test]
fn style_declarations_are_written_or_follow_their_values() {
    let (mut doc, mut ui) = mounted();
    let root = ui.root();
    let width = ui.var(40.0f32);
    ui! { &mut ui, &mut doc, root; [width]
        fixed @ div(style = "color: red", style:margin = "0 auto", style:--accent = "#3fcf8e")
        bar @ div.bar(style:display = "block", style:width = percent(width.get()), style:rotate = deg(15.0))
        whole @ div(style = format!("height: {}px", width.get() / 2.0))
    }
    ui.update(&mut doc);
    assert_eq!(
        attr(&doc, fixed, "style").as_deref(),
        Some("color: red; margin: 0 auto; --accent: #3fcf8e;")
    );
    assert_eq!(
        attr(&doc, bar, "style").as_deref(),
        Some("display: block; width: 40%; rotate: 15deg; ")
    );
    assert_eq!(attr(&doc, whole, "style").as_deref(), Some("height: 20px"));
    width.set(62.5);
    ui.flush(&mut doc);
    assert_eq!(
        attr(&doc, bar, "style").as_deref(),
        Some("display: block; width: 62.5%; rotate: 15deg; ")
    );
    assert_eq!(attr(&doc, whole, "style").as_deref(), Some("height: 31.25px"));
    doc.update(Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    });
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(px(3.0).to_string(), "3px");
}

#[test]
fn scenes_are_written_as_trees_whose_properties_mean_what_set_property_makes_them() {
    use crate::document::view3d::scene::{Paint, Scene, Shape, Style, Transform};
    use crate::document::view3d::{Color, Px, World};

    let mut built = Scene::new();
    let names = ["a", "b"];
    let gold = Color::from_hex(0xf3c969);
    scene! { &mut built;
        root @ group.top(stroke = "none", pointer-events = "none", transform = Transform::translate([1.0, 0.0, 0.0])) {
            for (i, name) in names.iter().enumerate() {
                let x = i as f32;
                sphere.moon([x, 0.0, 0.0], World(0.5), name = name, fill = gold, class:far = i > 0)
            }
            if names.is_empty() {
                group
            } else {
                text([0.0; 3], "hi", Px(12.0), facing-camera = true, opacity = 0.5)
            }
        }
        ring([0.0; 3], World(2.0), normal = [0.0, 1.0, 0.0], style = Style::new().stroke(gold), stroke-width = "2px", material = "orbit")
    }
    scene! { &mut built, root; disc([0.0; 3], Px(3.0), fill = "var(--accent, red)") }

    let mut want = Scene::new();
    let top = want.add(Shape::group());
    want.set_class(top, "top", true);
    want.set_transform(top, Transform::translate([1.0, 0.0, 0.0]));
    want.set_property(top, "stroke", "none").unwrap();
    want.set_property(top, "pointer-events", "none").unwrap();
    for (i, name) in names.iter().enumerate() {
        let moon = want
            .add_to(top, Shape::sphere([i as f32, 0.0, 0.0], World(0.5)))
            .unwrap();
        want.set_name(moon, Some(name));
        want.set_class(moon, "far", i > 0);
        want.set_class(moon, "moon", true);
        want.set_style(moon, Style::new().fill(gold));
    }
    let text = want
        .add_to(top, Shape::text([0.0; 3], "hi", Px(12.0)).facing_camera())
        .unwrap();
    want.set_style(text, Style::new().opacity(0.5));
    let ring = want.add(Shape::ring([0.0; 3], World(2.0)).normal([0.0, 1.0, 0.0]));
    want.set_style(ring, Style::new().stroke(gold).stroke_width(Px(2.0)));
    want.use_material(ring, Some("orbit"));
    let disc = want.add_to(top, Shape::disc([0.0; 3], Px(3.0))).unwrap();
    want.set_property(disc, "fill", "var(--accent, red)").unwrap();

    assert_eq!(root, top);
    let (a, b): (Vec<_>, Vec<_>) = (built.walk().collect(), want.walk().collect());
    assert_eq!(a, b);
    for n in a {
        assert_eq!(built.shape(n), want.shape(n));
        assert_eq!(built.transform(n), want.transform(n));
        assert_eq!(built.name(n), want.name(n));
        assert_eq!(built.classes(n), want.classes(n), "{n:?}");
        assert_eq!(built.style(n), want.style(n));
        assert_eq!(built.material_of(n), want.material_of(n));
    }
    assert!(matches!(built.style(disc).unwrap().fill, Some(Paint::Var { .. })));
}

#[test]
fn scene_nodes_take_handlers_their_clicks_and_presses_bubble_up_their_groups() {
    use crate::document::view3d::scene::NodeState;
    use crate::document::view3d::{Camera, Color, World};
    use crate::document::{Button, Input, Pointer, SceneEvent};

    let mut doc = Document::from_html(
        "scene.html",
        r#"<body style="margin:0"><div id="v" style="width:200px;height:100px"></div><div id="ui"></div></body>"#,
    );
    let root = doc.element_by_id("ui").unwrap();
    let view = doc.element_by_id("v").unwrap();
    let mut ui = Ui::mount(&mut doc, root).unwrap();
    doc.set_camera(view, Camera::look_at([0.0, 0.0, 10.0], [0.0; 3]));
    let seen: Rc<RefCell<Vec<&str>>> = Rc::default();
    let over = Rc::new(Cell::new(false));
    let (s, s2, s3, o) = (seen.clone(), seen.clone(), seen.clone(), over.clone());
    scene! { &mut ui, &mut doc, view;
        arm @ group(hover:fill = "gold", on:hover = move |_, on| o.set(on)) {
            ball @ sphere([0.0; 3], World(0.6), fill = "white", active:fill = Color::from_hex(0xff0000),
                on:press = move |_, e| {
                    assert!(matches!(e.kind, EventKind::Scene { event: SceneEvent::Press { .. }, .. }));
                    s.borrow_mut().push("press");
                })
        } => s2.borrow_mut().push("arm clicked")
        sphere([3.0, 0.0, 0.0], World(0.6), fill = "white") => |_doc| s3.borrow_mut().push("other clicked")
    }
    let vp = Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    };
    let frame = |doc: &mut Document, ui: &mut Ui| {
        ui.update(doc);
        doc.update(vp);
    };
    frame(&mut doc, &mut ui);
    let at = Pointer::mouse(100.0, 50.0);
    doc.input(User::FIRST, Input::PointerMove(at));
    frame(&mut doc, &mut ui);
    assert!(doc.scene3d(view).unwrap().is(arm, NodeState::Hover));
    frame(&mut doc, &mut ui);
    assert!(over.get(), "on:hover runs at the update after the pointer came");
    let button = Button::Primary;
    doc.input(User::FIRST, Input::PointerDown { pointer: at, button });
    frame(&mut doc, &mut ui);
    assert!(doc.scene3d(view).unwrap().is(ball, NodeState::Active));
    doc.input(User::FIRST, Input::PointerUp { pointer: at, button });
    frame(&mut doc, &mut ui);
    assert_eq!(*seen.borrow(), ["press", "arm clicked"]);
    doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(190.0, 95.0)));
    frame(&mut doc, &mut ui);
    frame(&mut doc, &mut ui);
    assert!(!over.get());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    // A node taken out of the scene takes its handlers with it.
    let before = ui.counts().1;
    doc.scene3d_mut(view).unwrap().remove(arm);
    frame(&mut doc, &mut ui);
    assert_eq!(ui.counts().1, before - 2);
}

/// A row that holds an `if` and a list straight in it, not in an element of its own.
#[test]
fn a_lists_rows_keep_the_parts_in_them_where_they_are() {
    let (mut doc, mut ui) = mounted();
    let root = ui.root();
    let list = ui.var(vec![1u32, 2, 3]);
    let more = ui.var(true);
    let parts = ui.var(vec![7u32]);
    ui! { &mut ui, &mut doc, root; [more, parts]
        for n in list by *n {
            p { "row" text("{}", n.get()) }
            if more.get() {
                p { "more" text("{}", n.get()) }
                for part in parts by *part { p { "part" text("{}.{}", n.get(), part.get()) } }
            }
            p { "end" text("{}", n.get()) }
        }
        p { "last" }
    }
    let page = |doc: &Document| -> Vec<String> {
        let tree = doc.tree();
        let text = |n| {
            tree.descendants(n)
                .filter_map(|n| tree.node(n).text())
                .collect::<String>()
        };
        tree.children(root).map(text).filter(|t| !t.is_empty()).collect()
    };
    let want = |rows: &[u32], more: bool, parts: &[u32]| -> Vec<String> {
        let mut out = Vec::new();
        for n in rows {
            out.push(format!("row{n}"));
            if more {
                out.push(format!("more{n}"));
                out.extend(parts.iter().map(|p| format!("part{n}.{p}")));
            }
            out.push(format!("end{n}"));
        }
        out.push("last".to_owned());
        out
    };
    ui.update(&mut doc);
    assert_eq!(page(&doc), want(&[1, 2, 3], true, &[7]));
    // Added to, turned around, taken from, and changed inside, with the parts there, gone and back.
    for (rows, shown, inner) in [
        (vec![1, 2, 3, 4], true, vec![7]),
        (vec![4, 3, 2, 1], true, vec![7]),
        (vec![4, 1, 2], true, vec![8, 7]),
        (vec![2, 5, 4], false, vec![8]),
        (vec![5, 4, 2], true, vec![9, 8, 7]),
        (vec![], true, vec![9]),
        (vec![6, 1], true, vec![]),
        (vec![1, 6, 2], true, vec![3, 4]),
    ] {
        list.set(rows.clone());
        more.set(shown);
        parts.set(inner.clone());
        ui.update(&mut doc);
        assert_eq!(page(&doc), want(&rows, shown, &inner));
    }
}
