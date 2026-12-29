//! Dialogs and popovers: drawn over everything, whatever they're in; what they do to the focus; and what closes them.

use super::*;
use crate::document::{Button, Event, EventKind, Input, Modifiers, Pointer, Toward, User};
use crate::{Change, SetError};

const VP: Viewport = Viewport {
    width: 200.0,
    height: 200.0,
    auto_height: false,
};
const U: User = User::FIRST;

const PAGE: &str = r#"<html><head><style>
    body { margin: 0; background: white }
    button { position: absolute; width: 20px; height: 20px; padding: 0; border: 0; background: #00f }
    #clip { overflow: hidden; width: 30px; height: 30px; opacity: 0.5; transform: translateX(10px) }
    #over { position: fixed; z-index: 2147483647; left: 0; top: 0; width: 200px; height: 60px; background: #0f0 }
    dialog, [popover] { inset: 40px auto auto 40px; margin: 0; width: 60px; height: 60px; padding: 0; border: 0; background: #f00 }
    dialog::backdrop { background: rgb(0 0 0 / 50%) }
    </style></head><body>
    <button id="under" style="left: 0; top: 100px"></button>
    <div id="clip"><dialog id="d"><button id="no" style="display: none"></button><button id="ok" style="left: 0; top: 0"></button></dialog>
    <div id="p" popover><button id="in" style="left: 0; top: 40px"></button></div></div>
    <div id="over"></div>
    <button id="show" popovertarget="p" style="left: 0; top: 150px"></button>
    <button id="modal" commandfor="d" command="show-modal" style="left: 30px; top: 150px"></button>
    </body></html>"#;

fn page(html: &str) -> Document {
    let mut doc = Document::from_html("overlays.html", html);
    let quoted = |d: &Diagnostic| !d.message.contains("isn't quoted");
    let found: Vec<_> = doc
        .diagnostics()
        .into_iter()
        .filter(quoted)
        .map(|d| d.message.to_string())
        .collect();
    assert!(found.is_empty(), "{found:?}");
    doc.set_event_log(true);
    doc.update(VP);
    doc
}

fn id(doc: &Document, name: &str) -> NodeId {
    doc.element_by_id(name).unwrap()
}

/// Updates `doc`, which must then be as a fresh frame of it is.
fn settle(doc: &mut Document) -> Vec<EventKind> {
    let events = doc.events().iter().map(|e: &Event| e.kind.clone()).collect();
    doc.update(VP);
    let fresh = doc.frame(VP);
    let live = doc.current().unwrap();
    assert_eq!(live.layout.boxes.len(), fresh.layout.boxes.len());
    let (live, fresh) = (live.clone(), fresh);
    assert_eq!(doc.render(&live, 1.0).pixels, doc.render(&fresh, 1.0).pixels);
    events
}

fn pixel(doc: &mut Document, x: usize, y: usize) -> [u8; 3] {
    let frame = doc.current().unwrap().clone();
    let image = doc.render(&frame, 1.0);
    let at = 4 * (y * image.width as usize + x);
    [image.pixels[at], image.pixels[at + 1], image.pixels[at + 2]]
}

fn click(doc: &mut Document, x: f32, y: f32) -> Vec<EventKind> {
    let pointer = Pointer::mouse(x, y);
    let button = Button::Primary;
    doc.input(U, Input::PointerMove(pointer));
    doc.input(U, Input::PointerDown { pointer, button });
    doc.input(U, Input::PointerUp { pointer, button });
    settle(doc)
}

#[test]
fn a_modal_dialog_is_drawn_over_everything_on_its_backdrop() {
    let mut doc = page(PAGE);
    let d = id(&doc, "d");
    assert_eq!(pixel(&mut doc, 50, 50), [0, 255, 0]);
    assert_eq!(doc.show_modal(U, d), Change::Changed);
    assert_eq!(doc.show_modal(U, d), Change::Unchanged);
    settle(&mut doc);
    // Neither the box that clips it nor the one over that reaches it, and it isn't faded or moved.
    assert_eq!(doc.element_rect(d).unwrap(), Rect::new(40.0, 40.0, 60.0, 60.0));
    assert_eq!(pixel(&mut doc, 90, 50), [255, 0, 0]);
    // Its backdrop darkens the rest.
    assert_eq!(pixel(&mut doc, 150, 150), [128, 128, 128]);
    assert_eq!(pixel(&mut doc, 150, 20), [0, 128, 0]);
    // The backdrop is the dialog's, and what's under it isn't reached.
    assert_eq!(doc.hit_test(150.0, 150.0), Some(d));
    assert!(doc.is_modal(d) && doc.attr(d, "open").is_some());
    assert_eq!(doc.close_dialog(U, d, None), Change::Changed);
    assert_eq!(doc.close_dialog(U, d, None), Change::Unchanged);
    settle(&mut doc);
    assert_eq!(pixel(&mut doc, 50, 50), [0, 255, 0]);
    assert_eq!(pixel(&mut doc, 150, 150), [255, 255, 255]);
}

#[test]
fn a_modal_dialog_takes_every_users_focus_and_gives_it_back() {
    let mut doc = page(PAGE);
    let [d, under, ok, show] = ["d", "under", "ok", "show"].map(|n| id(&doc, n));
    let two = User::new(2).unwrap();
    doc.focus(U, Some(under), FocusFrom::Script);
    doc.focus(two, Some(show), FocusFrom::Script);
    settle(&mut doc);
    doc.show_modal(U, d);
    settle(&mut doc);
    // Past the button that isn't shown.
    assert_eq!((doc.focused(U), doc.focused(two)), (Some(ok), None));
    // Tab stays in it, for both.
    assert_eq!(doc.focus_next(U, Toward::Next), None);
    assert_eq!(doc.focused(U), Some(ok));
    assert_eq!(doc.focus_next(two, Toward::Next), Some(ok));
    assert!(!doc.focus(U, Some(under), FocusFrom::Script).changed());
    assert_eq!(doc.key_down(U, Key::Escape, Modifiers::NONE), KeyOutcome::Pressed);
    let events = settle(&mut doc);
    assert_eq!(
        events[events.len() - 3..],
        [EventKind::Cancel, EventKind::Toggle { open: false }, EventKind::Close]
    );
    assert_eq!((doc.focused(U), doc.focused(two)), (Some(under), Some(show)));
}

#[test]
fn opening_what_cant_be_opened_says_why() {
    let mut doc = page("<dialog id=d>d</dialog><dialog id=both popover>b</dialog><div id=p popover>p</div>");
    let [d, both, p] = ["d", "both", "p"].map(|n| id(&doc, n));
    let failed = Change::Failed;
    assert_eq!(doc.show_modal(U, p), failed(SetError::NotTaken));
    assert_eq!(doc.close_dialog(U, p, None), failed(SetError::NotTaken));
    assert_eq!(doc.show_popover(U, d, None), failed(SetError::NotTaken));
    assert_eq!(doc.hide_popover(U, d), failed(SetError::NotTaken));
    // Open in the page, it can't be opened over it, nor the other way round.
    assert_eq!(doc.show_dialog(U, d), Change::Changed);
    assert_eq!(doc.show_dialog(U, d), Change::Unchanged);
    assert_eq!(doc.show_modal(U, d), failed(SetError::Invalid));
    doc.close_dialog(U, d, None);
    doc.show_modal(U, d);
    assert_eq!(doc.show_dialog(U, d), failed(SetError::Invalid));
    doc.close_dialog(U, d, None);
    // One that's both is open as one of them at a time.
    assert_eq!(doc.show_popover(U, both, None), Change::Changed);
    assert_eq!(doc.show_popover(U, both, None), Change::Unchanged);
    assert_eq!(doc.show_modal(U, both), failed(SetError::Invalid));
    assert_eq!(doc.hide_popover(U, both), Change::Changed);
    assert_eq!(doc.hide_popover(U, both), Change::Unchanged);
    doc.show_modal(U, both);
    assert_eq!(doc.show_popover(U, both, None), failed(SetError::Invalid));
    doc.remove(both).unwrap();
    assert_eq!(doc.show_modal(U, both), failed(SetError::Gone));
    assert_eq!(doc.close_dialog(U, both, None), failed(SetError::Gone));
    assert_eq!(doc.show_popover(U, both, None), failed(SetError::Gone));
    assert_eq!(doc.hide_popover(U, both), failed(SetError::Gone));
    settle(&mut doc);
}

#[test]
fn closedby_says_what_closes_a_dialog() {
    for (by, escape, press) in [
        ("", true, false),
        ("none", false, false),
        ("closerequest", true, false),
        ("any", true, true),
    ] {
        let mut doc = page(PAGE);
        let d = id(&doc, "d");
        if !by.is_empty() {
            doc.set_attr(d, "closedby", Some(by));
        }
        doc.show_modal(U, d);
        settle(&mut doc);
        doc.key_down(U, Key::Escape, Modifiers::NONE);
        assert_eq!(!doc.is_modal(d), escape, "{by}: Escape");
        doc.show_modal(U, d);
        settle(&mut doc);
        // In it, then on its backdrop.
        click(&mut doc, 90.0, 90.0);
        assert!(doc.is_modal(d), "{by}");
        click(&mut doc, 150.0, 150.0);
        assert_eq!(!doc.is_modal(d), press, "{by}: a press outside");
    }
}

#[test]
fn a_button_shows_a_popover_and_hides_it() {
    let mut doc = page(PAGE);
    let [p, button] = ["p", "show"].map(|n| id(&doc, n));
    let events = click(&mut doc, 10.0, 160.0);
    assert!(doc.is_popover_open(p));
    assert!(events.contains(&EventKind::Toggle { open: true }) && events.contains(&EventKind::Activated));
    assert_eq!(pixel(&mut doc, 90, 50), [255, 0, 0]);
    // It keeps the focus where it was: nothing in it asks for it.
    assert_eq!(doc.focused(U), Some(button));
    // A press in it leaves it open, one on its button hides it.
    click(&mut doc, 90.0, 90.0);
    assert!(doc.is_popover_open(p));
    click(&mut doc, 10.0, 160.0);
    assert!(!doc.is_popover_open(p));
    // Shown again, a press anywhere else hides it, and so does Escape.
    click(&mut doc, 10.0, 160.0);
    click(&mut doc, 150.0, 190.0);
    assert!(!doc.is_popover_open(p));
    click(&mut doc, 10.0, 160.0);
    assert_eq!(doc.key_down(U, Key::Escape, Modifiers::NONE), KeyOutcome::Pressed);
    assert!(!doc.is_popover_open(p));
    assert_eq!(doc.key_down(U, Key::Escape, Modifiers::NONE), KeyOutcome::Ignored);
    // A manual one stays.
    doc.set_attr(p, "popover", Some("manual"));
    doc.show_popover(U, p, None);
    settle(&mut doc);
    click(&mut doc, 150.0, 190.0);
    doc.key_down(U, Key::Escape, Modifiers::NONE);
    assert!(doc.is_popover_open(p));
    // Until it isn't a popover.
    doc.set_attr(p, "popover", None);
    assert!(!doc.is_popover_open(p));
    settle(&mut doc);
}

#[test]
fn popovers_nest_and_a_dialog_closes_them() {
    let mut doc = page(
        r#"<div id=a popover><button id=ab popovertarget=b>b</button></div><div id=b popover>b</div><div id=c popover>c</div>
           <div id=h popover=hint>h</div><dialog id=d>d</dialog>"#,
    );
    let [a, ab, b, c, h, d] = ["a", "ab", "b", "c", "h", "d"].map(|n| id(&doc, n));
    let open = |doc: &Document| [a, b, c, h].map(|n| doc.is_popover_open(n));
    doc.show_popover(U, a, None);
    settle(&mut doc);
    doc.activate(U, ab);
    settle(&mut doc);
    assert_eq!(open(&doc), [true, true, false, false]);
    doc.show_popover(U, h, None);
    assert_eq!(open(&doc), [true, true, false, true]);
    // The lower one takes the one opened from it along.
    doc.hide_popover(U, a);
    assert_eq!(open(&doc), [false, false, false, true]);
    doc.show_popover(U, a, None);
    doc.show_popover(U, c, None);
    settle(&mut doc);
    assert_eq!(open(&doc), [false, false, true, false]);
    doc.show_modal(U, d);
    settle(&mut doc);
    assert_eq!(open(&doc), [false; 4]);
    // Taken off the page, it isn't over it.
    doc.remove(d).unwrap();
    settle(&mut doc);
    assert!(doc.show_popover(U, a, None).changed());
    settle(&mut doc);
}

#[test]
fn a_form_closes_its_dialog_with_its_buttons_value() {
    let mut doc = page(
        r#"<dialog id=d open><form method=dialog><input id=name required><button id=no formnovalidate value=no>No</button><button id=yes value=yes>Yes</button></form></dialog>"#,
    );
    let [d, name, no, yes] = ["d", "name", "no", "yes"].map(|n| id(&doc, n));
    doc.activate(U, yes);
    settle(&mut doc);
    // Nothing's in the field it asks for.
    assert!(doc.attr(d, "open").is_some());
    assert_eq!(doc.focused(U), Some(name));
    doc.set_value(name, "Ada");
    doc.activate(U, yes);
    settle(&mut doc);
    assert_eq!((doc.attr(d, "open"), doc.dialog_return_value(d)), (None, "yes"));
    doc.set_value(name, "");
    doc.show_modal(U, d);
    settle(&mut doc);
    doc.activate(U, no);
    settle(&mut doc);
    assert_eq!((doc.is_modal(d), doc.dialog_return_value(d)), (false, "no"));
    // Enter in the field is its first button's.
    doc.set_value(name, "Ada");
    doc.show_modal(U, d);
    settle(&mut doc);
    doc.close_dialog(U, d, Some(""));
    doc.show_modal(U, d);
    settle(&mut doc);
    assert_eq!(doc.focused(U), Some(name));
    doc.key_down(U, Key::Enter, Modifiers::NONE);
    assert_eq!((doc.is_modal(d), doc.dialog_return_value(d)), (false, "no"));
}

#[test]
fn a_command_of_the_pages_own_is_an_event() {
    let mut doc = page("<button id=b commandfor=t command=--spin>b</button><p id=t>t</p>");
    let [b, t] = ["b", "t"].map(|n| id(&doc, n));
    doc.activate(U, b);
    let spun = doc
        .events()
        .iter()
        .any(|e| e.node == t && matches!(&e.kind, EventKind::Custom { name, .. } if &**name == "--spin"));
    assert!(spun, "{:?}", doc.events());
}

#[test]
fn a_popover_goes_beside_what_opened_it() {
    let mut doc = page(
        r#"<html><head><style>
        body { margin: 0; background: white }
        button { position: absolute; top: 20px; width: 40px; height: 20px; padding: 0; border: 0 }
        [popover] { inset: auto; margin: 0; width: 60px; height: 30px; padding: 0; border: 0; background: #f00 }
        #p { position-area: bottom span-right }
        #q { position-anchor: auto; left: anchor(right); top: anchor(top); width: anchor-size(width) }
        #own { anchor-name: --own; position: absolute; left: 100px; top: 100px; width: 10px; height: 10px }
        #r { position-anchor: --own; position-area: bottom span-right }
        #plain { left: 5px; top: 6px }
         #none { position-anchor: none; position-area: bottom span-right }
         #normal { left: anchor(right, 7px); top: 0 }
        </style></head><body>
        <button id="a" style="left: 10px" popovertarget="p"></button>
        <button id="b" style="left: 80px" popovertarget="p"></button>
        <div id="own"></div>
        <div id="p" popover><button id="c" style="left: 0; top: 5px" popovertarget="q"></button><div id="q" popover></div></div>
        <div id="r" popover></div><div id="plain" popover></div><div id="none" popover></div><div id="normal" popover></div>
        </body></html>"#,
    );
    let [a, b, c, p, q, r, plain] = ["a", "b", "c", "p", "q", "r", "plain"].map(|n| id(&doc, n));
    let at = |doc: &Document, n| {
        let r = doc.drawn_rect(n).unwrap();
        (r.x, r.y, r.w)
    };
    click(&mut doc, 20.0, 30.0);
    settle(&mut doc);
    assert_eq!(at(&doc, p), (10.0, 40.0, 60.0));
    // One in it goes by the button in it.
    doc.show_popover(U, q, Some(c));
    settle(&mut doc);
    assert_eq!(at(&doc, q), (50.0, 45.0, 40.0));
    // Opened by another, it's there.
    doc.hide_popover(U, p);
    settle(&mut doc);
    doc.show_popover(U, p, Some(b));
    settle(&mut doc);
    assert_eq!(at(&doc, p), (80.0, 40.0, 60.0));
    // It goes along when what opened it moves.
    doc.set_attr(b, "style", Some("left: 60px"));
    settle(&mut doc);
    assert_eq!(at(&doc, p), (60.0, 40.0, 60.0));
    // An anchor of its own comes first, and one that isn't placed by an anchor stays where it is.
    doc.show_popover(U, r, Some(a));
    settle(&mut doc);
    assert_eq!(at(&doc, r), (100.0, 110.0, 60.0));
    doc.show_popover(U, plain, Some(a));
    settle(&mut doc);
    assert_eq!(at(&doc, plain), (5.0, 6.0, 60.0));
    // Without a `position-area`, it's asked for with `position-anchor: auto`.
    for (n, at_x) in [("none", 0.0), ("normal", 7.0)] {
        let n = id(&doc, n);
        doc.show_popover(U, n, Some(a));
        settle(&mut doc);
        assert_eq!(at(&doc, n).0, at_x);
    }
    // What opened it can go before it does.
    doc.show_popover(U, p, Some(a));
    doc.remove(a).unwrap();
    settle(&mut doc);
}
