//! What an app adds to a page: elements of its own (a hyphen in the name), the events it raises on them with
//! [`Document::emit`], and custom states that `:state()` matches. Each state change restyles as a fresh frame
//! has it.

use super::*;
use crate::document::events::EventKind;
use crate::document::focus::User;

const U: User = User::FIRST;

fn width(d: &Document, n: NodeId) -> f32 {
    d.element_rect(n).unwrap().w
}

const DIALS: &str = r#"<style>
    body { margin: 0 }
    my-dial { display: block; width: 10px; height: 10px; background: gray }
    my-dial:state(open) { width: 40px; background: teal }
    my-dial:state(open) > span { display: block; width: 7px; height: 2px }
    my-dial:not(:state(open)) + p { width: 25px }
    p { display: block; width: 50px; height: 4px; margin: 0 }
</style>
<my-dial id="a" steps="5"><span>x</span></my-dial><p id="after"></p>
<my-dial id="b"></my-dial>"#;

#[test]
fn custom_elements_and_their_attributes_check_clean() {
    let d = Document::from_html("dials.html", DIALS);
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
}

#[test]
fn custom_states_restyle_as_a_fresh_frame_does() {
    let mut d = Document::from_html("dials.html", DIALS);
    d.update(viewport());
    let [a, b, after] = ["a", "b", "after"].map(|n| d.element_by_id(n).unwrap());
    assert_eq!(width(&d, a), 10.0);
    assert_eq!(width(&d, after), 25.0);
    assert!(!d.has_custom_state(a, "open"));

    step(&mut d, |d| assert!(d.set_custom_state(a, "open", true).changed()));
    assert_eq!(width(&d, a), 40.0);
    assert_eq!(width(&d, b), 10.0);
    assert_eq!(width(&d, after), 50.0);
    assert!(d.has_custom_state(a, "open"));
    // Setting it again changes nothing.
    assert!(!d.set_custom_state(a, "open", true).changed());

    step(&mut d, |d| {
        assert!(d.set_custom_state(b, "open", true).changed());
        assert!(d.set_custom_state(a, "open", false).changed());
    });
    assert_eq!((width(&d, a), width(&d, b), width(&d, after)), (10.0, 40.0, 25.0));

    // A state of another name matches nothing here, and bad names are refused.
    step(&mut d, |d| assert!(d.set_custom_state(a, "busy", true).changed()));
    assert_eq!(width(&d, a), 10.0);
    assert!(!d.set_custom_state(a, "", true).changed());
    assert!(!d.set_custom_state(a, "two words", true).changed());
    assert!(!d.set_custom_state(a, "x)", true).changed());
}

#[test]
fn a_removed_element_takes_its_states_with_it() {
    let mut d = Document::from_html("dials.html", DIALS);
    d.update(viewport());
    let b = d.element_by_id("b").unwrap();
    step(&mut d, |d| assert!(d.set_custom_state(b, "open", true).changed()));
    step(&mut d, |d| d.remove(b).unwrap());
    assert!(d.tree.custom_states(b).is_empty());
}

#[test]
fn state_takes_one_name() {
    for bad in [":state()", ":state(a b)", ":state(1)"] {
        let d = Document::from_html(
            "bad.html",
            &format!("<style>my-dial{bad} {{ width: 1px }}</style><my-dial></my-dial>"),
        );
        assert!(!d.diagnostics().is_empty(), "{bad} took");
    }
}

#[test]
fn emit_logs_an_event_of_the_apps_own() {
    let mut d = Document::from_html("dials.html", DIALS);
    let a = d.element_by_id("a").unwrap();
    // With the log off nothing is kept.
    d.set_event_log(false);
    assert!(!d.emit(U, a, "dial-turn", "3"));
    d.set_event_log(true);
    assert!(d.emit(U, a, "dial-turn", "3"));
    // A name with no hyphen would read as one of Ruin's own; whitespace can't be written in `on:`.
    assert!(!d.emit(U, a, "turn", ""));
    assert!(!d.emit(U, a, "dial turn", ""));
    let span = d.tree.node(a).first_child().unwrap();
    let text = d.tree.node(span).first_child().unwrap();
    assert!(!d.emit(U, text, "dial-turn", ""));
    let events = d.events();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].node, a);
    match &events[0].kind {
        EventKind::Custom { name, detail } => assert_eq!((&**name, &**detail), ("dial-turn", "3")),
        other => panic!("{other:?}"),
    }
}
