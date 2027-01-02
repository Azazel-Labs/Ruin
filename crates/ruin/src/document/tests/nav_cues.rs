//! Arrows with nowhere to go (`:nav-blocked`, `KeyOutcome::Blocked`), `navscope` walls, and the cues a host
//! plays sounds for.

use super::*;
use crate::document::{
    Button, Cue, CueKind, EventKind, FocusFrom, Input, Key, KeyEvent, KeyOutcome, PadButton, Pointer, User,
};
use crate::dom::ElementState;

const U: User = User::FIRST;
const PAGE: &str = r#"<style>
body {margin:0} button, input {position:absolute; width:50px; height:20px; margin:0}
#a {left:10px;top:10px} #b {left:70px;top:10px} #out {left:200px;top:10px} #check {left:10px;top:100px}
@keyframes shake { from { translate: -4px } to { translate: 0 } }
button:nav-blocked { animation: shake 1s }
#b:nav-blocked(right) { color: blue }
</style><div id='panel' navscope><button id='a'>A</button><button id='b'>B</button></div>
<button id='out'>Out</button><input id='check' type='checkbox'>"#;

fn page() -> Document {
    let mut doc = Document::from_html("nav-cues", PAGE);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc.set_event_log(true);
    doc.set_cues(true);
    doc.update(viewport());
    doc
}

fn id(doc: &Document, name: &str) -> NodeId {
    doc.element_by_id(name).unwrap()
}

fn focus(doc: &mut Document, name: &str) {
    let node = id(doc, name);
    step(doc, |d| {
        d.focus(U, Some(node), FocusFrom::Keyboard);
    });
}

fn state(doc: &Document, name: &str) -> ElementState {
    doc.tree.get(id(doc, name)).unwrap().state
}

fn cues(doc: &mut Document) -> Vec<CueKind> {
    doc.take_cues().map(|c| c.kind).collect()
}

fn blocked(doc: &Document) -> usize {
    doc.events()
        .iter()
        .filter(|e| matches!(e.kind, EventKind::NavBlocked { .. }))
        .count()
}

/// The last move found nowhere to go: the focus stays, the element matches `:nav-blocked` that way until the
/// focus moves, and one hit logs and cues once, however long the key repeats.
#[test]
fn arrows_with_nowhere_to_go_block_once_a_hit() {
    let mut doc = page();
    let (a, b) = (id(&doc, "a"), id(&doc, "b"));
    focus(&mut doc, "a");
    cues(&mut doc);
    let r = doc.input(U, Input::Key(KeyEvent::down("ArrowLeft", "ArrowLeft")));
    let hit = KeyOutcome::Blocked {
        node: a,
        toward: Key::Left,
        wall: true,
    };
    // In a `navscope`, a wall: taken.
    assert_eq!((r.taken, r.outcome), (true, hit));
    assert_eq!(doc.focused(U), Some(a));
    assert!(state(&doc, "a").contains(ElementState::NAV_BLOCKED_LEFT));
    assert!(!state(&doc, "a").contains(ElementState::NAV_BLOCKED_RIGHT));
    assert_eq!(blocked(&doc), 1);
    assert_eq!(cues(&mut doc), [CueKind::Blocked { toward: Key::Left }]);
    // The key held: still blocked, nothing new.
    for _ in 0..3 {
        let held = KeyEvent::down("ArrowLeft", "ArrowLeft").repeated(true);
        assert_eq!(doc.input(U, Input::Key(held)).outcome, hit);
    }
    assert_eq!(blocked(&doc), 1);
    assert!(cues(&mut doc).is_empty());
    // Pressed again: another hit.
    doc.input(U, Input::Key(KeyEvent::down("ArrowLeft", "ArrowLeft")));
    assert_eq!(cues(&mut doc), [CueKind::Blocked { toward: Key::Left }]);
    // Moving on clears it, and is a move.
    let r = doc.input(U, Input::Key(KeyEvent::down("ArrowRight", "ArrowRight")));
    assert_eq!(r.outcome, KeyOutcome::Focused(b));
    assert!(!state(&doc, "a").intersects(ElementState::NAV_BLOCKED));
    assert_eq!(cues(&mut doc), [CueKind::Move]);
    doc.update(viewport());
    // `:nav-blocked(right)` matches only blocked that way.
    let color = |doc: &Document| doc.current().unwrap().styles.get(b).unwrap().color;
    let plain = color(&doc);
    doc.input(U, Input::Key(KeyEvent::down("ArrowRight", "ArrowRight")));
    doc.update(viewport());
    assert_ne!(color(&doc), plain);
    assert!(state(&doc, "b").contains(ElementState::NAV_BLOCKED_RIGHT));
    // Another key clears it.
    doc.input(U, Input::Key(KeyEvent::down("ArrowLeft", "ArrowLeft")));
    assert!(!state(&doc, "b").intersects(ElementState::NAV_BLOCKED));
    doc.update(viewport());
    assert_eq!(doc.frame(viewport()).display_list, doc.current().unwrap().display_list);
}

/// Without a `navscope`, the arrows leave; at the page's edge the block isn't taken, for a host that scrolls
/// the page.
#[test]
fn navscope_walls_in_the_focus() {
    let mut doc = page();
    focus(&mut doc, "b");
    assert!(matches!(
        doc.key_down(U, Key::Right, Modifiers::NONE),
        KeyOutcome::Blocked { wall: true, .. }
    ));
    let panel = id(&doc, "panel");
    step(&mut doc, |d| {
        d.set_attr(panel, "navscope", None);
    });
    focus(&mut doc, "b");
    assert_eq!(
        doc.key_down(U, Key::Right, Modifiers::NONE),
        KeyOutcome::Focused(id(&doc, "out"))
    );
    let r = doc.input(U, Input::Key(KeyEvent::down("ArrowRight", "ArrowRight")));
    assert_eq!(
        (r.taken, r.outcome),
        (
            false,
            KeyOutcome::Blocked {
                node: id(&doc, "out"),
                toward: Key::Right,
                wall: false
            }
        )
    );
    // Tab still leaves a `navscope`.
    step(&mut doc, |d| {
        d.set_attr(panel, "navscope", Some(""));
    });
    focus(&mut doc, "b");
    assert_eq!(
        doc.key_down(U, Key::Tab, Modifiers::NONE),
        KeyOutcome::Focused(id(&doc, "out"))
    );
}

/// A d-pad held toward a wall moves along until it gets there, then cues the block once; what the repeats log
/// is the next frame's.
#[test]
fn held_pad_cues_the_wall_once() {
    let mut doc = page();
    let b = id(&doc, "b");
    focus(&mut doc, "a");
    cues(&mut doc);
    doc.set_time(0.0);
    doc.input(
        U,
        Input::Pad {
            button: PadButton::Right,
            down: true,
        },
    );
    assert_eq!(doc.focused(U), Some(b));
    assert_eq!(cues(&mut doc), [CueKind::Move]);
    for t in [0.45, 0.55, 0.65, 0.75] {
        doc.set_time(t);
        doc.update(viewport());
        if t == 0.45 {
            assert_eq!(blocked(&doc), 1, "the repeat's block is the frame's");
        }
    }
    assert_eq!(cues(&mut doc), [CueKind::Blocked { toward: Key::Right }]);
    assert!(state(&doc, "b").contains(ElementState::NAV_BLOCKED_RIGHT));
}

/// Each hit while blocked starts the shake again; the first starts it with the state.
#[test]
fn hits_restart_the_shake() {
    let mut doc = page();
    let a = id(&doc, "a");
    focus(&mut doc, "a");
    let start = |doc: &Document| doc.media.tracks.iter().find(|t| t.node == a).map(|t| t.start);
    doc.set_time(1.0);
    doc.key_down(U, Key::Left, Modifiers::NONE);
    doc.update(viewport());
    assert_eq!(start(&doc), Some(1.0));
    doc.set_time(1.5);
    doc.key_down(U, Key::Left, Modifiers::NONE);
    doc.update(viewport());
    assert_eq!(start(&doc), Some(1.5));
    // Restarted by hand too.
    doc.set_time(1.75);
    assert!(doc.restart_animations(a));
    doc.update(viewport());
    assert_eq!(start(&doc), Some(1.75));
}

/// What `::before` and `::after` play starts again with their element.
#[test]
fn restarting_an_element_restarts_its_pseudo_elements() {
    let mut doc = Document::from_html(
        "pseudo",
        "<style>@keyframes fade { from { opacity: 0 } to { opacity: 1 } }
        p::before, p::after { content: 'x'; display: block; animation: fade 4s } p::after { animation-delay: 1s }</style>
        <p id='p'>Text</p><p>Another</p>",
    );
    step(&mut doc, |_| {});
    let p = id(&doc, "p");
    let [Some(before), Some(after), ..] = doc.tree.generated(p) else {
        panic!("no boxes before and after");
    };
    let starts = |doc: &Document| {
        let of = |n| doc.media.tracks.iter().find(|t| t.node == n).map(|t| t.start);
        (of(before), of(after), doc.media.tracks.len())
    };
    assert_eq!(starts(&doc), (Some(0.0), Some(1.0), 4));
    step(&mut doc, |d| {
        d.set_time(2.0);
        assert!(d.restart_animations(p));
    });
    assert_eq!(starts(&doc), (Some(2.0), Some(3.0), 4));
    let others = doc.media.tracks.iter().filter(|t| t.node != before && t.node != after);
    assert_eq!(
        others.map(|t| t.start).fold(0.0, f64::max),
        1.0,
        "the other paragraph's go on"
    );
}

/// Clicks confirm and change; typing doesn't; an app's own cues queue in turn; off, nothing's kept.
#[test]
fn cues_follow_what_input_did() {
    let mut doc = page();
    let check = id(&doc, "check");
    cues(&mut doc);
    let at = Pointer::mouse(20.0, 105.0);
    doc.input(
        U,
        Input::PointerDown {
            pointer: at,
            button: Button::Primary,
        },
    );
    doc.input(
        U,
        Input::PointerUp {
            pointer: at,
            button: Button::Primary,
        },
    );
    assert_eq!(cues(&mut doc), [CueKind::Change]);
    focus(&mut doc, "a");
    doc.input(U, Input::Key(KeyEvent::down("Enter", "Enter")));
    doc.input(U, Input::Key(KeyEvent::down(" ", "Space")));
    doc.input(U, Input::Key(KeyEvent::up(" ", "Space")));
    assert_eq!(cues(&mut doc), [CueKind::Confirm, CueKind::Confirm]);
    doc.push_cue(Cue {
        user: U,
        node: check,
        kind: CueKind::Open,
    });
    assert_eq!(cues(&mut doc), [CueKind::Open]);
    doc.set_cues(false);
    doc.key_down(U, Key::Left, Modifiers::NONE);
    doc.set_cues(true);
    assert!(cues(&mut doc).is_empty());
}

/// A select opening and closing cues both.
#[test]
fn selects_cue_open_and_close() {
    let mut doc = Document::from_html(
        "select-cues",
        "<style>body{margin:0} select{position:absolute;left:0;top:0;width:80px;height:20px}</style>\
         <select id=s><option>One</option><option>Two</option></select>",
    );
    doc.set_cues(true);
    doc.update(viewport());
    let s = id(&doc, "s");
    doc.focus(U, Some(s), FocusFrom::Keyboard);
    doc.update(viewport());
    cues(&mut doc);
    doc.input(U, Input::Key(KeyEvent::down("Enter", "Enter")));
    doc.update(viewport());
    doc.input(U, Input::Key(KeyEvent::down("Escape", "Escape")));
    let got = cues(&mut doc);
    assert!(got.contains(&CueKind::Open) && got.contains(&CueKind::Close), "{got:?}");
}

#[test]
fn nav_blocked_takes_a_side() {
    let doc = Document::from_html("bad", "<style>a:nav-blocked(sideways) { color: red }</style><a>x</a>");
    assert!(
        doc.diagnostics().iter().any(|d| d.message.contains(":nav-blocked()")),
        "{:?}",
        doc.diagnostics()
    );
}
