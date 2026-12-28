//! What leaves goes through its transition first: `display: none` and `visibility: hidden` with one of their own.

use super::*;
use crate::style::computed::{Display, Visibility};

fn page(rules: &str, body: &str) -> Document {
    Document::from_html(
        "leaving",
        &format!(
            "<style>body{{margin:0}}.t{{width:100px;height:20px;background:#28c}}{rules}</style>{body}\
             <div id='after' style='height:10px;background:#c82'></div>"
        ),
    )
}

/// Fades for a second, and is gone.
const LEAVE: &str = ".t{transition:opacity 1s linear,display 1s allow-discrete}.off{opacity:0;display:none}";

fn display(doc: &Document, id: &str) -> Option<Display> {
    let n = doc.element_by_id(id)?;
    Some(doc.current()?.styles.get(n)?.display)
}

/// Where what follows `id`'s box is: its height is there, or gone.
fn after(doc: &Document) -> f32 {
    let n = doc.element_by_id("after").unwrap();
    doc.current().unwrap().layout.box_of(n).unwrap().rect.y
}

fn opacity(doc: &Document, id: &str) -> f32 {
    let n = doc.element_by_id(id).unwrap();
    let t = (doc.transitions().iter()).find(|t| t.node == n && t.property == Animatable::Opacity);
    match t.map(|t| t.at(doc.time())) {
        Some(AnimatedValue::Opacity(v)) => v,
        _ => doc.current().unwrap().styles.get(n).unwrap().opacity,
    }
}

fn class(doc: &mut Document, id: &str, name: &str, on: bool) {
    let n = doc.element_by_id(id).unwrap();
    step(doc, |d| {
        d.set_class(n, name, on);
    });
}

#[test]
fn what_is_hidden_stays_until_its_transition_ends() {
    let mut doc = page(LEAVE, "<div class='t' id='a'><b id='in'>in it</b></div>");
    step(&mut doc, |_| {});
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    class(&mut doc, "a", "off", true);
    assert_eq!((display(&doc, "a"), after(&doc)), (Some(Display::Block), 20.0));
    assert!(doc.is_animating());
    step(&mut doc, |d| d.set_time(0.5));
    assert_eq!((opacity(&doc, "a"), after(&doc)), (0.5, 20.0));
    assert_eq!(display(&doc, "in"), Some(Display::Inline));
    step(&mut doc, |d| d.set_time(1.0));
    assert_eq!((display(&doc, "a"), after(&doc)), (Some(Display::None), 0.0));
    assert_eq!(display(&doc, "in"), None);
    assert!(!doc.is_animating());
    // Shown again, it's there at once.
    class(&mut doc, "a", "off", false);
    assert_eq!((display(&doc, "a"), after(&doc)), (Some(Display::Block), 20.0));
}

#[test]
fn what_is_shown_again_on_its_way_out_goes_back_from_there() {
    let rules = format!("{LEAVE}@starting-style{{.t{{opacity:0}}}}");
    let mut doc = page(&rules, "<div class='t' id='a'></div>");
    step(&mut doc, |_| {});
    step(&mut doc, |d| d.set_time(2.0));
    class(&mut doc, "a", "off", true);
    step(&mut doc, |d| d.set_time(2.25));
    class(&mut doc, "a", "off", false);
    assert_eq!(opacity(&doc, "a"), 0.75);
    step(&mut doc, |d| d.set_time(2.375));
    assert_eq!(opacity(&doc, "a"), 0.875);
    step(&mut doc, |d| d.set_time(4.0));
    assert_eq!((opacity(&doc, "a"), after(&doc)), (1.0, 20.0));
    // Hidden, and shown after it's gone, it starts from `@starting-style` again.
    class(&mut doc, "a", "off", true);
    step(&mut doc, |d| d.set_time(6.0));
    assert_eq!(after(&doc), 0.0);
    class(&mut doc, "a", "off", false);
    assert_eq!(opacity(&doc, "a"), 0.0);
}

#[test]
fn it_takes_allow_discrete_and_a_time() {
    for (transition, stays) in [
        ("display 1s", false),
        ("all 1s", false),
        ("opacity 1s allow-discrete", false),
        ("display 0s allow-discrete", false),
        ("none", false),
        ("all 1s allow-discrete", true),
        ("display 0s 1s allow-discrete", true),
        ("display 1s, opacity 2s; transition-behavior: allow-discrete", true),
    ] {
        let rules = format!(".t{{transition:{transition}}}.off{{display:none}}");
        let mut doc = page(&rules, "<div class='t' id='a'></div>");
        step(&mut doc, |_| {});
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        class(&mut doc, "a", "off", true);
        assert_eq!(after(&doc), if stays { 20.0 } else { 0.0 }, "{transition}");
        step(&mut doc, |d| d.set_time(0.99));
        assert_eq!(after(&doc), if stays { 20.0 } else { 0.0 }, "{transition}");
        step(&mut doc, |d| d.set_time(1.0));
        assert_eq!(after(&doc), 0.0, "{transition}");
    }
}

#[test]
fn a_transition_taken_away_takes_it_away() {
    let mut doc = page(
        &format!("{LEAVE}.still{{transition:none}}"),
        "<div class='t' id='a'></div>",
    );
    step(&mut doc, |_| {});
    class(&mut doc, "a", "off", true);
    step(&mut doc, |d| d.set_time(0.5));
    class(&mut doc, "a", "still", true);
    assert_eq!(after(&doc), 0.0);
    assert!(!doc.is_animating());
}

#[test]
fn what_it_holds_and_what_holds_it_leave_each_in_its_time() {
    let rules = ".t{transition:display 1s allow-discrete}.u{height:20px;transition:display 0.5s allow-discrete}\
                 .off,.off .u{display:none}";
    let mut doc = page(rules, "<div class='t' id='a'><div class='u' id='b'></div></div>");
    step(&mut doc, |_| {});
    class(&mut doc, "a", "off", true);
    assert_eq!(display(&doc, "b"), Some(Display::Block));
    step(&mut doc, |d| d.set_time(0.5));
    assert_eq!(
        (display(&doc, "a"), display(&doc, "b")),
        (Some(Display::Block), Some(Display::None))
    );
    step(&mut doc, |d| d.set_time(1.0));
    assert_eq!((display(&doc, "a"), display(&doc, "b")), (Some(Display::None), None));
}

#[test]
fn an_animation_in_it_goes_on_and_a_transition_in_it_starts() {
    let rules = "@keyframes turn{to{transform:translateX(100px)}}.u{height:20px;animation:turn 4s linear}\
                 .t{transition:display 1s allow-discrete}.v{width:50px;height:5px;transition:width 1s linear}\
                 .off{display:none}.off .v{width:10px}";
    let mut doc = page(
        rules,
        "<div class='t' id='a'><div class='u' id='b'></div><div class='v' id='c'></div></div>",
    );
    step(&mut doc, |_| {});
    step(&mut doc, |d| d.set_time(1.0));
    class(&mut doc, "a", "off", true);
    step(&mut doc, |d| d.set_time(1.5));
    let started = |doc: &Document, id: &str| {
        let n = doc.element_by_id(id).unwrap();
        doc.transitions().iter().find(|t| t.node == n).map(|t| t.start)
    };
    assert_eq!((started(&doc, "b"), started(&doc, "c")), (Some(0.0), Some(1.0)));
    step(&mut doc, |d| d.set_time(2.0));
    assert!(doc.transitions().is_empty());
}

#[test]
fn a_new_sheet_that_hides_it_lets_it_leave_too() {
    let mut doc = page(LEAVE, "<div class='t' id='a'>gone</div>");
    step(&mut doc, |_| {});
    step(&mut doc, |d| {
        d.set_stylesheet("more", "#a{display:none;opacity:0}");
    });
    assert_eq!((display(&doc, "a"), after(&doc)), (Some(Display::Block), 20.0));
    step(&mut doc, |d| d.set_time(0.5));
    assert_eq!((opacity(&doc, "a"), after(&doc)), (0.5, 20.0));
    step(&mut doc, |d| d.set_time(1.0));
    assert_eq!(after(&doc), 0.0);
}

#[test]
fn two_displays_switch_halfway() {
    let rules = ".t{transition:display 1s linear allow-discrete}.row{display:flex}\
                 .t i{display:block;width:10px;height:10px}";
    let mut doc = page(rules, "<div class='t' id='a' style='height:auto'><i></i><i></i></div>");
    step(&mut doc, |_| {});
    class(&mut doc, "a", "row", true);
    assert_eq!(after(&doc), 20.0);
    step(&mut doc, |d| d.set_time(0.49));
    assert_eq!(after(&doc), 20.0);
    step(&mut doc, |d| d.set_time(0.5));
    assert_eq!(after(&doc), 10.0);
    // Back again, from the one it's in.
    class(&mut doc, "a", "row", false);
    step(&mut doc, |d| d.set_time(0.9));
    assert_eq!(after(&doc), 10.0);
    step(&mut doc, |d| d.set_time(1.0));
    assert_eq!(after(&doc), 20.0);
    // To `none` on its way: from the one it's in, until the end.
    class(&mut doc, "a", "row", true);
    step(&mut doc, |d| d.set_time(1.2));
    let n = doc.element_by_id("a").unwrap();
    step(&mut doc, |d| {
        d.set_attr(n, "style", Some("height:auto;display:none"));
    });
    step(&mut doc, |d| d.set_time(2.1));
    assert_eq!(after(&doc), 20.0);
    step(&mut doc, |d| d.set_time(2.2));
    assert_eq!(after(&doc), 0.0);
}

#[test]
fn what_turns_invisible_is_visible_until_the_end() {
    let rules = ".t{transition:opacity 1s linear,visibility 1s}.off{opacity:0;visibility:hidden}";
    let mut doc = page(rules, "<div class='t' id='a'><b id='in'>in it</b></div>");
    step(&mut doc, |_| {});
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let seen = |doc: &Document, id: &str| {
        let n = doc.element_by_id(id).unwrap();
        doc.current().unwrap().styles.get(n).unwrap().visibility == Visibility::Visible
    };
    class(&mut doc, "a", "off", true);
    step(&mut doc, |d| d.set_time(0.9));
    assert!(seen(&doc, "a") && seen(&doc, "in"));
    step(&mut doc, |d| d.set_time(1.0));
    assert!(!seen(&doc, "a") && !seen(&doc, "in"));
    class(&mut doc, "a", "off", false);
    assert!(seen(&doc, "a") && seen(&doc, "in"));
}

#[test]
fn what_turns_visible_waits_for_its_delay_alone() {
    let rules = ".t{visibility:hidden;transition:visibility 1s 1s}.on{visibility:visible}";
    let mut doc = page(rules, "<div class='t' id='a'></div>");
    step(&mut doc, |_| {});
    class(&mut doc, "a", "on", true);
    let n = doc.element_by_id("a").unwrap();
    let seen = |doc: &Document| doc.current().unwrap().styles.get(n).unwrap().visibility;
    assert_eq!(seen(&doc), Visibility::Hidden);
    step(&mut doc, |d| d.set_time(1.0));
    assert_eq!(seen(&doc), Visibility::Visible);
}

#[test]
fn boxes_close_up_when_it_has_left() {
    let rules = format!("{LEAVE}.t{{transition:opacity 1s linear,display 1s allow-discrete,-ruin-layout 1s linear}}");
    let mut doc = page(&rules, "<div class='t' id='a'></div><div class='t' id='b'></div>");
    step(&mut doc, |_| {});
    class(&mut doc, "a", "off", true);
    step(&mut doc, |d| d.set_time(1.0));
    let b = doc.element_by_id("b").unwrap();
    let glides = |doc: &Document| {
        let t = doc
            .transitions()
            .iter()
            .find(|t| t.node == b && t.property == Animatable::Place)?;
        Some(t.at(doc.time()))
    };
    assert_eq!(glides(&doc), Some(AnimatedValue::Place([0.0, 20.0, 0.0, 0.0])));
    step(&mut doc, |d| d.set_time(1.5));
    assert_eq!(glides(&doc), Some(AnimatedValue::Place([0.0, 10.0, 0.0, 0.0])));
    step(&mut doc, |d| d.set_time(2.0));
}
