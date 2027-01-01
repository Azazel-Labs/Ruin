use super::*;
use crate::document::{FocusFrom, User};

const U: User = User::FIRST;

const MENU: &str = r#"
    <style>
        .menu { display: none }
        .menu.open { display: block }
        button:focus { background: red }
    </style>
    <button id="play">Play</button>
    <div id="menu" class="menu"><button id="resume">Resume</button></div>
"#;

#[test]
fn pending_focus_is_rechecked_for_each_user_in_one_update() {
    let mut doc = Document::from_html("deferred_focus.html", MENU);
    let (play, resume) = (doc.element_by_id("play").unwrap(), doc.element_by_id("resume").unwrap());
    step(&mut doc, |_| {});
    step(&mut doc, |d| {
        for u in User::ALL {
            d.focus(u, Some(play), FocusFrom::Keyboard);
        }
    });
    step(&mut doc, |d| {
        d.set_class(play, "changed", true);
        for u in User::ALL.into_iter().rev() {
            assert!(d.focus(u, Some(resume), FocusFrom::Keyboard).changed());
        }
        d.focus(U, None, FocusFrom::Script);
    });
    for u in User::ALL {
        assert_eq!(doc.focused(u), (u != U).then_some(play));
    }
    assert!(doc.deferred_focus.is_empty());
}

#[test]
fn a_menu_shown_in_the_same_frame_takes_the_focus() {
    let mut doc = Document::from_html("deferred_focus.html", MENU);
    let (menu, resume) = (doc.element_by_id("menu").unwrap(), doc.element_by_id("resume").unwrap());
    step(&mut doc, |_| {});
    // Hidden and styled: no focus.
    assert!(!doc.focus(U, Some(resume), FocusFrom::Keyboard).changed());
    assert_eq!(doc.focused(U), None);
    // Shown by a change not yet styled: the focus goes there now and stays once the update shows it.
    step(&mut doc, |d| {
        assert!(d.set_class(menu, "open", true).changed());
        assert!(d.focus(U, Some(resume), FocusFrom::Keyboard).changed());
        assert_eq!(d.focused(U), Some(resume));
    });
    assert_eq!(doc.focused(U), Some(resume));
    assert!(doc.is_focusable(resume));
}

#[test]
fn a_focus_the_update_leaves_hidden_goes_back() {
    let mut doc = Document::from_html("deferred_focus.html", MENU);
    let (play, menu, resume) = (
        doc.element_by_id("play").unwrap(),
        doc.element_by_id("menu").unwrap(),
        doc.element_by_id("resume").unwrap(),
    );
    step(&mut doc, |d| {
        assert!(d.focus(U, Some(play), FocusFrom::Keyboard).changed());
    });
    // A change that doesn't show the menu: the focus comes back to Play in the same update.
    step(&mut doc, |d| {
        assert!(d.set_class(menu, "closing", true).changed());
        assert!(d.focus(U, Some(resume), FocusFrom::Keyboard).changed());
    });
    assert_eq!(doc.focused(U), Some(play));
    // Moved on before the update: nothing to put back.
    step(&mut doc, |d| {
        assert!(d.set_class(menu, "closing", false).changed());
        assert!(d.focus(U, Some(resume), FocusFrom::Keyboard).changed());
        assert!(d.focus(U, None, FocusFrom::Script).changed());
    });
    assert_eq!(doc.focused(U), None);
}
