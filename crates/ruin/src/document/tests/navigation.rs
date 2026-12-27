use super::*;
use crate::document::{FocusFrom, Key, KeyOutcome, User};

const U: User = User::FIRST;
const PAGE: &str = r#"<style>
body {margin:0} button, .target {position:absolute; width:50px; height:20px}
#a {left:60px;top:60px} #near {left:120px;top:60px}
#far {left:240px;top:60px} #ordinary {left:10px;top:10px}
:focus {background:red} .hidden {display:none} .invisible {visibility:hidden}
</style><button id='a'>A</button><button id='near'>Near</button>
<button id='far'>Far</button><div id='parent'><div class='target' id='ordinary'>Target</div></div>"#;

fn id(doc: &Document, name: &str) -> NodeId {
    doc.element_by_id(name).unwrap()
}

fn route(doc: &mut Document, css: &str) {
    step(doc, |d| d.set_stylesheet("route", css));
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}

fn focus(doc: &mut Document, user: User, name: &str) {
    let node = id(doc, name);
    step(doc, |d| {
        d.focus(user, Some(node), FocusFrom::Keyboard);
    });
}

fn blocked(node: NodeId, toward: Key, wall: bool) -> KeyOutcome {
    KeyOutcome::Blocked { node, toward, wall }
}

fn key(doc: &mut Document, user: User, key: Key) -> KeyOutcome {
    let mut out = KeyOutcome::Ignored;
    step(doc, |d| out = d.key_down(user, key, Modifiers::NONE));
    out
}

#[test]
fn directional_routes_override_geometry_and_resolve_live_ids() {
    let mut doc = Document::from_html("navigation", PAGE);
    for (property, direction) in [
        ("nav-up", Key::Up),
        ("nav-right", Key::Right),
        ("nav-down", Key::Down),
        ("nav-left", Key::Left),
    ] {
        for context in ["", " current", " root", " \"missing-frame\"", " \"_root\""] {
            route(&mut doc, &format!("#a {{{property}:#far{context}}}"));
            focus(&mut doc, U, "a");
            let far = id(&doc, "far");
            assert_eq!(key(&mut doc, U, direction), KeyOutcome::Focused(far));
        }
    }
    route(&mut doc, "#a {nav-right:#far}");
    let far = id(&doc, "far");
    step(&mut doc, |d| {
        d.set_attr(far, "id", Some("renamed"));
    });
    focus(&mut doc, U, "a");
    let near = id(&doc, "near");
    assert_eq!(key(&mut doc, U, Key::Right), KeyOutcome::Focused(near));
    step(&mut doc, |d| {
        d.set_attr(far, "id", Some("far"));
    });
    focus(&mut doc, U, "a");
    assert_eq!(key(&mut doc, U, Key::Right), KeyOutcome::Focused(far));
    step(&mut doc, |d| {
        d.remove(far).unwrap();
    });
    assert_eq!(doc.focused(U), None);
    focus(&mut doc, U, "a");
    assert_eq!(key(&mut doc, U, Key::Right), KeyOutcome::Focused(near));
}

#[test]
fn explicit_routes_skip_unavailable_targets_and_self_routes_hold_focus() {
    let mut doc = Document::from_html("navigation", PAGE);
    let far = id(&doc, "far");
    let near = id(&doc, "near");
    route(&mut doc, "#a {nav-right:#far}");
    for (attribute, value) in [("disabled", ""), ("class", "hidden"), ("class", "invisible")] {
        step(&mut doc, |d| {
            d.set_attr(far, attribute, Some(value));
        });
        focus(&mut doc, U, "a");
        assert_eq!(key(&mut doc, U, Key::Right), KeyOutcome::Focused(near));
        step(&mut doc, |d| {
            d.set_attr(far, attribute, None);
        });
    }
    // Negative tabindex excludes automatic navigation, but is a valid explicit target.
    step(&mut doc, |d| {
        d.set_attr(far, "tabindex", Some("-1"));
    });
    focus(&mut doc, U, "a");
    assert_eq!(key(&mut doc, U, Key::Right), KeyOutcome::Focused(far));
    route(&mut doc, "#a {nav-right:#a}");
    focus(&mut doc, U, "a");
    let a = id(&doc, "a");
    assert_eq!(key(&mut doc, U, Key::Right), blocked(a, Key::Right, true));
    assert_eq!(doc.focused(U), Some(a));
    doc.set_event_log(true);
    let response = doc.input(
        U,
        Input::Nav {
            key: Key::Right,
            down: true,
            shift: false,
        },
    );
    assert!(response.taken);
    assert!(doc.events().iter().all(|e| !matches!(e.kind, EventKind::Focused)));
    // A duplicate ID resolves only its first occurrence, even when that occurrence is disabled.
    step(&mut doc, |d| {
        d.set_attr(near, "id", Some("far"));
        d.set_attr(near, "disabled", Some(""));
    });
    route(&mut doc, "#a {nav-right:#far}");
    assert_ne!(key(&mut doc, U, Key::Right), KeyOutcome::Focused(far));
}

#[test]
fn ordinary_targets_keep_per_user_focus_until_blur_and_survive_reload() {
    let mut doc = Document::from_html("navigation", PAGE);
    let u2 = User::new(2).unwrap();
    route(&mut doc, "#a {nav-up:#ordinary}");
    focus(&mut doc, U, "a");
    focus(&mut doc, u2, "near");
    let ordinary = id(&doc, "ordinary");
    assert!(!doc.is_focusable(ordinary));
    assert_eq!(key(&mut doc, U, Key::Up), KeyOutcome::Focused(ordinary));
    assert_eq!(doc.focused(u2), Some(id(&doc, "near")));
    // Removing the route or a tabindex does not revoke the temporary directional focus.
    route(&mut doc, "#a {nav-up:auto}");
    step(&mut doc, |d| {
        d.set_attr(ordinary, "tabindex", Some("-1"));
    });
    step(&mut doc, |d| {
        d.set_attr(ordinary, "tabindex", None);
    });
    assert_eq!(doc.focused(U), Some(ordinary));
    let mut reload = Document::from_html("navigation", PAGE);
    reload.keep_state_from(&doc);
    step(&mut reload, |_| {});
    assert_eq!(reload.focused(U), Some(id(&reload, "ordinary")));
    assert_eq!(reload.focused(u2), Some(id(&reload, "near")));
    let parent = id(&reload, "parent");
    step(&mut reload, |d| {
        d.set_attr(parent, "class", Some("hidden"));
    });
    assert_eq!(reload.focused(U), None);
    assert_eq!(reload.focused(u2), Some(id(&reload, "near")));
    step(&mut reload, |d| {
        d.set_attr(parent, "class", None);
    });
    let ordinary = id(&reload, "ordinary");
    assert!(!reload.focus(U, Some(ordinary), FocusFrom::Script).changed());
    // Tab leaves an ordinary target without adding it to the Tab sequence.
    assert_eq!(key(&mut doc, U, Key::Tab), KeyOutcome::Focused(id(&doc, "a")));
    assert_eq!(key(&mut doc, U, Key::Tab), KeyOutcome::Focused(id(&doc, "near")));
}

#[test]
fn domains_do_not_resolve_targets_in_other_documents() {
    let domain = FocusDomain::new();
    let mut panel = Document::from_html("navigation", PAGE);
    let mut other = Document::from_html("other", "<button id='external'>Other</button>");
    panel.join_focus_domain(&domain);
    other.join_focus_domain(&domain);
    route(&mut panel, "#a {nav-right:#external root}");
    step(&mut other, |_| {});
    let u2 = User::new(2).unwrap();
    focus(&mut other, u2, "external");
    focus(&mut panel, U, "a");
    assert_eq!(key(&mut panel, U, Key::Right), KeyOutcome::Focused(id(&panel, "near")));
    assert_eq!(other.focused(U), None);
    assert_eq!(other.focused(u2), Some(id(&other, "external")));
}

#[test]
fn controls_keep_their_arrows_and_routes_reveal_scrolled_targets() {
    let mut doc = Document::from_html(
        "navigation",
        r#"<style>
        input {nav-right:#target} #scroll {height:40px;overflow:auto}
        #target {margin-top:200px;height:20px} #start {nav-down:#target}
        </style><input id='edit' value='abc'><input id='range' type='range' value='50'>
        <button id='start'>Start</button><div id='scroll'><div id='target'>Target</div></div>"#,
    );
    step(&mut doc, |_| {});
    focus(&mut doc, U, "edit");
    key(&mut doc, U, Key::Left);
    key(&mut doc, U, Key::Right);
    assert_eq!(doc.focused(U), Some(id(&doc, "edit")));
    focus(&mut doc, U, "range");
    assert!(matches!(key(&mut doc, U, Key::Right), KeyOutcome::Edited(_)));
    assert_eq!(doc.focused(U), Some(id(&doc, "range")));
    focus(&mut doc, U, "start");
    assert_eq!(key(&mut doc, U, Key::Down), KeyOutcome::Focused(id(&doc, "target")));
    assert!(doc.scroll_offset(id(&doc, "scroll")).1 > 0.0);
}

#[test]
fn routes_respect_application_keys_and_replaced_content() {
    let mut doc = Document::from_html(
        "navigation",
        r#"<style>
        #app {nav-down:#fallback;nav-up:#ordinary} #a {nav-down:#fallback}
        </style><button id='app' navkeys='app'>App</button><button id='a'>A</button>
        <canvas><div id='fallback'>Not rendered</div></canvas><div id='ordinary'>Ordinary</div>"#,
    );
    step(&mut doc, |_| {});
    focus(&mut doc, U, "app");
    assert_eq!(key(&mut doc, U, Key::Up), KeyOutcome::Pressed);
    assert_eq!(doc.focused(U), Some(id(&doc, "app")));
    focus(&mut doc, U, "a");
    assert_eq!(key(&mut doc, U, Key::Down), blocked(id(&doc, "a"), Key::Down, false));
    assert_eq!(doc.focused(U), Some(id(&doc, "a")));
}

const SETTINGS: &str = r#"<style>
body {margin:0} .row {display:flex; height:30px} .row > * {margin-left:100px; width:120px} .row > [type=radio] {width:20px} .row > [type=radio] + [type=radio] {margin-left:10px}
:focus {outline:2px solid red}
</style><div id='menu' navkeys='dpad'>
<div class='row'><input id='volume' type='range' min='0' max='10' value='5'></div>
<div class='row'><select id='quality'><option>Low</option><option id='mid' selected>Mid</option><option id='high'>High</option></select></div>
<div class='row'><input id='easy' type='radio' name='d' checked><input id='hard' type='radio' name='d'><input id='nightmare' type='radio' name='d'></div>
<div class='row'><input id='name' value='Wren'></div>
<div class='row'><input id='vsync' type='checkbox'></div>
<div class='row'><textarea id='notes'>a
b</textarea></div>
</div><input id='outside' type='range' min='0' max='10' value='5'>"#;

#[test]
fn a_dpad_menu_moves_up_and_down_past_its_controls() {
    let mut doc = Document::from_html("navigation", SETTINGS);
    step(&mut doc, |_| {});
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let [volume, quality, easy, hard, name, vsync, notes, outside] =
        ["volume", "quality", "easy", "hard", "name", "vsync", "notes", "outside"].map(|n| id(&doc, n));
    focus(&mut doc, U, "volume");
    // Left and Right work the slider; Up and Down move on and leave its value.
    assert_eq!(key(&mut doc, U, Key::Right), KeyOutcome::Edited(volume));
    assert_eq!(doc.range(volume).unwrap().3, 6.0);
    assert_eq!(key(&mut doc, U, Key::Down), KeyOutcome::Focused(quality));
    assert_eq!(doc.range(volume).unwrap().3, 6.0);
    // A closed drop-down steps its options on Left and Right.
    assert_eq!(key(&mut doc, U, Key::Right), KeyOutcome::Edited(quality));
    assert_eq!(doc.selected_option(quality), Some(id(&doc, "high")));
    assert_eq!(key(&mut doc, U, Key::Up), KeyOutcome::Focused(volume));
    assert_eq!(key(&mut doc, U, Key::Down), KeyOutcome::Focused(quality));
    assert_eq!(doc.selected_option(quality), Some(id(&doc, "high")));
    // A radio group is entered at its checked button, wherever the move lands; its check moves on Left and
    // Right alone.
    assert_eq!(key(&mut doc, U, Key::Down), KeyOutcome::Focused(easy));
    assert_eq!(key(&mut doc, U, Key::Right), KeyOutcome::Edited(hard));
    assert_eq!(doc.checked(hard), Some(true));
    assert_eq!(key(&mut doc, U, Key::Up), KeyOutcome::Focused(quality));
    assert_eq!(key(&mut doc, U, Key::Down), KeyOutcome::Focused(hard));
    assert_eq!(key(&mut doc, U, Key::Down), KeyOutcome::Focused(name));
    assert_eq!(doc.checked(hard), Some(true));
    // A one-line field gives up Up and Down; a checkbox toggles on Enter, a pad's confirm.
    assert_eq!(key(&mut doc, U, Key::Down), KeyOutcome::Focused(vsync));
    assert_eq!(key(&mut doc, U, Key::Enter), KeyOutcome::Edited(vsync));
    assert_eq!(doc.checked(vsync), Some(true));
    // Left and Right turn it off and on, and keep the focus on it.
    assert_eq!(key(&mut doc, U, Key::Left), KeyOutcome::Edited(vsync));
    assert_eq!(doc.checked(vsync), Some(false));
    assert_eq!(key(&mut doc, U, Key::Left), KeyOutcome::Pressed);
    assert_eq!((doc.focused(U), doc.checked(vsync)), (Some(vsync), Some(false)));
    assert_eq!(key(&mut doc, U, Key::Right), KeyOutcome::Edited(vsync));
    assert_eq!(doc.checked(vsync), Some(true));
    // A text area keeps its arrows for its lines.
    assert_eq!(key(&mut doc, U, Key::Down), KeyOutcome::Focused(notes));
    assert_eq!(key(&mut doc, U, Key::Up), KeyOutcome::Caret(notes));
    assert_eq!(doc.focused(U), Some(notes));
    // Past the last row, Up and Down stay put without moving the control.
    focus(&mut doc, U, "volume");
    assert_eq!(key(&mut doc, U, Key::Up), blocked(volume, Key::Up, true));
    assert_eq!(doc.focused(U), Some(volume));
    assert_eq!(doc.range(volume).unwrap().3, 6.0);
    // Outside the menu, a slider takes every arrow, as in a browser.
    focus(&mut doc, U, "outside");
    assert_eq!(key(&mut doc, U, Key::Up), KeyOutcome::Edited(outside));
    assert_eq!(doc.range(outside).unwrap().3, 6.0);
}

#[test]
fn a_dpad_move_off_any_control_enters_a_radio_group_at_its_checked_button() {
    let mut doc = Document::from_html(
        "navigation",
        r#"<style>body {margin:0} input {width:20px; height:20px; margin:4px}</style><div navkeys='dpad'>
<div style='text-align:right'><input id='box' type='checkbox'></div>
<div style='text-align:right'><input type='radio' name='s' id='s'><input type='radio' name='s' id='m' checked><input type='radio' name='s' id='l'></div></div>"#,
    );
    step(&mut doc, |_| {});
    focus(&mut doc, U, "box");
    let (m, l) = (id(&doc, "m"), id(&doc, "l"));
    // The nearest radio button below the checkbox is L; the group is entered at M, which is checked.
    assert_eq!(key(&mut doc, U, Key::Down), KeyOutcome::Focused(m));
    assert_eq!(key(&mut doc, U, Key::Right), KeyOutcome::Edited(l));
    assert_eq!(doc.checked(l), Some(true));
}

/// `-ruin-spatial-navigation-contain: contain`: what's inside comes before what's nearer outside, which is next once
/// nothing inside lies that way.
#[test]
fn a_container_is_searched_before_what_is_around_it() {
    let mut doc = Document::from_html(
        "navigation",
        r#"<style>body {margin:0} button {position:absolute; width:50px; height:20px; margin:0}
.panel {-ruin-spatial-navigation-contain:contain}
#left {left:0;top:0} #a {left:100px;top:0} #near {left:160px;top:0} #b {left:300px;top:40px} #far {left:400px;top:0}
</style><button id='left'>L</button><div id='panel' class='panel'><button id='a'>A</button><button id='b'>B</button></div>
<button id='near'>N</button><button id='far'>F</button>"#,
    );
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    step(&mut doc, |_| {});
    let [left, a, near, b, far] = ["left", "a", "near", "b", "far"].map(|n| id(&doc, n));
    focus(&mut doc, U, "left");
    assert_eq!(key(&mut doc, U, Key::Right), KeyOutcome::Focused(a));
    // Past what's nearer but outside, then out of the panel's end.
    assert_eq!(key(&mut doc, U, Key::Right), KeyOutcome::Focused(b));
    assert_eq!(key(&mut doc, U, Key::Right), KeyOutcome::Focused(far));
    // Back the way it came: out of the other side too.
    for back in [b, a, left] {
        assert_eq!(key(&mut doc, U, Key::Left), KeyOutcome::Focused(back));
    }
    // Without it, the nearest is next.
    step(&mut doc, |d| {
        let panel = id(d, "panel");
        d.set_attr(panel, "class", None);
    });
    focus(&mut doc, U, "a");
    assert_eq!(key(&mut doc, U, Key::Right), KeyOutcome::Focused(near));
}

#[test]
fn a_move_back_out_of_a_container_waits_for_what_is_inside() {
    let mut doc = Document::from_html(
        "navigation",
        r#"<style>body {margin:0} button {position:absolute; width:50px; height:20px; margin:0}
#panel {-ruin-spatial-navigation-contain:contain}
#out {left:100px;top:0} #b {left:160px;top:0} #a {left:0;top:0}
</style><button id='out'>O</button><div id='panel'><button id='a'>A</button><button id='b'>B</button></div>"#,
    );
    step(&mut doc, |_| {});
    let [a, b] = ["a", "b"].map(|n| id(&doc, n));
    focus(&mut doc, U, "out");
    assert_eq!(key(&mut doc, U, Key::Right), KeyOutcome::Focused(b));
    assert_eq!(key(&mut doc, U, Key::Left), KeyOutcome::Focused(a));
    assert_eq!(key(&mut doc, U, Key::Left), blocked(a, Key::Left, false));
    assert_eq!(doc.focused(U), Some(a));
}
