use super::*;
use crate::document::{Input, Pointer, User};

const U: User = User::FIRST;
const PAGE: &str =
    "<style>body {margin:0} button {display:block; width:50px; height:20px} button:hover {width:90px}</style>
<button id='a'>A</button><button id='b'>B</button>";

fn width(d: &Document, id: &str) -> f32 {
    d.element_rect(d.element_by_id(id).unwrap()).unwrap().w
}

fn reloaded(old: &Document, page: &str) -> Document {
    let mut new = Document::from_html("page.html", page);
    new.keep_state_from(old);
    new
}

#[test]
fn a_replacement_page_keeps_host_settings_and_the_active_field() {
    let mut doc = Document::from_html("page.html", "<input id='q'>");
    doc.set_scrollbar_width(12.);
    doc.update(viewport());
    let q = doc.element_by_id("q").unwrap();
    doc.focus(U, Some(q), FocusFrom::Script);
    doc.input(U, Input::Text("Ada"));
    doc.replace_page(Document::from_html("page.html", "<p>Search</p><input id='q'>"));
    let q = doc.element_by_id("q").unwrap();
    doc.update(viewport());
    assert_eq!(doc.scrollbar_width(), 12.);
    assert_eq!(doc.focused(U), Some(q));
    assert_eq!(doc.value(q), Some("Ada"));
    let live = doc.current().unwrap().display_list.clone();
    assert_eq!(live, doc.frame(viewport()).display_list);
}

#[test]
fn consecutive_reloads_replay_only_pointers_that_did_not_move_or_leave() {
    let mut doc = Document::from_html("page.html", PAGE);
    doc.update(viewport());
    for user in User::ALL {
        doc.input(user, Input::PointerMove(Pointer::mouse(10.0, 30.0)));
    }
    let mut next = reloaded(&reloaded(&doc, PAGE), PAGE);
    next.input(U, Input::PointerLeave(Pointer::mouse(10.0, 30.0)));
    next.input(User::ALL[4], Input::PointerMove(Pointer::mouse(10.0, 10.0)));
    next.update(viewport());
    for user in User::ALL {
        let expected = match user.number() {
            1 => None,
            5 => next.element_by_id("a"),
            _ => next.element_by_id("b"),
        };
        assert_eq!(next.hovered(user), expected, "{user:?}");
    }
    assert_eq!(next.update(viewport()), Damage::None);
    let fresh = next.frame(viewport());
    assert_eq!(next.current().unwrap().display_list, fresh.display_list);
}

#[test]
fn whats_under_a_mouse_that_hasnt_moved_is_hovered_in_a_reloaded_page() {
    let mut old = Document::from_html("page.html", PAGE);
    old.update(viewport());
    old.input(U, Input::PointerMove(Pointer::mouse(10.0, 30.0)));
    old.update(viewport());
    assert_eq!((width(&old, "a"), width(&old, "b")), (50.0, 90.0));

    // In the first frame it's drawn in, and what's there now, not what was.
    let mut new = reloaded(&old, PAGE);
    new.update(viewport());
    assert_eq!((width(&new, "a"), width(&new, "b")), (50.0, 90.0));
    let live = new.current().unwrap().display_list.clone();
    assert_eq!(live, new.frame(viewport()).display_list);
    let mut other = reloaded(&new, &PAGE.replace("height:20px", "height:40px"));
    other.update(viewport());
    assert_eq!((width(&other, "a"), width(&other, "b")), (90.0, 50.0));

    // It leaves as it would have.
    other.input(U, Input::PointerLeave(Pointer::mouse(10.0, 30.0)));
    other.update(viewport());
    assert_eq!(other.hovered(U), None);
    assert_eq!(width(&reloaded_and_shown(&other), "a"), 50.0);

    // Where the host says that it is before the first frame wins.
    let mut moved = reloaded(&old, PAGE);
    moved.input(U, Input::PointerMove(Pointer::mouse(10.0, 200.0)));
    moved.update(viewport());
    assert_eq!((width(&moved, "a"), width(&moved, "b")), (50.0, 50.0));
    let mut gone = reloaded(&old, PAGE);
    gone.input(U, Input::PointerLeave(Pointer::mouse(10.0, 30.0)));
    gone.update(viewport());
    assert_eq!((width(&gone, "a"), width(&gone, "b")), (50.0, 50.0));
}

fn reloaded_and_shown(old: &Document) -> Document {
    let mut new = reloaded(old, PAGE);
    new.update(viewport());
    new
}

#[test]
fn a_node_kept_from_before_a_reload_names_nothing_in_the_new_page() {
    let page = "<body><button id=play>Play</button><button id=quit>Quit</button></body>";
    let old = Document::from_html("page.html", page);
    let (play, quit) = (old.element_by_id("play").unwrap(), old.element_by_id("quit").unwrap());
    // With a heading above them, what's in the old `quit`'s place is `play`.
    let mut new = reloaded(&old, &page.replace("<body>", "<body><h1>Menu</h1>"));
    let now = new.element_by_id("play").unwrap();
    assert_eq!(now.index(), quit.index());
    assert!(new.set_text(quit, "Bye").failed() && new.set_text(play, "Bye").failed());
    assert!(
        new.tree()
            .descendants(now)
            .any(|n| new.tree().node(n).text() == Some("Play"))
    );
    // Nor when the page is the same.
    let mut same = reloaded(&old, page);
    assert!(same.set_text(quit, "Bye").failed());
}

#[test]
fn a_page_draws_the_same_however_many_were_loaded_before_it() {
    let page = "<style>i {display:inline-block; height:9px; width:random(element-shared, 5px, 90px)}
        b {display:inline-block; height:9px; width:random(5px, 90px)}</style><i></i><i></i><b></b><b></b>";
    let first = Document::from_html("page.html", page).frame(viewport()).display_list;
    for _ in 0..3 {
        assert_eq!(
            first,
            Document::from_html("page.html", page).frame(viewport()).display_list
        );
    }
}
