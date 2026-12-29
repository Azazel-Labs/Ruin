use super::*;

/// One of every message, with text that needs escaping where there's text.
fn every_message() -> Vec<Message> {
    let tricky = "a\u{1f}b\u{1b}c\u{1b}1d\u{1b}\u{1f}é 🦀\n";
    let pointer = |phase, kind, button| PointerEvent {
        phase,
        kind,
        id: 7,
        x: 12.5,
        y: -3.25,
        button,
        pressure: 0.5,
        tilt: (30.0, -15.0),
        twist: 90.0,
        size: (1.0, 2.5),
        seconds: 1234.567891,
    };
    vec![
        Message::Load {
            name: "page.html".into(),
            html: format!("<p>{tricky}</p>"),
        },
        Message::Load {
            name: "im.rs".into(),
            html: String::new(),
        },
        Message::Size {
            width: 800.0,
            height: 600.5,
            scale: 1.25,
        },
        Message::Pointer {
            user: 1,
            event: pointer(PointerPhase::Down, PointerKind::Mouse, Button::Primary),
        },
        Message::Pointer {
            user: 2,
            event: pointer(PointerPhase::Move, PointerKind::Pen, Button::Secondary),
        },
        Message::Pointer {
            user: 1,
            event: pointer(PointerPhase::Up, PointerKind::Eraser, Button::Middle),
        },
        Message::Pointer {
            user: 1,
            event: pointer(PointerPhase::Leave, PointerKind::Touch, Button::Back),
        },
        Message::Pointer {
            user: 1,
            event: pointer(PointerPhase::Cancel, PointerKind::Other, Button::Forward),
        },
        Message::Pointer {
            user: 1,
            event: PointerEvent {
                id: -781901685,
                ..pointer(PointerPhase::Down, PointerKind::Touch, Button::Primary)
            },
        },
        Message::Wheel {
            user: 1,
            dx: 0.0,
            dy: -120.0,
        },
        Message::Gesture {
            user: 1,
            x: 10.0,
            y: 20.0,
            dx: 1.0,
            dy: 2.0,
            scale: 1.1,
        },
        Message::Key {
            user: 1,
            key: "a".into(),
            code: "KeyA".into(),
            down: true,
            mods: 3,
            repeat: false,
            types: true,
        },
        Message::Key {
            user: 3,
            key: tricky.into(),
            code: String::new(),
            down: false,
            mods: 16,
            repeat: true,
            types: false,
        },
        Message::Text {
            user: 1,
            text: tricky.into(),
        },
        Message::Compose {
            user: 1,
            text: "にほ".into(),
            cursor: Some((3, 6)),
        },
        Message::Compose {
            user: 1,
            text: String::new(),
            cursor: None,
        },
        Message::Paste {
            user: 1,
            text: tricky.into(),
        },
        Message::PadButton {
            user: 2,
            index: 12,
            down: true,
        },
        Message::PadAxis {
            user: 2,
            index: 1,
            value: -0.75,
        },
        Message::Drag {
            user: 1,
            phase: DragPhase::Drop,
            x: 5.0,
            y: 6.0,
            items: "file\u{1f}image/png\u{1f}a.png\u{1f}\u{1e}string\u{1f}text/plain\u{1f}\u{1f}hi".into(),
        },
        Message::Drag {
            user: 1,
            phase: DragPhase::Leave,
            x: 0.0,
            y: 0.0,
            items: String::new(),
        },
        Message::Blur { user: 1 },
        Message::Focus { user: 2 },
        Message::ActAs { user: 1, player: 3 },
        Message::OnScreenKeyboard(true),
        Message::Inspector(true),
        Message::Inspector(false),
        Message::Record(true),
        Message::PerfOverlay(true),
        Message::PerfOverlay(false),
        Message::Access(true),
        Message::AccessAction {
            user: 1,
            node: u64::MAX,
            action: "set".into(),
            value: "a\u{1f}b".into(),
        },
        Message::Scroll {
            x: 0.0,
            y: 412.5,
            shifted: -20.0,
        },
        Message::Stopped { x: 0.0, y: -7.5 },
        Message::Density {
            css_px_per_inch: 150.0,
            source: "guessed".into(),
        },
        Message::Prefers {
            reduced_motion: true,
            contrast: Contrast::NoPreference,
            color_scheme: ColorScheme::Dark,
            forced_colors: None,
        },
        Message::Prefers {
            reduced_motion: false,
            contrast: Contrast::More,
            color_scheme: ColorScheme::Light,
            forced_colors: Some(ContrastTheme::DARK),
        },
        Message::Edit {
            seq: 0,
            edit: Edit::SetText {
                target: Target::Id("score".into()),
                text: tricky.into(),
            },
        },
        Message::Edit {
            seq: 4,
            edit: Edit::SetClass {
                target: Target::Handle(u64::MAX),
                class: "hit".into(),
                on: None,
            },
        },
        Message::Edit {
            seq: 5,
            edit: Edit::SetClass {
                target: Target::Id("a#b".into()),
                class: "hit".into(),
                on: Some(false),
            },
        },
        Message::Edit {
            seq: 6,
            edit: Edit::SetStyle {
                target: Target::Id("bar".into()),
                property: "width".into(),
                value: "40%".into(),
            },
        },
        Message::Edit {
            seq: 7,
            edit: Edit::Insert {
                parent: Target::Id("log".into()),
                html: "<li class=\"hit\">Hit; 3</li>".into(),
            },
        },
        Message::Edit {
            seq: u32::MAX,
            edit: Edit::Remove {
                target: Target::Handle(4_294_967_298),
            },
        },
    ]
}

#[test]
fn every_message_reads_back_as_written() {
    for m in every_message() {
        let encoded = m.encode();
        assert_eq!(Message::decode(&encoded), Ok(m.clone()), "{encoded:?}");
    }
}

/// The playground's script writes messages by hand, as JavaScript's `String(n)` writes numbers.
#[test]
fn messages_as_the_script_writes_them_read() {
    let m = Message::decode("pointer\u{1f}1\u{1f}move\u{1f}pen\u{1f}2\u{1f}10.5\u{1f}20\u{1f}-1\u{1f}0.5\u{1f}0\u{1f}0\u{1f}0\u{1f}1\u{1f}1\u{1f}12.000000001")
        .unwrap();
    let Message::Pointer { user: 1, event } = m else {
        panic!("{m:?}")
    };
    assert_eq!(
        (event.phase, event.kind, event.button, event.x),
        (PointerPhase::Move, PointerKind::Pen, Button::Primary, 10.5)
    );
    assert_eq!(
        Message::decode("size\u{1f}1e3\u{1f}600\u{1f}2"),
        Ok(Message::Size {
            width: 1000.0,
            height: 600.0,
            scale: 2.0
        })
    );
    assert_eq!(
        Message::decode("edit\u{1f}0\u{1f}class\u{1f}#hud\u{1f}paused\u{1f}t"),
        Ok(Message::Edit {
            seq: 0,
            edit: Edit::SetClass {
                target: Target::Id("hud".into()),
                class: "paused".into(),
                on: None,
            }
        })
    );
}

#[test]
fn bad_messages_say_what_is_wrong() {
    for (bad, says) in [
        ("", "isn't a message"),
        ("jump\u{1f}1", "isn't a message"),
        ("wheel\u{1f}1\u{1f}2", "missing fields"),
        ("wheel\u{1f}1\u{1f}2\u{1f}3\u{1f}4", "more fields"),
        ("wheel\u{1f}1\u{1f}x\u{1f}3", "number `x`"),
        ("osk\u{1f}yes", "flag"),
        ("text\u{1f}1\u{1f}a\u{1b}2", "escape"),
        ("edit\u{1f}1\u{1f}text\u{1f}score\u{1f}9", "names no node"),
        ("edit\u{1f}1\u{1f}text\u{1f}@x\u{1f}9", "isn't a handle"),
        ("edit\u{1f}1\u{1f}fly\u{1f}#a", "isn't an edit"),
        ("pointer\u{1f}1\u{1f}hover", "phase"),
    ] {
        let e = Message::decode(bad).unwrap_err();
        assert!(e.contains(says), "{bad:?}: {e}");
    }
}

#[test]
fn targets_read_as_written() {
    for t in [Target::Id("x".into()), Target::Id(String::new()), Target::Handle(1)] {
        assert_eq!(Target::parse(&t.to_string()), Ok(t.clone()));
    }
}
