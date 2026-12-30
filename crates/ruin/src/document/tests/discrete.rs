use super::*;
use crate::document::{FocusFrom, Key, KeyOutcome, User};

const VP: Viewport = Viewport {
    width: 350.0,
    height: 260.0,
    auto_height: false,
};
const STROKE: &str = r#"<style>
body {margin:14px;background:white;font-size:24px}
#p {-webkit-text-fill-color:transparent;-webkit-text-stroke:2px red;
    transition:-webkit-text-stroke-width 1s linear .25s allow-discrete}
#p.on {-webkit-text-stroke-width:6px}
#own {-webkit-text-stroke-width:1px} #inherit {-webkit-text-stroke-width:inherit;font-size:12px}
#p::before {content:'Generated'} #cut {width:90px;overflow:hidden;white-space:nowrap;text-overflow:ellipsis}
</style><body><div id='p'>Parent <span id='inherit'>Inherited</span><span id='own'>Own</span>
<div>Nested <button>Button</button><input value='Input'></div><div id='cut'>Clipped words</div></div></body>"#;

fn image_at_width(doc: &mut Document, html: &str, width: f32) {
    let frame = doc.current().unwrap().clone();
    assert_eq!(frame.display_list, doc.frame(VP).display_list);
    let mut still = Document::from_html("static", html);
    still.set_attr(
        still.element_by_id("p").unwrap(),
        "style",
        Some(&format!(
            "transition:none;animation:none;-webkit-text-stroke-width:{width}px"
        )),
    );
    let expected = still.frame(VP);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert!(still.diagnostics().is_empty(), "{:?}", still.diagnostics());
    assert_eq!(doc.render(&frame, 1.0), still.render(&expected, 1.0));
}

#[test]
fn discrete_width_transition_repaints_only_at_switch_and_inherits_through_controls() {
    let mut doc = Document::from_html("transition", STROKE);
    doc.update(VP);
    doc.set_class(doc.element_by_id("p").unwrap(), "on", true);
    doc.update(VP);
    for (time, width, changed) in [
        (0.1, 2.0, false),
        (0.749, 2.0, false),
        (0.75, 6.0, true),
        (0.9, 6.0, false),
    ] {
        doc.set_time(time);
        let damage = doc.update(VP);
        assert_eq!(damage != Damage::None, changed, "time {time}: {damage:?}");
        image_at_width(&mut doc, STROKE, width);
    }
    doc.set_time(1.3);
    doc.update(VP);
    image_at_width(&mut doc, STROKE, 6.0);
    assert!(doc.transitions().is_empty());
}

#[test]
fn ordinary_width_changes_immediately_but_running_tracks_keep_their_original_timing() {
    let mut doc = Document::from_html("normal", &STROKE.replace("allow-discrete", "normal"));
    doc.update(VP);
    let p = doc.element_by_id("p").unwrap();
    doc.set_class(p, "on", true);
    doc.update(VP);
    assert!(doc.transitions().is_empty());
    image_at_width(&mut doc, STROKE, 6.0);

    let mut doc = Document::from_html("cancel", STROKE);
    doc.update(VP);
    let p = doc.element_by_id("p").unwrap();
    doc.set_class(p, "on", true);
    doc.update(VP);
    image_at_width(&mut doc, STROKE, 2.0);
    doc.set_attr(p, "style", Some("transition-behavior:normal"));
    doc.update(VP);
    assert_eq!(doc.transitions().len(), 1);
    image_at_width(&mut doc, STROKE, 2.0);
    doc.set_attr(p, "style", Some("transition:all 0s normal"));
    doc.update(VP);
    assert_eq!(doc.transitions().len(), 1);
    doc.set_time(0.75);
    doc.update(VP);
    image_at_width(&mut doc, STROKE, 6.0);
    doc.set_attr(p, "style", Some("transition:none"));
    doc.update(VP);
    assert!(doc.transitions().is_empty());
    image_at_width(&mut doc, STROKE, 6.0);
}

#[test]
fn discrete_width_keyframes_use_delay_direction_fill_and_keep_live_text_edits() {
    let html = STROKE.replace("</style>", "@keyframes width {from {-webkit-text-stroke-width:0} to {-webkit-text-stroke-width:8px}} #p {animation:width 2s linear .5s 2 alternate both}</style>");
    let mut doc = Document::from_html("keyframes", &html);
    doc.update(VP);
    for (time, width) in [
        (0.0, 0.0),
        (0.5, 0.0),
        (1.49, 0.0),
        (1.5, 8.0),
        (2.5, 8.0),
        (3.49, 8.0),
        (3.51, 0.0),
        (4.5, 0.0),
    ] {
        doc.set_time(time);
        doc.update(VP);
        image_at_width(&mut doc, &html, width);
    }
    // A new paragraph must sample the retained animation rather than the underlying width.
    doc.set_text(doc.element_by_id("inherit").unwrap(), "Changed");
    doc.update(VP);
    image_at_width(&mut doc, &html.replace("Inherited", "Changed"), 0.0);
}

#[test]
fn width_keyframes_survive_pause_importance_and_variable_shorthands() {
    let html = r#"<style>body{margin:20px;background:white;font-size:28px}
    @keyframes width {from{-webkit-text-stroke:var(--a)}to{-webkit-text-stroke:var(--b)}}
    #p {--a:0 red;--b:8px red;-webkit-text-stroke-color:red;-webkit-text-fill-color:transparent;animation:width 2s linear infinite}
    #p.pause {animation-play-state:paused} #p.block {-webkit-text-stroke-width:1px!important}
    </style><body><div id='p'>Text <span>Inherited</span></div></body>"#;
    let mut doc = Document::from_html("pause", html);
    doc.update(VP);
    let p = doc.element_by_id("p").unwrap();
    doc.set_time(1.2);
    doc.update(VP);
    image_at_width(&mut doc, html, 8.0);
    doc.set_class(p, "pause", true);
    doc.update(VP);
    doc.set_time(10.0);
    doc.update(VP);
    image_at_width(&mut doc, html, 8.0);
    doc.set_class(p, "block", true);
    doc.update(VP);
    image_at_width(&mut doc, html, 1.0);
    doc.set_class(p, "block", false);
    doc.update(VP);
    image_at_width(&mut doc, html, 8.0);
    doc.set_class(p, "pause", false);
    doc.update(VP);
    doc.set_time(11.0);
    doc.update(VP);
    image_at_width(&mut doc, html, 0.0);
}

#[test]
fn expired_width_keyframes_restore_underlying_inherited_geometry() {
    let html = STROKE.replace("</style>", "@keyframes width {from {-webkit-text-stroke-width:1px} to {-webkit-text-stroke-width:8px}} #p {animation:width 1s linear}</style>");
    let mut doc = Document::from_html("expired width", &html);
    doc.update(VP);
    for (time, width) in [(0.0, 1.0), (0.5, 8.0), (1.0, 2.0)] {
        doc.set_time(time);
        doc.update(VP);
        image_at_width(&mut doc, &html, width);
    }
    assert!(doc.transitions().is_empty());
}

#[test]
fn directional_route_transitions_sample_the_input_clock_and_explicit_inheritance() {
    for (name, key) in [
        ("nav-up", Key::Up),
        ("nav-right", Key::Right),
        ("nav-down", Key::Down),
        ("nav-left", Key::Left),
    ] {
        let html = format!(
            "<style>body{{margin:0}} #router{{{name}:#near;transition:{name} 1s linear allow-discrete}} #router.on{{{name}:#far}} #a{{{name}:inherit}}</style><div id='router'><button id='a'>A</button></div><button id='near'>Near</button><button id='far'>Far</button>"
        );
        let mut doc = Document::from_html("routes", &html);
        doc.update(VP);
        let root = doc.element_by_id("router").unwrap();
        let a = doc.element_by_id("a").unwrap();
        doc.set_class(root, "on", true);
        doc.update(VP);
        for (time, target) in [(0.49, "near"), (0.5, "far"), (1.1, "far")] {
            doc.focus(User::FIRST, Some(a), FocusFrom::Keyboard);
            doc.update(VP);
            doc.set_time(time);
            // Input consumes the current clock even before the next frame update.
            let expected = doc.element_by_id(target).unwrap();
            assert_eq!(
                doc.key_down(User::FIRST, key, Modifiers::NONE),
                KeyOutcome::Focused(expected)
            );
            doc.update(VP);
            let frame = doc.current().unwrap().clone();
            assert_eq!(frame.display_list, doc.frame(VP).display_list);
        }
    }
}

#[test]
fn route_keyframes_switch_without_a_transition_and_respect_importance() {
    let html = r#"<style>
    @keyframes route {from{nav-right:#near}to{nav-right:#far}}
    #a{animation:route 2s linear infinite} #a.block{nav-right:#near!important}
    </style><button id='a'>A</button><button id='near'>Near</button><button id='far'>Far</button>"#;
    let mut doc = Document::from_html("route keyframes", html);
    doc.update(VP);
    let a = doc.element_by_id("a").unwrap();
    for (time, blocked, name) in [
        (0.9, false, "near"),
        (1.0, false, "far"),
        (1.2, true, "near"),
        (1.4, false, "far"),
        (2.1, false, "near"),
    ] {
        doc.set_time(time);
        doc.set_class(a, "block", blocked);
        doc.focus(User::FIRST, Some(a), FocusFrom::Keyboard);
        doc.update(VP);
        assert_eq!(
            doc.key_down(User::FIRST, Key::Right, Modifiers::NONE),
            KeyOutcome::Focused(doc.element_by_id(name).unwrap())
        );
    }
}

#[test]
fn width_transition_reversal_uses_current_value_and_shortened_duration() {
    let html = STROKE.replace("1s linear .25s", "1s linear");
    let mut doc = Document::from_html("reverse", &html);
    doc.update(VP);
    let p = doc.element_by_id("p").unwrap();
    doc.set_class(p, "on", true);
    doc.update(VP);
    doc.set_time(0.8);
    doc.update(VP);
    image_at_width(&mut doc, &html, 6.0);
    doc.set_class(p, "on", false);
    doc.update(VP);
    image_at_width(&mut doc, &html, 6.0);
    for (time, width) in [(1.19, 6.0), (1.21, 2.0), (1.7, 2.0)] {
        doc.set_time(time);
        doc.update(VP);
        image_at_width(&mut doc, &html, width);
    }
}

#[test]
fn incompatible_shadow_and_filter_pairs_use_discrete_transitions_when_allowed() {
    let html = r#"<style>body{margin:30px;background:white} #p{width:70px;height:50px;background:blue;
    box-shadow:3px 2px 2px red;filter:blur(2px);transition:box-shadow 1s linear allow-discrete,filter 1s linear allow-discrete}
    #p.on{box-shadow:inset 5px 3px 2px green;filter:brightness(.5)}
    </style><body><div id='p'>Text</div></body>"#;
    let mut doc = Document::from_html("discrete pairs", html);
    doc.update(VP);
    doc.set_class(doc.element_by_id("p").unwrap(), "on", true);
    doc.update(VP);
    assert_eq!(doc.transitions().len(), 2);
    for time in [0.0, 0.49, 0.5, 0.9, 1.0] {
        doc.set_time(time);
        doc.update(VP);
        let frame = doc.current().unwrap().clone();
        assert_eq!(frame.display_list, doc.frame(VP).display_list);
        let mut still = Document::from_html("static pair", html);
        let p = still.element_by_id("p").unwrap();
        still.set_class(p, "on", time >= 0.5);
        still.set_attr(p, "style", Some("transition:none"));
        let expected = still.frame(VP);
        assert_eq!(doc.render(&frame, 1.0), still.render(&expected, 1.0), "time {time}");
    }
}
