use super::*;
use crate::protocol::Message;

const PAGE: &str = r#"<body>
<p id="score">0</p>
<div id="bar" style="height: 4px; background: url('a;b.png'); width: 10%"></div>
<ul id="log"></ul>
<span id="empty"></span>
<input id="name">
</body>"#;

fn session() -> Session {
    let mut s = Session::new();
    s.message(
        &Message::Load {
            name: "edits.html".into(),
            html: PAGE.into(),
        },
        0.0,
    );
    s.message(
        &Message::Size {
            width: 320.0,
            height: 200.0,
            scale: 1.0,
        },
        0.0,
    );
    s
}

fn edit(s: &mut Session, seq: u32, edit: Edit) -> Option<String> {
    s.message(&Message::Edit { seq, edit }, 0.0)
}

fn id(s: &str) -> Target {
    Target::Id(s.into())
}

fn page(s: &mut Session) -> &mut Page {
    s.page.as_mut().unwrap()
}

fn text_of(page: &Page, id: &str) -> String {
    let doc = &page.doc;
    let n = doc.element_by_id(id).unwrap();
    let mut out = String::new();
    for c in doc.tree().descendants(n) {
        if let Some(NodeKind::Text(t)) = doc.tree().get(c).map(|x| &x.kind) {
            out.push_str(t);
        }
    }
    out
}

fn style_of(page: &Page, id: &str) -> Option<String> {
    let doc = &page.doc;
    let n = doc.element_by_id(id).unwrap();
    let style = doc.atoms().get("style")?;
    Some(doc.tree().element(n)?.attr(style)?.value.as_str().to_string())
}

#[test]
fn edits_change_the_page_and_answer_when_asked() {
    let mut s = session();
    page(&mut s).update(320.0, 200.0, 0.0);
    // Unasked, a change that works says nothing.
    assert_eq!(
        edit(
            &mut s,
            0,
            Edit::SetText {
                target: id("score"),
                text: "12".into()
            }
        ),
        None
    );
    assert_eq!(text_of(page(&mut s), "score"), "12");
    // An element with no text gets some.
    edit(
        &mut s,
        0,
        Edit::SetText {
            target: id("empty"),
            text: "now".into(),
        },
    );
    assert_eq!(text_of(page(&mut s), "empty"), "now");

    let has = |s: &mut Session, class: &str| {
        let doc = &mut page(s).doc;
        let n = doc.element_by_id("score").unwrap();
        let c = doc.class(class).unwrap();
        doc.has_class_id(n, c).unwrap()
    };
    edit(
        &mut s,
        0,
        Edit::SetClass {
            target: id("score"),
            class: "hit".into(),
            on: Some(true),
        },
    );
    assert!(has(&mut s, "hit"));
    edit(
        &mut s,
        0,
        Edit::SetClass {
            target: id("score"),
            class: "hit".into(),
            on: None,
        },
    );
    assert!(!has(&mut s, "hit"));
    edit(
        &mut s,
        0,
        Edit::SetClass {
            target: id("score"),
            class: "hit".into(),
            on: None,
        },
    );
    assert!(has(&mut s, "hit"));
    edit(
        &mut s,
        0,
        Edit::SetClass {
            target: id("score"),
            class: "hit".into(),
            on: Some(false),
        },
    );
    assert!(!has(&mut s, "hit"));

    // The other declarations stay, a semicolon in a url included.
    edit(
        &mut s,
        0,
        Edit::SetStyle {
            target: id("bar"),
            property: "WIDTH".into(),
            value: "55%".into(),
        },
    );
    assert_eq!(
        style_of(page(&mut s), "bar").as_deref(),
        Some("height: 4px; background: url('a;b.png'); width: 55%")
    );
    edit(
        &mut s,
        0,
        Edit::SetStyle {
            target: id("bar"),
            property: "width".into(),
            value: String::new(),
        },
    );
    edit(
        &mut s,
        0,
        Edit::SetStyle {
            target: id("bar"),
            property: "background".into(),
            value: String::new(),
        },
    );
    assert_eq!(style_of(page(&mut s), "bar").as_deref(), Some("height: 4px"));
    edit(
        &mut s,
        0,
        Edit::SetStyle {
            target: id("bar"),
            property: "height".into(),
            value: String::new(),
        },
    );
    assert_eq!(style_of(page(&mut s), "bar"), None);

    // An insert answers with a handle to edit what it made by, and the same markup again is a copy of it.
    let mut handles = Vec::new();
    for (seq, word) in [(1, "one"), (2, "two")] {
        let html = "<li class=\"entry\">entry</li>".to_string();
        let reply = edit(
            &mut s,
            seq,
            Edit::Insert {
                parent: id("log"),
                html,
            },
        )
        .unwrap();
        let handle = reply
            .strip_prefix(&format!("{{\"edit\":{seq},\"handle\":\""))
            .and_then(|r| r.strip_suffix("\"}"))
            .unwrap_or_else(|| panic!("{reply}"))
            .to_string();
        let target = Target::parse(&handle).unwrap();
        edit(
            &mut s,
            0,
            Edit::SetText {
                target,
                text: word.into(),
            },
        );
        handles.push(handle);
    }
    assert_eq!(page(&mut s).templates.len(), 1);
    assert_eq!(text_of(page(&mut s), "log"), "onetwo");
    page(&mut s).update(320.0, 200.0, 0.1);

    let first = Target::parse(&handles[0]).unwrap();
    assert_eq!(
        edit(&mut s, 3, Edit::Remove { target: first.clone() }),
        Some("{\"edit\":3,\"handle\":null}".into())
    );
    assert_eq!(text_of(page(&mut s), "log"), "two");
    // A handle goes stale with its node.
    let stale = edit(
        &mut s,
        0,
        Edit::SetText {
            target: first,
            text: "x".into(),
        },
    )
    .unwrap();
    assert!(stale.starts_with("{\"edit\":0,\"error\":\"no node @"), "{stale}");
    // Markup that makes no one element goes in as it is.
    let reply = edit(
        &mut s,
        4,
        Edit::Insert {
            parent: id("log"),
            html: "<li>a</li><li>b</li>".into(),
        },
    )
    .unwrap();
    assert!(reply.contains("\"handle\":\"@"), "{reply}");
    assert_eq!(text_of(page(&mut s), "log"), "twoab");

    page(&mut s).update(320.0, 200.0, 0.2);
    let errors = page(&mut s).diagnostics_json();
    assert!(!errors.contains("\"severity\":\"error\""), "{errors}");
}

#[test]
fn edits_that_cannot_be_made_say_why() {
    let mut s = Session::new();
    let none = edit(&mut s, 1, Edit::Remove { target: id("score") }).unwrap();
    assert!(none.contains("\"edit\":1") && none.contains("no page loaded"), "{none}");
    let mut s = session();
    for (e, says) in [
        (
            Edit::SetText {
                target: id("nope"),
                text: "x".into(),
            },
            "no node #nope",
        ),
        (
            Edit::SetClass {
                target: id("score"),
                class: "two words".into(),
                on: None,
            },
            "two words",
        ),
        (
            Edit::Remove {
                target: Target::Handle(0),
            },
            "no node @0",
        ),
        (
            Edit::Insert {
                parent: id("missing"),
                html: "<b>x</b>".into(),
            },
            "no node #missing",
        ),
    ] {
        let reply = edit(&mut s, 0, e).unwrap();
        assert!(reply.contains("\"error\"") && reply.contains(says), "{reply}");
    }
}

#[test]
fn input_messages_answer_for_the_browser() {
    let mut s = session();
    page(&mut s).update(320.0, 200.0, 0.0);
    let field = page(&mut s).doc.element_by_id("name").unwrap();
    page(&mut s)
        .doc
        .focus(User::FIRST, Some(field), ruin::FocusFrom::Keyboard);
    let reply = s
        .message(
            &Message::Key {
                user: 1,
                key: "h".into(),
                code: "KeyH".into(),
                down: true,
                mods: 0,
                repeat: false,
                types: true,
            },
            0.1,
        )
        .unwrap();
    assert!(reply.contains("\"user\":1"), "{reply}");
    assert!(reply.contains("\"outcome\":\"edited\""), "{reply}");
    assert!(reply.contains("\"value\":\"h\""), "{reply}");
    let reply = s
        .message(
            &Message::Text {
                user: 1,
                text: "i".into(),
            },
            0.2,
        )
        .unwrap();
    assert!(reply.contains("\"value\":\"hi\""), "{reply}");
    // The keyboard gone and back: the field keeps its text and the focus, and the answer says where it is.
    let reply = s.message(&Message::Blur { user: 1 }, 0.2).unwrap();
    assert!(reply.contains("\"typing\":null"), "{reply}");
    let reply = s.message(&Message::Focus { user: 1 }, 0.2).unwrap();
    assert!(reply.contains("\"typing\":{\"x\":"), "{reply}");
    assert!(
        reply.contains("\"value\":\"hi\"") && reply.contains("\"user\":1"),
        "{reply}"
    );
    // Select it all and copy: the answer carries what to put on the clipboard.
    for (key, down) in [("a", true), ("a", false), ("c", true)] {
        let reply = s
            .message(
                &Message::Key {
                    user: 1,
                    key: key.into(),
                    code: format!("Key{}", key.to_uppercase()),
                    down,
                    mods: 2,
                    repeat: false,
                    types: false,
                },
                0.3,
            )
            .unwrap();
        if key == "c" {
            assert!(reply.contains("\"copied\":\"hi\""), "{reply}");
        }
    }
    let reply = s
        .message(
            &Message::PadButton {
                user: 1,
                index: 99,
                down: true,
            },
            0.4,
        )
        .unwrap();
    assert!(reply.contains("\"outcome\":\"ignored\""), "{reply}");
    assert_eq!(s.message(&Message::OnScreenKeyboard(true), 0.5), None);
    assert_eq!(
        s.message(
            &Message::Density {
                css_px_per_inch: 150.0,
                source: "guessed".into()
            },
            0.5
        ),
        None
    );
    assert_eq!(page(&mut s).doc.screen_density(), screen_density(150.0, "guessed"));
}

#[test]
fn the_keyboard_setting_leaves_the_apps_players_their_own_keyboards() {
    use ruin::{KeyboardMode, User};
    let mut s = Session::new();
    s.message(&Message::OnScreenKeyboard(false), 0.0);
    let (_, html) = crate::samples::SAMPLES
        .iter()
        .find(|(name, _)| *name == "splitscreen.html")
        .expect("the split-screen sample");
    s.message(
        &Message::Load {
            name: "splitscreen.html".into(),
            html: html.to_string(),
        },
        0.0,
    );
    let mode = |s: &mut Session, n| page(s).doc.keyboard_mode(User::new(n).unwrap());
    // Its app gives players 1 to 4 Ruin's keyboard; the setting has the rest on the browser's.
    for n in 1..=4 {
        assert_eq!(mode(&mut s, n), KeyboardMode::OnScreen, "player {n}");
    }
    assert_eq!(mode(&mut s, 5), KeyboardMode::Host);
    s.message(&Message::OnScreenKeyboard(true), 0.5);
    s.message(&Message::OnScreenKeyboard(false), 0.5);
    for n in 1..=4 {
        assert_eq!(mode(&mut s, n), KeyboardMode::OnScreen, "player {n}");
    }
    assert_eq!(mode(&mut s, 5), KeyboardMode::Host);
}

#[test]
fn the_player_menu_moves_the_browsers_input_to_a_player() {
    use ruin::{PlayerInput, User};
    let mut s = Session::new();
    let (_, html) = crate::samples::SAMPLES
        .iter()
        .find(|(name, _)| *name == "splitscreen.html")
        .expect("the split-screen sample");
    s.message(
        &Message::Load {
            name: "splitscreen.html".into(),
            html: html.to_string(),
        },
        0.0,
    );
    let user = |n| User::new(n).unwrap();
    // The playground tries every player from one browser: pressing into a player's view plays as them.
    assert_eq!(page(&mut s).doc.player_input(), PlayerInput::Follow);
    assert_eq!(s.message(&Message::ActAs { user: 1, player: 3 }, 0.1), None);
    assert_eq!(page(&mut s).doc.acting_as(user(1)), user(3));
    // Replies say whom the input acted as, for the menu to follow.
    let reply = s.message(&Message::Blur { user: 1 }, 0.2).unwrap();
    assert!(reply.contains("\"user\":1,\"player\":3"), "{reply}");
    s.message(&Message::ActAs { user: 1, player: 1 }, 0.3);
    assert_eq!(page(&mut s).doc.acting_as(user(1)), user(1));
}

/// The pane at the page's end says so, and the page's fling stops: the browser scrolls the pane, so Ruin can't know.
#[test]
fn a_fling_stops_when_the_pane_can_scroll_no_further() {
    let mut s = session();
    page(&mut s).update(320.0, 200.0, 0.0);
    let touch = |s: &mut Session, phase: PointerPhase, y: f32, seconds: f64| {
        let event = PointerEvent {
            phase,
            kind: ruin::PointerKind::Touch,
            id: 1,
            x: 300.0,
            y,
            button: ruin::Button::Primary,
            pressure: 0.5,
            tilt: (0.0, 0.0),
            twist: 0.0,
            size: (1.0, 1.0),
            seconds,
        };
        s.message(&Message::Pointer { user: 1, event }, seconds);
    };
    touch(&mut s, PointerPhase::Down, 190.0, 0.0);
    for k in 1..=5 {
        touch(&mut s, PointerPhase::Move, 190.0 - 20.0 * k as f32, 0.01 * k as f64);
    }
    touch(&mut s, PointerPhase::Up, 90.0, 0.05);
    page(&mut s).update(320.0, 200.0, 0.1);
    let (_, y) = page(&mut s).unscrolled;
    assert!(y > 0.0 && page(&mut s).doc.is_animating(), "{y}");
    assert_eq!(s.message(&Message::Stopped { x: 0.0, y }, 0.1), None);
    assert!(!page(&mut s).doc.is_animating());
}

/// A finger down on a field is told which one, before it lifts: the page focuses its text box as it does, or an iPhone
/// shows no keyboard. One that scrolls instead, or is on anything else, isn't.
#[test]
fn a_finger_on_a_field_is_told_of_it_before_it_lifts() {
    let mut s = session();
    page(&mut s).update(320.0, 200.0, 0.0);
    let doc = &page(&mut s).doc;
    let name = doc.element_rect(doc.element_by_id("name").unwrap()).unwrap();
    let (x, y) = (name.x + 10.0, name.y + name.h / 2.0);
    let touch = |s: &mut Session, phase: PointerPhase, (x, y): (f32, f32), seconds: f64| {
        let event = PointerEvent {
            phase,
            kind: ruin::PointerKind::Touch,
            id: 1,
            x,
            y,
            button: ruin::Button::Primary,
            pressure: 0.5,
            tilt: (0.0, 0.0),
            twist: 0.0,
            size: (1.0, 1.0),
            seconds,
        };
        s.message(&Message::Pointer { user: 1, event }, seconds).unwrap()
    };
    let down = touch(&mut s, PointerPhase::Down, (x, y), 1.0);
    assert!(down.contains("\"typing\":null"), "{down}");
    assert!(down.contains("\"tap\":{\"x\":"), "{down}");
    let up = touch(&mut s, PointerPhase::Up, (x, y), 1.1);
    assert!(up.contains("\"typing\":{\"x\":"), "{up}");
    assert!(up.contains("\"tap\":null"), "{up}");
    // A swipe that starts on the field types nothing.
    assert!(touch(&mut s, PointerPhase::Down, (x, y), 3.0).contains("\"tap\":{"));
    let moved = touch(&mut s, PointerPhase::Move, (x, y - 60.0), 3.1);
    assert!(moved.contains("\"tap\":null"), "{moved}");
    touch(&mut s, PointerPhase::Up, (x, y - 60.0), 3.3);
    let beside = touch(&mut s, PointerPhase::Down, (310.0, 190.0), 6.0);
    assert!(beside.contains("\"tap\":null"), "{beside}");
}

/// A tap whose touch the browser numbers below zero, as an iPhone's does, in the messages the page sends.
#[test]
fn a_touch_numbered_below_zero_taps() {
    let mut s = session();
    let html = r#"<body style="margin: 0"><button id="go" style="width: 100px; height: 50px">Go</button></body>"#;
    let load = Message::Load {
        name: "tap.html".into(),
        html: html.into(),
    };
    s.message(&load, 0.0);
    page(&mut s).update(320.0, 200.0, 0.0);
    let mut send = |phase: &str, seconds: f64| {
        let fields = [
            "pointer",
            "1",
            phase,
            "touch",
            "-781901685",
            "50",
            "25",
            "0",
            "0.5",
            "0",
            "0",
            "0",
            "40",
            "40",
        ];
        let message = format!("{}\u{1f}{seconds}", fields.join("\u{1f}"));
        s.message(&Message::decode(&message).unwrap(), seconds).unwrap()
    };
    send("down", 1.0);
    let up = send("up", 1.1);
    assert!(
        up.contains("\"outcome\":\"activated\",\"target\":\"button#go\""),
        "{up}"
    );
}

/// The browser hears once of a touch control going down, to tick the phone's motor by.
#[test]
fn a_touch_control_pressed_says_so_once() {
    let mut s = session();
    let html = r#"<body style="margin: 0"><div touch-control="south" style="width: 100px; height: 50px"></div></body>"#;
    let load = Message::Load {
        name: "game.html".into(),
        html: html.into(),
    };
    s.message(&load, 0.0);
    page(&mut s).update(320.0, 200.0, 0.0);
    let ticks = ["down", "move", "up"].map(|phase| {
        let message = format!("pointer|1|{phase}|touch|1|50|25|0|0.5|0|0|0|40|40|1").replace('|', "\u{1f}");
        let reply = s.message(&Message::decode(&message).unwrap(), 1.0).unwrap();
        reply.ends_with(",\"tick\":true}")
    });
    assert_eq!(ticks, [true, false, false]);
}

#[test]
fn screen_readers_get_the_page_and_act_on_it() {
    let mut s = session();
    let frame = |s: &mut Session, time: f64| {
        s.page.as_mut().unwrap().update(320.0, 200.0, time);
        s.access_changes(time)
    };
    // Off until it's asked for.
    assert_eq!(frame(&mut s, 0.0), None);
    s.message(&Message::Access(true), 0.0);
    let whole = frame(&mut s, 1.0).unwrap();
    assert!(whole.starts_with(r#"{"full":true,"focus":null,"#));
    assert!(whole.contains(r#""role":"textbox""#));
    assert_eq!(frame(&mut s, 2.0), None);
    // Changes right after each other are told together.
    let score = |text: &str| Edit::SetText {
        target: id("score"),
        text: text.into(),
    };
    edit(&mut s, 0, score("1"));
    assert!(frame(&mut s, 3.0).unwrap().contains(r#""text":"1""#));
    edit(&mut s, 0, score("2"));
    assert_eq!(frame(&mut s, 3.02), None);
    edit(&mut s, 0, score("3"));
    assert_eq!(frame(&mut s, 3.05), None);
    let later = frame(&mut s, 3.12).unwrap();
    assert!(later.contains(r#""text":"3""#) && !later.contains(r#""text":"2""#));
    // The reader's focus is the page's, which is told at once; the answer says where the field is, to type into.
    let name = page(&mut s).doc.element_by_id("name").unwrap().to_bits();
    let ask = |node: u64, action: &str, value: &str| Message::AccessAction {
        user: 1,
        node,
        action: action.into(),
        value: value.into(),
    };
    let r = s.message(&ask(name, "focus", ""), 3.13).unwrap();
    assert!(
        r.contains(r##""outcome":"focused","target":"input#name""##)
            && r.contains(r#""typing":{"#)
            && r.contains(&format!(r#""node":"{name}""#))
            && r.contains(&format!(r#""focus":"{name}""#)),
        "{r}"
    );
    assert!(frame(&mut s, 3.15).unwrap().contains(&format!(r#""focus":"{name}""#)));
    let r = s.message(&ask(name, "set", "Ann"), 3.2).unwrap();
    assert!(
        r.contains(r#""outcome":"edited""#) && r.contains(r#""value":"Ann""#),
        "{r}"
    );
    // A node that's gone, and an action there's none of.
    for (node, action) in [(12345, "click"), (name, "dance")] {
        let r = s.message(&ask(node, action, ""), 3.3).unwrap();
        assert!(r.contains(r#""outcome":"ignored""#), "{r}");
    }
    // Another page is told whole.
    s.message(
        &Message::Load {
            name: "next.html".into(),
            html: "<body><h1>Next</h1></body>".into(),
        },
        4.0,
    );
    let next = frame(&mut s, 4.0).unwrap();
    assert!(next.contains(r#""full":true"#) && next.contains("Next"));
}

/// What's above the view turns out another size as it comes near: the view is drawn moved by as much, the pane is told
/// to scroll so, and a pane that scrolled before it heard isn't taken to undo it.
#[test]
fn what_is_in_view_stays_there_as_the_page_above_it_changes_size() {
    let mut s = Session::new();
    let rows: String = (0..60).map(|i| format!("<section id=s{i}><p></p></section>")).collect();
    let html = format!(
        "<style>body {{ margin: 0 }} p {{ height: 150px; margin: 0 }}
        section {{ content-visibility: auto; contain-intrinsic-size: 100px }}</style>{rows}"
    );
    let (name, width, height, scale) = ("long.html".into(), 320.0, 200.0, 1.0);
    s.message(&Message::Load { name, html }, 0.0);
    s.message(&Message::Size { width, height, scale }, 0.0);
    let scroll = |s: &mut Session, y: f32, shifted: f32| s.message(&Message::Scroll { x: 0.0, y, shifted }, 0.0);
    let top_of = |s: &mut Session, id: &str| {
        let y = s.scroll.1;
        let doc = &page(s).doc;
        doc.element_rect(doc.element_by_id(id).unwrap()).unwrap().y - y
    };
    s.update(0.0);
    // To the middle, by the scrollbar: everything above was guessed to be 100px tall.
    scroll(&mut s, 3000.0, 0.0);
    s.update(0.1);
    let (mut pane, mut told, mut shifts) = (3000.0, std::collections::VecDeque::from([0.0, page(&mut s).shift]), 0);
    for k in 0..40 {
        // Up a notch, before it hears of what it's told by the last two frames.
        pane -= 40.0;
        let view = s.scroll.1;
        scroll(&mut s, pane, 0.0);
        assert!(
            (s.scroll.1 - (view - 40.0)).abs() < 0.1,
            "frame {k}: {} from {view}",
            s.scroll.1
        );
        let by = told.pop_front().unwrap();
        pane += by;
        scroll(&mut s, pane, by);
        let (at, view) = (top_of(&mut s, "s29"), s.scroll.1);
        s.update(0.2 + f64::from(k) * 0.1);
        let shift = page(&mut s).shift;
        assert_eq!(s.scroll.1, view + shift);
        assert_eq!(top_of(&mut s, "s29"), at, "frame {k}");
        assert_eq!(page(&mut s).doc.page_scroll().1, s.scroll.1);
        shifts += usize::from(shift != 0.0);
        told.push_back(shift);
    }
    assert!(shifts > 5, "{shifts}");
}

#[test]
fn every_page_hears_what_the_user_set() {
    let mut s = session();
    assert!(!page(&mut s).doc.media_preferences().reduced_motion);
    let prefers = Message::Prefers {
        reduced_motion: true,
        contrast: ruin::Contrast::More,
        color_scheme: ruin::ColorScheme::Dark,
        forced_colors: Some(ruin::document::ContrastTheme::DARK),
    };
    s.message(&prefers, 0.0);
    // The page that's open, and then a new one.
    for html in [None, Some("<p>Another</p>")] {
        if let Some(html) = html {
            s.message(
                &Message::Load {
                    name: "another.html".into(),
                    html: html.into(),
                },
                0.0,
            );
        }
        let now = page(&mut s).doc.media_preferences();
        assert!(now.reduced_motion);
        assert_eq!(now.contrast, ruin::Contrast::More);
        assert!(now.forced_colors);
        let theme = page(&mut s).doc.contrast_theme();
        assert_eq!(theme, Some(ruin::document::ContrastTheme::DARK));
        // Neither has the native style, nor so a dark look.
        assert_eq!(now.color_scheme, ruin::ColorScheme::Light);
    }
}
