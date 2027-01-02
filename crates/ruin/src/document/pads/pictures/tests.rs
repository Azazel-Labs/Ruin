use super::*;
use crate::document::{Input, KeyEvent, PadButton, Viewport};

fn all() -> Vec<Shown> {
    let mut all: Vec<Shown> = Vec::new();
    for kind in PadKind::ALL {
        all.extend(PARTS.iter().map(|p| p.0).chain([HOME]).map(|p| Shown::Pad(kind, p)));
    }
    all.extend(MOUSE.map(Shown::Mouse));
    let keys = [
        "E",
        "Space",
        "Shift+Tab",
        "Arrows",
        "WASD",
        "ArrowUp",
        "+",
        "<&>",
        "PageDown",
        "?",
        "50%",
    ];
    all.extend(keys.map(|k| Shown::Key(k.into())));
    all.extend([4, 5, 12].map(Shown::MouseNumber));
    for (shape, _) in BLANKS {
        all.extend(["", "P1", "M12+", "&?%"].map(|l| Shown::Blank(shape, l.into())));
    }
    all
}

#[test]
fn every_button_has_a_picture_and_a_name() {
    for shown in all() {
        let picture = shown.picture().unwrap_or_else(|| panic!("{shown:?}"));
        assert_eq!(picture.size.1, 32.0, "{shown:?}");
        assert_eq!(picture.warnings, [] as [&str; 0], "{shown:?}");
        assert!(!shown.label(&Words::default()).is_empty());
        // The address that names it always names it.
        let address = shown.address();
        assert_eq!(parse(&address).ok(), Some(Address::Always(shown)), "{address}");
    }
}

#[test]
fn addresses_say_what_is_wrong_with_them() {
    let help = |src: &str| parse(src).expect_err(src).help;
    assert_eq!(help("pad:a").as_deref(), Some("did you mean `south`?"));
    assert_eq!(help("pad:L2").as_deref(), Some("did you mean `left-trigger`?"));
    assert_eq!(
        help("pad:playstatoin/south").as_deref(),
        Some("did you mean `playstation`?")
    );
    assert_eq!(help("pad:suoth").as_deref(), Some("did you mean `south`?"));
    assert_eq!(help("pad:south?mouse=lft").as_deref(), Some("did you mean `left`?"));
    assert!(parse("pad:south?color=red").is_err());
    assert!(parse("pad:south?key=").is_err());
    assert_eq!(decoded("%2B%"), "+%");

    let doc = Document::from_html("t", "<img src='pad:cross'><img src='pad:south'>");
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["pad-picture"]);
    assert!(doc.wanted_images().is_empty(), "no file is asked for");
}

#[test]
fn a_page_labels_blank_buttons_itself() {
    let shown = |src: &str| match parse(src) {
        Ok(Address::Always(shown)) => shown,
        other => panic!("{src}: {other:?}"),
    };
    assert_eq!(shown("pad:mouse/4").label(&Words::default()), "Mouse button 4");
    assert_eq!(shown("pad:mouse/2"), Shown::Mouse("right"));
    assert_eq!(shown("pad:blank/button?label=P1").label(&Words::default()), "P1 button");
    assert_eq!(shown("pad:blank/key").label(&Words::default()), "Key");
    assert_eq!(
        shown("pad:blank/mouse?label=M%204").label(&Words::default()),
        "Mouse button M 4"
    );
    // Each label is a picture of its own, and an empty one has none of it.
    let picture = |src: &str| shown(src).picture().unwrap();
    assert!(!Arc::ptr_eq(&picture("pad:mouse/4"), &picture("pad:mouse/5")));
    assert!(!draw::blank("button", "").contains("<text"));

    let message = |src: &str| parse(src).expect_err(src).message;
    assert!(message("pad:blank/button?label=Interact").contains("too long"));
    assert!(message("pad:blank/key?key=E").contains("label=P1"));
    assert!(message("pad:mouse/100").contains("a button's number"));
    let help = parse("pad:blank/buton").expect_err("a slip").help;
    assert_eq!(help.as_deref(), Some("did you mean `button`?"));

    // A game's own mouse button, for a player on the keyboard and mouse.
    let mut doc = Document::from_html("t", "<img src='pad:west?mouse=4'>");
    assert_eq!(names(&doc), ["Mouse button 4"]);
    doc.set_pad(User::FIRST, Some(PadKind::Xbox));
    assert_eq!(names(&doc), ["X button"]);
}

/// What each `img` shows, by its name.
fn names(doc: &Document) -> Vec<String> {
    doc.imgs.iter().map(|&n| doc.pad_label(n).unwrap()).collect()
}

#[test]
fn pictures_follow_what_the_player_holds() {
    let html = "<p>Jump <img src='pad:south?key=Space'> <img src='pad:west'></p>\
                    <div player=2><img src='pad:south'></div><img src='pad:switch/south'>";
    let mut doc = Document::from_html("t", html);
    let two = User::new(2).unwrap();
    let view = Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    };
    doc.update(view);
    assert_eq!(names(&doc), ["Space key", "Left button", "Enter key", "B button"]);
    let sprite = |doc: &Document| doc.media.images[&doc.imgs[0]].clone();
    let wide = sprite(&doc).natural_size().0;

    doc.set_pad(User::FIRST, Some(PadKind::Xbox));
    doc.set_pad(two, Some(PadKind::PlayStation));
    assert_eq!(names(&doc), ["A button", "X button", "Cross button", "B button"]);
    let narrow = sprite(&doc).natural_size().0;
    assert!(narrow < wide, "{narrow} {wide}");
    doc.update(view);
    let laid = doc.element_rect(doc.imgs[0]).unwrap();
    assert_eq!((laid.w, laid.h), (24.0, 24.0), "half as big again as the text");

    // A key puts player 1 back on the keyboard; player 2 stays on their pad.
    doc.input(User::FIRST, Input::Key(KeyEvent::down("a", "KeyA")));
    assert_eq!(names(&doc)[..3], ["Space key", "Left button", "Cross button"]);
    let button = PadButton::South;
    doc.input(User::FIRST, Input::Pad { button, down: true });
    assert_eq!(names(&doc)[0], "A button");

    // UI handed to another player shows theirs.
    let p = doc.tree.node(doc.imgs[0]).parent().unwrap();
    doc.set_attr(p, "player", Some("2"));
    assert_eq!(names(&doc)[0], "Cross button");
    let ours = sprite(&doc);

    // The app's own picture of it takes the place of Ruin's.
    let image = crate::image::Image::from_rgba8(1, 1, vec![255; 4]).unwrap();
    doc.set_image("pad:playstation/south", Arc::new(image));
    assert_ne!(sprite(&doc), ours);
    doc.remove_image("pad:playstation/south");
    assert_eq!(sprite(&doc), ours);
}
