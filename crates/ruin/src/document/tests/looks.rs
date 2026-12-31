//! Controls the app draws (`appearance: host(<name>)`): what it's told of them, its pointer on them, where it sees
//! them, and that nothing of them is painted, as a fresh frame has it.

use super::*;
use crate::document::{
    Behavior, Button, ControlTrack, ElementDef, Handled, HostControl, Input, KeyOutcome, LookChange, Pointed, Pointer,
    Pointing, User,
};
use crate::dom::ElementState;

const PAGE: &str = r#"<html><head><style>
    @property --lit { syntax: "<number>"; inherits: false; initial-value: 0 }
    @property --glow { syntax: "<color>"; inherits: false; initial-value: #000000 }
    body { margin: 0; font-size: 14px }
    #lever { appearance: host(brass-lever); position: absolute; left: 0; top: 200px; margin: 0; width: 200px; height: 20px;
             transition: --lit 100ms linear }
    #lever:hover { --lit: 1 }
    #go { appearance: host(big-button); --glow: #ff0000 }
    #go:active { --glow: #00ff00 }
    #arm { appearance: host(toggle) }
    #health { appearance: host(spine); display: block }
    .plain { appearance: auto !important }
    .off { display: none !important }
    .hid { visibility: hidden }
    .wide { width: 300px !important }
</style></head><body>
    <input id="lever" type="range" min="0" max="50" value="10">
    <button id="go"><b>Go</b></button> <input id="arm" type="checkbox">
    <div id="health" role="meter" aria-label="Health" aria-valuenow="40"></div>
    <button id="other">Other</button>
</body></html>"#;

const NAMES: [&str; 4] = ["brass-lever", "big-button", "toggle", "spine"];

fn kiosk() -> Document {
    let mut doc = Document::from_html("kiosk.html", PAGE);
    for name in NAMES {
        assert!(doc.claim_look(name));
    }
    doc.update(viewport());
    doc
}

fn id(doc: &Document, id: &str) -> NodeId {
    doc.element_by_id(id).unwrap()
}

fn is(doc: &Document, n: NodeId, state: ElementState) -> bool {
    doc.tree().node(n).state.contains(state)
}

/// What changed, by the elements' ids: `Err` for those gone.
fn changes(doc: &mut Document) -> Vec<Result<HostControl, NodeId>> {
    let changes = doc.take_look_changes().into_iter().map(|c| match c {
        LookChange::Drawn(c) => Ok(c),
        LookChange::Gone(n) => Err(n),
    });
    changes.collect()
}

fn one(doc: &mut Document) -> HostControl {
    let mut all = changes(doc);
    assert_eq!(all.len(), 1, "{all:?}");
    all.remove(0).unwrap()
}

#[test]
fn the_app_is_told_of_each_control_once_and_again_when_it_changes() {
    let mut doc = kiosk();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert!(doc.current().unwrap().diagnostics.is_empty());
    let all: Vec<HostControl> = changes(&mut doc).into_iter().map(Result::unwrap).collect();
    assert_eq!(all, doc.host_controls());
    let told: Vec<(&str, Option<f32>)> = all.iter().map(|c| (&*c.look, c.value)).collect();
    assert_eq!(
        told,
        [
            ("brass-lever", Some(0.2)),
            ("big-button", None),
            ("toggle", Some(0.0)),
            ("spine", Some(0.4))
        ]
    );
    let lever = id(&doc, "lever");
    assert_eq!(all[0].node, lever);
    assert_eq!(all[0].rect, Rect::new(0.0, 200.0, 200.0, 20.0));
    assert_eq!(all[0].shown, Some(all[0].rect));
    assert!(changes(&mut doc).is_empty());
    doc.update(viewport());
    assert!(changes(&mut doc).is_empty());

    assert!(doc.set_value(lever, "25").changed());
    doc.update(viewport());
    assert_eq!(one(&mut doc).value, Some(0.5));
    doc.set_class(lever, "wide", true);
    doc.update(viewport());
    assert_eq!(one(&mut doc).rect.w, 300.0);
    doc.set_class(lever, "hid", true);
    doc.update(viewport());
    assert_eq!(one(&mut doc).shown, None);
    doc.set_class(lever, "off", true);
    doc.update(viewport());
    assert_eq!(changes(&mut doc), [Err(lever)]);
    doc.set_class(lever, "off", false);
    doc.set_class(lever, "hid", false);
    doc.update(viewport());
    assert_eq!(one(&mut doc).node, lever);
    doc.set_class(lever, "plain", true);
    doc.update(viewport());
    assert_eq!(changes(&mut doc), [Err(lever)]);
    let go = id(&doc, "go");
    doc.remove(go).unwrap();
    doc.update(viewport());
    assert_eq!(changes(&mut doc)[0], Err(go));
    assert!(doc.host_control(go).is_none());
}

#[test]
fn a_claimed_look_is_not_painted_and_a_released_one_is_again() {
    let mut doc = Document::from_html("kiosk.html", PAGE);
    step(&mut doc, |_| {});
    let layout = |d: &Document| d.element_rect(id(d, "other"));
    let (drawn, place) = (doc.current().unwrap().display_list.cmds.len(), layout(&doc));
    for name in NAMES {
        step(&mut doc, |d| assert!(d.claim_look(name)));
    }
    let left = doc.current().unwrap().display_list.cmds.len();
    assert!(left < drawn, "{left} items of {drawn}");
    assert_eq!(layout(&doc), place);
    let [lever, go] = ["lever", "go"].map(|n| id(&doc, n));
    // What changes on a control the app draws changes nothing painted, nor does what's in it.
    let damage = step(&mut doc, |d| {
        d.set_value(lever, "40");
        d.point_on(User::FIRST, Some(go), (0.5, 0.5), Pointing::Move);
    });
    assert!(matches!(damage, Damage::None), "{damage:?}");
    step(&mut doc, |d| {
        d.insert_html(go, None, "<i style='background: red'>now</i>").unwrap();
    });
    step(&mut doc, |d| assert!(d.set_class(lever, "plain", true).changed()));
    step(&mut doc, |d| assert!(d.set_class(lever, "plain", false).changed()));
    step(&mut doc, |d| assert!(d.set_class(lever, "wide", true).changed()));
    for name in NAMES {
        step(&mut doc, |d| assert!(d.release_look(name)));
        assert!(!doc.look_claimed(name));
    }
    assert!(doc.current().unwrap().display_list.cmds.len() >= drawn);
}

#[test]
fn a_look_nobody_draws_is_a_warning_until_it_is_claimed() {
    let mut doc = Document::from_html("kiosk.html", PAGE);
    let warned = |d: &Document| {
        let all = &d.current().unwrap().diagnostics;
        all.iter().map(|d| (d.code, d.message.clone())).collect::<Vec<_>>()
    };
    doc.update(viewport());
    let all = warned(&doc);
    assert_eq!(all.len(), 4, "{all:?}");
    assert!(all.iter().all(|(code, _)| *code == "undrawn-look"));
    assert!(all[0].1.contains("`brass-lever`"), "{}", all[0].1);
    for name in ["brass-lever", "toggle", "spine"] {
        doc.claim_look(name);
    }
    doc.update(viewport());
    let all = warned(&doc);
    assert_eq!(all.len(), 1, "{all:?}");
    assert!(all[0].1.contains("`big-button`"), "{}", all[0].1);
    let help = doc.current().unwrap().diagnostics[0].help.clone().unwrap();
    assert!(help.contains("brass-lever, spine, toggle"), "{help}");
    assert_eq!(doc.frame(viewport()).diagnostics.len(), 1);
    let go = id(&doc, "go");
    doc.set_class(go, "plain", true);
    doc.update(viewport());
    assert!(warned(&doc).is_empty(), "{:?}", warned(&doc));
}

#[test]
fn an_aimed_pointer_works_controls_as_the_mouse_would() {
    let mut doc = kiosk();
    let [lever, go, arm, other] = ["lever", "go", "arm", "other"].map(|n| id(&doc, n));
    let u = User::FIRST;
    let press = Pointing::Press(Button::Primary);
    let release = Pointing::Release(Button::Primary);

    // The slider takes exactly what the app says, with no room for a thumb Ruin doesn't draw.
    let r = doc.point_on(u, Some(lever), (0.1, 0.5), press);
    assert!(r.taken);
    assert_eq!(r.outcome, KeyOutcome::Edited(lever));
    assert_eq!(doc.value(lever), Some("5"));
    assert!(is(&doc, lever, ElementState::ACTIVE) && is(&doc, lever, ElementState::HOVER));
    doc.point_on(u, Some(lever), (0.9, 0.5), Pointing::Move);
    assert_eq!(doc.value(lever), Some("45"));
    // Off it, the drag waits; the press is still the lever's.
    doc.point_on(u, Some(go), (0.2, 0.5), Pointing::Move);
    doc.point_on(u, None, (0.0, 0.0), Pointing::Move);
    assert_eq!(doc.value(lever), Some("45"));
    assert!(!is(&doc, go, ElementState::ACTIVE));
    doc.point_on(u, Some(lever), (2.0, 0.5), Pointing::Move);
    assert_eq!(doc.value(lever), Some("50"));
    doc.point_on(u, Some(lever), (1.0, 0.5), release);
    assert!(!is(&doc, lever, ElementState::ACTIVE));

    // A click is a release on what was pressed.
    doc.point_on(u, Some(go), (0.5, 0.5), press);
    assert!(is(&doc, go, ElementState::ACTIVE));
    assert_eq!(doc.focused(u), Some(go));
    assert_eq!(
        doc.point_on(u, Some(go), (0.5, 0.5), release).outcome,
        KeyOutcome::Activated(go)
    );
    doc.point_on(u, Some(go), (0.5, 0.5), press);
    assert_eq!(doc.point_on(u, None, (0.5, 0.5), release).outcome, KeyOutcome::Ignored);
    doc.point_on(u, Some(go), (0.5, 0.5), press);
    doc.point_on(u, Some(go), (0.5, 0.5), Pointing::Cancel);
    assert!(!is(&doc, go, ElementState::ACTIVE));

    doc.point_on(u, Some(arm), (0.5, 0.5), press);
    doc.point_on(u, Some(arm), (0.5, 0.5), release);
    assert_eq!(doc.checked(arm), Some(true));

    // The mouse at a point of the page is at that point again.
    let r = doc.element_rect(other).unwrap();
    doc.input(u, Input::PointerMove(Pointer::mouse(r.x + 4.0, r.y + 4.0)));
    assert!(is(&doc, other, ElementState::HOVER) && !is(&doc, arm, ElementState::HOVER));
}

#[test]
fn what_the_page_would_not_let_the_mouse_reach_takes_no_aim() {
    let mut doc = Document::from_html(
        "page",
        r#"<style>body { margin: 0 } .off { display: none } .hid { visibility: hidden }
             #list { height: 40px; overflow: auto } #list button { display: block; height: 30px }</style>
           <button id="a">A</button><button id="d" disabled>D</button>
           <div id="list"><button>1</button><button>2</button><button id="far">3</button></div>
           <div id="dialog" class="off" role="dialog" aria-modal="true"><button id="ok">OK</button></div>"#,
    );
    doc.update(viewport());
    let [a, d, far, dialog, ok] = ["a", "d", "far", "dialog", "ok"].map(|n| id(&doc, n));
    let click = |doc: &mut Document, n: NodeId| {
        doc.point_on(User::FIRST, Some(n), (0.5, 0.5), Pointing::Press(Button::Primary));
        let r = doc.point_on(User::FIRST, Some(n), (0.5, 0.5), Pointing::Release(Button::Primary));
        doc.update(viewport());
        r.outcome == KeyOutcome::Activated(n)
    };
    assert!(click(&mut doc, a));
    assert!(!click(&mut doc, d));
    assert!(!click(&mut doc, ok));
    // Scrolled out of sight, the app may still have it in reach.
    assert!(click(&mut doc, far));
    doc.set_class(a, "hid", true);
    doc.update(viewport());
    assert!(!click(&mut doc, a));
    doc.set_class(a, "hid", false);
    doc.set_class(dialog, "off", false);
    doc.update(viewport());
    assert!(!click(&mut doc, a));
    assert!(click(&mut doc, ok));
    doc.set_class(dialog, "off", true);
    doc.update(viewport());
    assert!(click(&mut doc, a));
}

/// Keeps where it was last held.
struct Knob;

impl Behavior for Knob {
    fn press(&self, doc: &mut Document, at: &Pointed) -> Handled {
        self.drag(doc, at)
    }

    fn drag(&self, doc: &mut Document, at: &Pointed) -> Handled {
        doc.set_attr(at.node, "at", Some(&format!("{:.2} {:.2}", at.across, at.down)));
        Handled::Taken
    }
}

#[test]
fn a_behavior_gets_the_fraction_the_app_says() {
    let mut doc = Document::from_html(
        "page",
        r#"<x-stick id="s" style="display: block; appearance: host(stick)"></x-stick>"#,
    );
    doc.define_element("x-stick", ElementDef::new().behavior(Knob)).unwrap();
    doc.claim_look("stick");
    doc.update(viewport());
    let s = id(&doc, "s");
    doc.point_on(User::FIRST, Some(s), (0.25, 0.75), Pointing::Press(Button::Primary));
    assert_eq!(doc.attr(s, "at"), Some("0.25 0.75"));
    doc.point_on(User::FIRST, Some(s), (1.0, 0.0), Pointing::Move);
    assert_eq!(doc.attr(s, "at"), Some("1.00 0.00"));
    doc.point_on(User::FIRST, None, (0.5, 0.5), Pointing::Move);
    assert_eq!(doc.attr(s, "at"), Some("1.00 0.00"));
}

#[test]
fn custom_properties_reach_the_app_part_way_through_a_transition() {
    let mut doc = kiosk();
    doc.set_time(0.0);
    doc.update(viewport());
    let [lever, go] = ["lever", "go"].map(|n| id(&doc, n));
    changes(&mut doc);
    assert_eq!(doc.custom_number(lever, "--lit"), Some(0.0));
    doc.point_on(User::FIRST, Some(lever), (0.2, 0.5), Pointing::Move);
    doc.update(viewport());
    changes(&mut doc);
    doc.set_time(0.05);
    doc.update(viewport());
    assert_eq!(one(&mut doc).node, lever);
    let lit = doc.custom_number(lever, "--lit").unwrap();
    assert!((lit - 0.5).abs() < 0.01, "{lit}");
    let c = doc.custom_color(go, "--glow").unwrap();
    assert_eq!((c.r, c.g), (1.0, 0.0));
    doc.point_on(User::FIRST, Some(go), (0.5, 0.5), Pointing::Press(Button::Primary));
    doc.update(viewport());
    let c = doc.custom_color(go, "--glow").unwrap();
    assert_eq!((c.r, c.g), (0.0, 1.0));
    assert_eq!(doc.custom_number(go, "--none"), None);
}

#[test]
fn arrows_anchored_boxes_and_screen_readers_find_a_control_where_the_app_sees_it() {
    let mut doc = Document::from_html(
        "page",
        r#"<style>body { margin: 0 } button { position: absolute; width: 40px; height: 20px }
             #a { left: 0; top: 0; appearance: host(k); anchor-name: --a } #b { left: 100px; top: 0 }
             #c { left: 0; top: 100px }
             #tip { position: fixed; position-anchor: --a; top: anchor(bottom); left: anchor(left); width: 40px;
                    height: 10px; background: red }</style>
           <button id="a">A</button><button id="b">B</button><button id="c">C</button><div id="tip"></div>"#,
    );
    doc.claim_look("k");
    doc.update(viewport());
    let [a, b, c, tip] = ["a", "b", "c", "tip"].map(|n| id(&doc, n));
    doc.focus(User::FIRST, Some(a), FocusFrom::Keyboard);
    assert_eq!(doc.focus_toward(User::FIRST, Key::Right), Some(b));
    let at = |doc: &Document, n| doc.drawn_rect(n).unwrap();
    assert_eq!(at(&doc, tip), Rect::new(0.0, 20.0, 40.0, 10.0));

    // Seen below C and to the right of B.
    let seen = Rect::new(300.0, 200.0, 80.0, 50.0);
    step(&mut doc, |d| d.place_control(a, Some(seen)));
    assert_eq!(at(&doc, tip), Rect::new(320.0, 250.0, 40.0, 10.0));
    assert_eq!(doc.focus_toward(User::FIRST, Key::Down), Some(c));
    assert_eq!(doc.focus_toward(User::FIRST, Key::Down), Some(a));
    assert_eq!(doc.focus_toward(User::FIRST, Key::Up), Some(c));
    let bounds = |doc: &Document| {
        let t = doc.access_tree(User::FIRST);
        t.get(a).unwrap().bounds
    };
    assert_eq!(bounds(&doc), Some(seen));
    // It keeps the place through a relayout, until it's put back.
    step(&mut doc, |d| {
        assert!(d.set_attr(b, "style", Some("width: 60px")).changed())
    });
    assert_eq!(at(&doc, tip).y, 250.0);
    step(&mut doc, |d| d.place_control(a, None));
    assert_eq!(at(&doc, tip), Rect::new(0.0, 20.0, 40.0, 10.0));
    assert_eq!(bounds(&doc), Some(Rect::new(0.0, 0.0, 40.0, 20.0)));
}

#[test]
fn a_track_and_a_page_make_a_lever() {
    let mut doc = kiosk();
    let lever = id(&doc, "lever");
    // Hinged at the origin, up at 0 and pulled 90° toward the player at 1.
    let track = ControlTrack::Arc {
        pivot: [0.0; 3],
        axis: [0.0, 1.0, 0.0],
        start: [0.0, 0.0, 10.0],
        degrees: 90.0,
    };
    let grab = track.point((0.5, 0.5));
    let eye = [100.0, 0.0, 0.0];
    let dir = [grab[0] - eye[0], grab[1] - eye[1], grab[2] - eye[2]];
    let at = track.at(eye, dir, (0.2, 0.5));
    doc.point_on(User::FIRST, Some(lever), at, Pointing::Press(Button::Primary));
    assert_eq!(doc.value(lever), Some("25"));
}
