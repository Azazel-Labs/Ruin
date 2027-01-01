use super::*;
use crate::document::{Button, Pointer, Viewport};

fn viewport() -> Viewport {
    Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    }
}

const PAGE: &str = r#"<html><head><style>
        body { margin: 0 }
        div { height: 40px }
        .card { width: 60px; background: #ccc }
        .card:-ruin-drag { background: #888 }
        .zone { background: #eee }
        .zone:-ruin-drop { background: #cfc }
        .zone:-ruin-drop(active) { background: #0c0 }
    </style></head><body>
        <div class="card" id="card" draggable="true" drag-type="card" drag-value="7"></div>
        <div class="zone" id="cards" dropzone="card"></div>
        <div class="zone" id="images" dropzone="files .png image/jpeg"></div>
        <div id="plain"></div>
    </body></html>"#;

fn doc() -> Document {
    let mut doc = Document::from_html("drag.html", PAGE);
    doc.update(viewport());
    doc
}

fn id(doc: &Document, id: &str) -> NodeId {
    doc.element_by_id(id).unwrap()
}

fn center(doc: &Document, name: &str) -> (f32, f32) {
    let r = doc.element_rect(id(doc, name)).unwrap();
    (r.x + r.w / 2.0, r.y + r.h / 2.0)
}

fn has(doc: &Document, name: &str, state: ElementState) -> bool {
    doc.tree.node(id(doc, name)).state.contains(state)
}

/// The background `name` is painted with, in the last frame.
fn background(doc: &Document, name: &str) -> String {
    let style = doc.current().unwrap().styles.get(id(doc, name)).unwrap();
    format!("{:?}", style.background_color)
}

/// Updates, and checks the live frame against one built from scratch.
fn step(doc: &mut Document) {
    doc.update(viewport());
    let live = doc.current().unwrap().display_list.clone();
    let fresh = doc.frame(viewport()).display_list;
    assert_eq!(live, fresh);
}

fn mouse(doc: &mut Document, input: fn(Pointer) -> Input<'static>, (x, y): (f32, f32)) -> Response {
    doc.input(User::FIRST, input(Pointer::mouse(x, y)))
}

fn down(p: Pointer) -> Input<'static> {
    Input::PointerDown {
        pointer: p,
        button: Button::Primary,
    }
}

fn up(p: Pointer) -> Input<'static> {
    Input::PointerUp {
        pointer: p,
        button: Button::Primary,
    }
}

fn kinds(doc: &Document) -> Vec<(NodeId, EventKind)> {
    doc.events().iter().map(|e| (e.node, e.kind.clone())).collect()
}

/// The ids of `name`'s element children, in order.
fn order(doc: &Document, name: &str) -> Vec<String> {
    doc.tree
        .children(id(doc, name))
        .filter_map(|c| doc.attr(c, "id").map(str::to_string))
        .collect()
}

/// Drags element `what` from its middle and lets go at `to`, stepping frames between.
fn drag_to(doc: &mut Document, what: &str, to: (f32, f32)) {
    let from = center(doc, what);
    mouse(doc, Input::PointerMove, from);
    mouse(doc, down, from);
    mouse(doc, Input::PointerMove, (from.0, from.1 + 8.0));
    step(doc);
    mouse(doc, Input::PointerMove, to);
    step(doc);
    mouse(doc, up, to);
}

#[test]
fn a_move_target_takes_what_is_dropped_where_it_was_let_go() {
    let mut doc = Document::from_html(
        "move.html",
        r#"<style>body { margin: 0 } .list { width: 200px; min-height: 30px } .list div { height: 20px }
            .row { display: flex } .row div { width: 40px; height: 20px }</style>
            <div class="list" id="a" dropzone="t" drop-action="move"><p id="title">A</p>
              <div id="one" draggable="true" drag-type="t"></div><div id="two" draggable="true" drag-type="t"></div></div>
            <div class="list" id="b" dropzone="t" drop-action="move"><div id="three" draggable="true" drag-type="t"></div></div>
            <div class="row" id="r" dropzone="t" drop-action="move"><div id="four" draggable="true" drag-type="t"></div><div id="five" draggable="true" drag-type="t"></div></div>
            <div id="plain" dropzone="t" style="height: 30px"></div>"#,
    );
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    // Into another list, above the middle of the first card there: before it.
    let three = doc.drawn_rect(id(&doc, "three")).unwrap();
    drag_to(&mut doc, "two", (three.x + 10.0, three.y + 4.0));
    assert_eq!(order(&doc, "b"), ["two", "three"]);
    assert_eq!(doc.offset(id(&doc, "two")), None);
    step(&mut doc);
    // Below every card: after the last.
    let b = doc.drawn_rect(id(&doc, "b")).unwrap();
    drag_to(&mut doc, "three", (b.x + 10.0, b.bottom() - 1.0));
    step(&mut doc);
    drag_to(&mut doc, "one", (b.x + 10.0, b.bottom() - 1.0));
    assert_eq!(order(&doc, "b"), ["two", "three", "one"]);
    assert_eq!(order(&doc, "a"), ["title"], "the heading stays");
    step(&mut doc);
    // A list emptied of cards takes one after what else it holds.
    let a = doc.drawn_rect(id(&doc, "a")).unwrap();
    drag_to(&mut doc, "one", (a.x + 10.0, a.y + 2.0));
    assert_eq!(order(&doc, "a"), ["title", "one"]);
    step(&mut doc);
    // A row reads across: left of the second's middle, before it.
    let five = doc.drawn_rect(id(&doc, "five")).unwrap();
    drag_to(&mut doc, "one", (five.x + 5.0, five.y + 10.0));
    assert_eq!(order(&doc, "r"), ["four", "one", "five"]);
    step(&mut doc);
    // A target without the action only reports the drop.
    let plain = center(&doc, "plain");
    drag_to(&mut doc, "four", plain);
    assert_eq!(doc.dropped(User::FIRST).map(|(n, _)| n), Some(id(&doc, "plain")));
    assert_eq!(order(&doc, "r"), ["four", "one", "five"]);
    step(&mut doc);
}

#[test]
fn an_unknown_drop_action_is_an_error() {
    let doc = Document::from_html("bad.html", r#"<div dropzone="" drop-action="copy"></div>"#);
    let d = doc.diagnostics();
    assert_eq!(d.len(), 1, "{d:?}");
    assert_eq!(d[0].code, "unknown-drop-action");
}

#[test]
fn accept_lists() {
    let png = DragData::new(vec![DragItem::file("C:\\art\\Hero.PNG")]);
    assert_eq!(png.items[0].name, "Hero.PNG");
    assert_eq!(png.items[0].mime, "image/png");
    assert!(png.accepted_by(""));
    assert!(png.accepted_by("files"));
    assert!(png.accepted_by(".png"));
    assert!(png.accepted_by("image/*"));
    assert!(!png.accepted_by(".jpg, text"));
    assert!(!png.accepted_by("card"));
    // Hovered in a browser: the type, not the name, is known.
    let hovered = DragData::new(vec![DragItem::named_file("", "image/png")]);
    assert!(hovered.accepted_by(".jpg"));
    assert!(!hovered.accepted_by("text/*"));
    // Every item must be taken.
    let mixed = DragData::new(vec![DragItem::file("a.png"), DragItem::text("hi")]);
    assert!(!mixed.accepted_by("files"));
    assert!(mixed.accepted_by("files text"));
    assert!(!DragData::default().accepted_by(""));
    let card = DragData::new(vec![DragItem::custom("card", "7")]);
    assert!(card.accepted_by("Card") && !card.accepted_by("text/plain") && !card.accepted_by("files"));
}

#[test]
fn an_element_dragged_onto_a_target_that_takes_it_drops() {
    let mut doc = doc();
    doc.set_event_log(true);
    let (card, cards) = (id(&doc, "card"), id(&doc, "cards"));
    let from = center(&doc, "card");
    mouse(&mut doc, Input::PointerMove, from);
    mouse(&mut doc, down, from);
    // Within the threshold it's still a press.
    mouse(&mut doc, Input::PointerMove, (from.0 + 2.0, from.1));
    assert!(doc.drag(User::FIRST).is_none());
    step(&mut doc);
    let to = center(&doc, "cards");
    mouse(&mut doc, Input::PointerMove, to);
    let drag = doc.drag(User::FIRST).expect("dragging");
    assert_eq!(drag.source, DragSource::Element(card));
    assert_eq!(drag.target, Some(cards));
    assert_eq!(drag.data.items, vec![DragItem::custom("card", "7")]);
    assert!(has(&doc, "card", ElementState::DRAGGING));
    assert!(has(&doc, "cards", ElementState::DROP) && has(&doc, "cards", ElementState::DROP_ACTIVE));
    assert!(!has(&doc, "images", ElementState::DROP), "doesn't take cards");
    let (idle, card_idle) = (background(&doc, "images"), background(&doc, "card"));
    // The card follows the pointer.
    let o = doc.offset(card).unwrap();
    assert_eq!((o.x, o.y), (to.0 - from.0, to.1 - from.1));
    let drags: Vec<_> = kinds(&doc)
        .into_iter()
        .filter(|(_, k)| matches!(k, EventKind::DragStart | EventKind::DragEnter | EventKind::DragLeave))
        .collect();
    assert_eq!(drags, vec![(card, EventKind::DragStart), (cards, EventKind::DragEnter)]);
    step(&mut doc);
    assert_ne!(background(&doc, "cards"), idle, ":-ruin-drop(active) restyles");
    assert_eq!(background(&doc, "images"), idle);
    assert_ne!(background(&doc, "card"), card_idle, ":-ruin-drag restyles");
    // It's drawn over the page it moves across, as the user agent's style sheet has it.
    let raised = doc.current().unwrap().styles.get(card).unwrap();
    assert_eq!(raised.z_index, Some(i32::MAX));
    assert_eq!(raised.position, crate::style::computed::Position::Relative);
    let r = mouse(&mut doc, up, to);
    assert_eq!(r.outcome, KeyOutcome::Dropped(cards));
    assert!(doc.drag(User::FIRST).is_none());
    let (on, data) = doc.dropped(User::FIRST).unwrap();
    assert_eq!((on, data.items[0].value.as_str()), (cards, "7"));
    let events = kinds(&doc);
    assert!(
        events.contains(&(cards, EventKind::Drop { x: to.0, y: to.1 })),
        "{events:?}"
    );
    assert!(
        events.contains(&(card, EventKind::DragEnd { dropped: true })),
        "{events:?}"
    );
    assert!(
        !events.iter().any(|(_, k)| *k == EventKind::Activated),
        "a drop isn't a click"
    );
    assert_eq!(doc.offset(card), None, "back where it was");
    assert!(!has(&doc, "card", ElementState::DRAGGING));
    assert!(!has(&doc, "cards", ElementState::DROP));
    step(&mut doc);
    assert!(doc.dropped(User::FIRST).is_none(), "kept for one frame");
}

#[test]
fn a_press_that_doesnt_move_is_still_a_click() {
    let mut doc = doc();
    doc.set_event_log(true);
    let from = center(&doc, "card");
    mouse(&mut doc, Input::PointerMove, from);
    mouse(&mut doc, down, from);
    mouse(&mut doc, up, from);
    assert!(doc.drag(User::FIRST).is_none());
    assert!(
        kinds(&doc)
            .iter()
            .any(|(n, k)| *n == id(&doc, "card") && *k == EventKind::Release)
    );
}

#[test]
fn escape_calls_off_a_drag_and_puts_the_element_back() {
    let mut doc = doc();
    doc.set_event_log(true);
    let card = id(&doc, "card");
    let from = center(&doc, "card");
    let to = center(&doc, "cards");
    mouse(&mut doc, Input::PointerMove, from);
    mouse(&mut doc, down, from);
    mouse(&mut doc, Input::PointerMove, to);
    assert!(doc.drag(User::FIRST).is_some());
    let r = doc.input(
        User::FIRST,
        Input::Key(crate::document::KeyEvent::down("Escape", "Escape")),
    );
    assert!(r.taken);
    assert!(doc.drag(User::FIRST).is_none());
    assert_eq!(doc.offset(card), None);
    let events = kinds(&doc);
    assert!(
        events.contains(&(id(&doc, "cards"), EventKind::DragLeave)),
        "{events:?}"
    );
    assert!(
        events.contains(&(card, EventKind::DragEnd { dropped: false })),
        "{events:?}"
    );
    step(&mut doc);
    // Let go afterwards: no drop, no click.
    let r = mouse(&mut doc, up, to);
    assert_eq!(r.outcome, KeyOutcome::Ignored);
    assert!(doc.dropped(User::FIRST).is_none());
}

#[test]
fn only_the_last_drop_per_user_lasts_until_the_next_frame() {
    let mut doc = doc();
    let (x, y) = center(&doc, "images");
    let last = User::ALL[7];
    for (user, file) in [(last, "a.png"), (User::FIRST, "b.png"), (last, "c.png")] {
        let data = DragData::new(vec![DragItem::named_file(file, "image/png")]);
        let r = doc.input(
            user,
            Input::Drop {
                data: Some(&data),
                x,
                y,
            },
        );
        assert_eq!(r.outcome, KeyOutcome::Dropped(id(&doc, "images")));
    }
    assert_eq!(doc.dropped(last).unwrap().1.items[0].name, "c.png");
    assert_eq!(doc.dropped(User::FIRST).unwrap().1.items[0].name, "b.png");
    step(&mut doc);
    assert!(User::ALL.into_iter().all(|u| doc.dropped(u).is_none()));
}

#[test]
fn a_files_drag_from_the_system_lights_up_what_takes_it() {
    let mut doc = doc();
    doc.set_event_log(true);
    let images = id(&doc, "images");
    // A browser tells the type while it hovers, the name at the drop.
    let hover = DragData::new(vec![DragItem::named_file("", "image/png")]);
    let (x, y) = center(&doc, "plain");
    let r = doc.input(User::FIRST, Input::DragEnter { data: &hover, x, y });
    assert!(!r.taken, "nothing there takes it");
    let drag = doc.drag(User::FIRST).unwrap();
    assert_eq!(drag.source, DragSource::External);
    assert!(drag.data.has(DragKind::File));
    assert!(has(&doc, "images", ElementState::DROP));
    assert!(!has(&doc, "cards", ElementState::DROP));
    step(&mut doc);
    let (x, y) = center(&doc, "images");
    assert!(doc.input(User::FIRST, Input::DragOver { x, y }).taken);
    assert!(has(&doc, "images", ElementState::DROP_ACTIVE));
    step(&mut doc);
    let full = DragData::new(vec![DragItem::named_file("hero.png", "image/png")]);
    let r = doc.input(
        User::FIRST,
        Input::Drop {
            data: Some(&full),
            x,
            y,
        },
    );
    assert_eq!(r.outcome, KeyOutcome::Dropped(images));
    assert_eq!(doc.dropped(User::FIRST).unwrap().1.items[0].name, "hero.png");
    assert!(kinds(&doc).contains(&(images, EventKind::Drop { x, y })));
    assert!(!has(&doc, "images", ElementState::DROP));
    step(&mut doc);
}

#[test]
fn a_drag_that_isnt_taken_drops_nowhere() {
    let mut doc = doc();
    let text = DragData::new(vec![DragItem::text("hello")]);
    let (x, y) = center(&doc, "images");
    assert!(!doc.input(User::FIRST, Input::DragEnter { data: &text, x, y }).taken);
    assert!(!has(&doc, "images", ElementState::DROP));
    let r = doc.input(User::FIRST, Input::Drop { data: None, x, y });
    assert_eq!(r.outcome, KeyOutcome::Ignored);
    assert!(doc.dropped(User::FIRST).is_none());
    // A drop with no enter, from a host that only hears of drops.
    let jpg = DragData::new(vec![DragItem::file("/tmp/a.jpg")]);
    let r = doc.input(User::FIRST, Input::Drop { data: Some(&jpg), x, y });
    assert_eq!(r.outcome, KeyOutcome::Dropped(id(&doc, "images")));
    // Leaving takes the drag away.
    doc.input(User::FIRST, Input::DragEnter { data: &jpg, x, y });
    doc.input(User::FIRST, Input::DragLeave);
    assert!(doc.drag(User::FIRST).is_none() && !has(&doc, "images", ElementState::DROP));
    step(&mut doc);
}

#[test]
fn removing_a_dragged_element_ends_its_drag() {
    let mut doc = doc();
    let card = id(&doc, "card");
    let from = center(&doc, "card");
    mouse(&mut doc, Input::PointerMove, from);
    mouse(&mut doc, down, from);
    let to = center(&doc, "cards");
    mouse(&mut doc, Input::PointerMove, to);
    assert!(doc.drag(User::FIRST).is_some());
    doc.remove(card).unwrap();
    assert!(doc.drag(User::FIRST).is_none());
    assert!(!has(&doc, "cards", ElementState::DROP));
    step(&mut doc);
}
