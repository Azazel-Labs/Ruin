use super::*;
use crate::protocol::{Message, PointerEvent, PointerPhase};
use crate::{Canvas, Session};
use ruin::NodeId;

const PAGE: &str = r#"<body style="margin: 0">
<button id="go" style="width: 100px; height: 40px">Go</button>
<p id="note">Note</p>
<div style="height: 900px"></div>
<p id="low">Low</p>
</body>"#;

/// A pane 600 by 300: the panel docks down its right 380 pixels, the page shows to its left.
fn session() -> Session {
    let mut s = Session::new();
    s.message(
        &Message::Size {
            width: 600.0,
            height: 300.0,
            scale: 1.0,
        },
        0.0,
    );
    load(&mut s, PAGE);
    frame(&mut s, 0.0);
    s
}

fn load(s: &mut Session, html: &str) {
    s.message(
        &Message::Load {
            name: "inspect.html".into(),
            html: html.into(),
        },
        0.0,
    );
}

/// A frame as the playground draws one: the page's update, then the inspector's, over the pane.
fn frame(s: &mut Session, time: f64) -> Option<Damage> {
    let pane = s.pane;
    let page = s.page.as_mut().unwrap();
    let damage = page.update(pane.width, pane.height, time);
    let changed = !matches!(damage, Damage::None);
    page.doc.give_back_damage(damage);
    s.inspector.update(&mut page.doc, PageUpdate::when(changed), pane, None)
}

fn key(s: &mut Session, key: &str, down: bool, mods: u32) -> String {
    s.message(
        &Message::Key {
            user: 1,
            key: key.into(),
            code: format!("Key{}", key.to_uppercase()),
            down,
            mods,
            repeat: false,
            types: mods & 2 == 0,
        },
        0.0,
    )
    .unwrap()
}

fn pointer(s: &mut Session, phase: PointerPhase, (x, y): (f32, f32)) -> String {
    let event = PointerEvent {
        phase,
        kind: ruin::PointerKind::Mouse,
        id: 1,
        x,
        y,
        button: ruin::Button::Primary,
        pressure: 0.0,
        tilt: (0.0, 0.0),
        twist: 0.0,
        size: (1.0, 1.0),
        seconds: 0.0,
    };
    s.message(&Message::Pointer { user: 1, event }, 0.0).unwrap()
}

fn node(s: &Session, id: &str) -> NodeId {
    s.page.as_ref().unwrap().doc.element_by_id(id).unwrap()
}

/// A point in element `id` on the page, near its left, clear of the panel docked on the right.
fn middle(s: &Session, id: &str) -> (f32, f32) {
    let r = s.page.as_ref().unwrap().doc.element_rect(node(s, id)).unwrap();
    (r.x + 10.0, r.y + r.h / 2.0)
}

fn selected(s: &Session) -> Option<NodeId> {
    s.inspector.open().unwrap().panel.selected()
}

#[test]
fn its_keys_and_the_toolbar_open_and_close_it() {
    let mut s = session();
    // Ctrl+Shift+W, as natively.
    let reply = key(&mut s, "W", true, 3);
    assert!(s.inspector.is_open() && s.inspector.take_toggled());
    assert!(reply.contains("\"taken\":true"), "{reply}");
    key(&mut s, "W", false, 3);
    assert!(frame(&mut s, 0.1).is_some());
    // Alt+Shift+W, the browser's, closes it, and types nothing into the page.
    key(&mut s, "W", true, 5);
    key(&mut s, "W", false, 5);
    assert!(!s.inspector.is_open() && s.inspector.take_toggled());
    assert!(frame(&mut s, 0.2).is_none());
    // The toolbar's button.
    assert_eq!(s.message(&Message::Inspector(true), 0.3), None);
    assert!(s.inspector.is_open());
    s.message(&Message::Inspector(true), 0.3);
    assert!(s.inspector.is_open());
    // Escape stops picking first, then closes.
    key(&mut s, "Escape", true, 0);
    key(&mut s, "Escape", false, 0);
    assert!(s.inspector.is_open() && !s.inspector.picking());
    key(&mut s, "Escape", true, 0);
    assert!(!s.inspector.is_open());
}

#[test]
fn pointing_at_the_page_picks_and_the_page_gets_the_click_after() {
    let mut s = session();
    s.message(&Message::Inspector(true), 0.0);
    frame(&mut s, 0.0);
    assert!(s.inspector.picking(), "it opens picking");
    let go = middle(&s, "go");
    let reply = pointer(&mut s, PointerPhase::Move, go);
    assert!(reply.contains("\"cursor\":\"crosshair\""), "{reply}");
    assert_eq!(selected(&s), Some(node(&s, "go")));
    pointer(&mut s, PointerPhase::Down, go);
    let reply = pointer(&mut s, PointerPhase::Up, go);
    assert!(!reply.contains("activated"), "the pick is the inspector's: {reply}");
    assert!(!s.inspector.picking());
    frame(&mut s, 0.1);
    // Picked, the page takes its clicks again.
    pointer(&mut s, PointerPhase::Move, go);
    pointer(&mut s, PointerPhase::Down, go);
    let reply = pointer(&mut s, PointerPhase::Up, go);
    assert!(reply.contains("\"outcome\":\"activated\""), "{reply}");
}

#[test]
fn the_panel_takes_the_pointer_over_it() {
    let mut s = session();
    s.message(&Message::Inspector(true), 0.0);
    frame(&mut s, 0.0);
    frame(&mut s, 0.1);
    let reply = pointer(&mut s, PointerPhase::Move, (500.0, 150.0));
    assert!(reply.contains("\"taken\":true"), "{reply}");
    assert!(s.inspector.cursor().is_some());
    assert_eq!(s.page.as_ref().unwrap().doc.hovered(User::FIRST), None);
}

#[test]
fn picks_land_where_the_pane_is_scrolled_to() {
    let mut s = session();
    let low = middle(&s, "low");
    assert!(low.1 > 300.0, "below the pane: {low:?}");
    // The browser scrolls the pane; pointer positions are on the page, the overlay stays over the pane.
    s.message(
        &Message::Scroll {
            x: 0.0,
            y: low.1 - 150.0,
            shifted: 0.0,
        },
        0.0,
    );
    s.message(&Message::Inspector(true), 0.0);
    frame(&mut s, 0.0);
    pointer(&mut s, PointerPhase::Move, low);
    assert_eq!(selected(&s), Some(node(&s, "low")));
    // The panel is over the pane's right side wherever the page is scrolled to.
    pointer(&mut s, PointerPhase::Move, (500.0, low.1));
    assert!(s.inspector.cursor().is_some());
}

#[test]
fn editing_the_page_keeps_it_open_on_the_same_element() {
    let mut s = session();
    s.message(&Message::Inspector(true), 0.0);
    frame(&mut s, 0.0);
    let note = middle(&s, "note");
    pointer(&mut s, PointerPhase::Down, note);
    pointer(&mut s, PointerPhase::Up, note);
    assert_eq!(selected(&s), Some(node(&s, "note")));
    load(&mut s, &PAGE.replace("Note", "A longer note"));
    assert!(s.inspector.is_open());
    assert_eq!(selected(&s), Some(node(&s, "note")));
    assert!(frame(&mut s, 0.1).is_some());
    let shown = &s.inspector.open().unwrap().panel;
    assert_eq!(shown.selected(), Some(node(&s, "note")));
    // Markup with nothing where it was: nothing is picked.
    load(&mut s, "<body><p>Other</p></body>");
    assert_eq!(selected(&s), None);
    assert!(frame(&mut s, 0.2).is_some());
}

#[test]
fn the_overlay_draws_on_the_cpu_see_through_around_the_panel() {
    let mut s = session();
    s.message(&Message::Inspector(true), 0.0);
    let damage = frame(&mut s, 0.0).unwrap();
    let canvas = Canvas::new(600.0, (600.0, 300.0), 300.0, 1.0, crate::CPU_MAX_SIDE);
    let open = s.inspector.open_mut().unwrap();
    assert!(open.cpu_behind(&damage, 1.0));
    let image = open.draw_on_cpu(&canvas, &damage).unwrap();
    assert_eq!((image.width, image.height), (600, 300));
    let alpha = |x: u32, y: u32| image.pixels[((y * 600 + x) * 4 + 3) as usize];
    assert_eq!(alpha(10, 290), 0, "the page shows through");
    assert_eq!(alpha(590, 150), 255, "the panel is opaque");
    open.doc.give_back_damage(damage);
    // A frame that changes nothing draws nothing again.
    let damage = frame(&mut s, 0.0).unwrap();
    let open = s.inspector.open_mut().unwrap();
    assert!(!open.cpu_behind(&damage, 1.0), "{damage:?}");
}

/// The page hears how big the overlay is, in device pixels, and nothing while it is closed.
#[test]
fn the_overlay_says_how_big_it_is() {
    let mut s = session();
    s.message(&Message::Inspector(true), 0.0);
    frame(&mut s, 0.0);
    let canvas = Canvas::new(600.0, (600.0, 300.0), 300.0, 2.0, crate::CPU_MAX_SIDE);
    let json = crate::inspector_json(Some((&canvas, true)), None, &mut s.inspector);
    assert_eq!(
        json,
        "{\"width\":1200,\"height\":600,\"open\":true,\"perf\":false,\"recording\":false,\"animating\":false,\"changed\":true,\"opened\":null,\"saved\":[],\"error\":null}"
    );
    assert_eq!(crate::inspector_json(None, None, &mut s.inspector), "null");
    // The perf overlay alone draws over the page too.
    s.message(&Message::Inspector(false), 0.0);
    s.message(&Message::PerfOverlay(true), 0.0);
    frame(&mut s, 0.0);
    let json = crate::inspector_json(Some((&canvas, true)), None, &mut s.inspector);
    assert!(json.contains("\"open\":false,\"perf\":true"), "{json}");
}

/// A browser has no files to write: what Save saves goes to the page once, to download.
#[test]
fn what_is_saved_goes_to_the_page() {
    let mut s = session();
    s.message(&Message::PerfOverlay(true), 0.0);
    frame(&mut s, 0.0);
    let path = s.inspector.perf.save().expect("nothing is written");
    let name = path.display().to_string();
    assert!(name.starts_with("ruin-frames-"), "{name}");
    let canvas = Canvas::new(600.0, (600.0, 300.0), 300.0, 2.0, crate::CPU_MAX_SIDE);
    let mut json = || crate::inspector_json(Some((&canvas, true)), None, &mut s.inspector);
    let first = json();
    let start = crate::base64(b"RUIN");
    let start = &start[..5];
    assert!(
        first.contains(&format!("\"saved\":[{{\"name\":\"{name}\",\"data\":\"{start}")),
        "{first}"
    );
    assert!(json().contains("\"saved\":[]"), "told once");
}

#[test]
fn base64_pads_what_is_left_over() {
    for (bytes, text) in [
        ("", ""),
        ("f", "Zg=="),
        ("fo", "Zm8="),
        ("foo", "Zm9v"),
        ("foob", "Zm9vYg=="),
    ] {
        assert_eq!(crate::base64(bytes.as_bytes()), text);
    }
    assert_eq!(crate::base64(&[0xfb, 0xff, 0xfe]), "+//+");
}

/// The toolbar's Record to fix opens the inspector and records, and pressed again says what it recorded.
#[test]
fn record_to_fix_records_the_page_as_it_is_used() {
    let mut s = session();
    s.message(&Message::Record(true), 0.0);
    frame(&mut s, 0.0);
    frame(&mut s, 0.1);
    assert!(s.inspector.is_open() && s.inspector.is_recording());
    for i in 0..4 {
        let page = s.page.as_mut().unwrap();
        let note = page.doc.element_by_id("note").unwrap();
        page.doc.set_text(note, &format!("Note {i}"));
        frame(&mut s, 0.2 + f64::from(i) * 0.1);
    }
    s.message(&Message::Record(false), 1.0);
    for i in 0..4 {
        frame(&mut s, 1.0 + f64::from(i) * 0.1);
    }
    assert!(s.inspector.is_open() && !s.inspector.is_recording());
    assert!(!s.inspector.is_animating(), "it rests once it has said what it found");
}
