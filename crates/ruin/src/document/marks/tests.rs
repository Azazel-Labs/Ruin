
use super::*;

const VIEWPORT: Viewport = Viewport {
    width: 400.0,
    height: 300.0,
    auto_height: false,
};

const BOTH: &str = "<input type=checkbox><input type=radio name=a checked><input type=radio name=a>";

fn lints(css: &str, body: &str) -> Vec<String> {
    let mut doc = Document::from_html("t.html", &format!("<style>{css}</style><body>{body}</body>"));
    let found = doc.mark_lints(VIEWPORT);
    assert!(found.iter().all(|d| d.code == "unseen-mark"));
    found.into_iter().map(|d| d.message).collect()
}

/// What an agent writes for its text fields, which reaches the checkboxes too.
#[test]
fn a_background_that_hides_the_marks_is_a_warning() {
    let dark = "body { accent-color: #ffcc33 } \
                    input { background: #1b1f2a; border: 1px solid #444; color: white; padding: 10px 12px }";
    assert_eq!(
        lints(dark, BOTH),
        [
            "this checkbox looks the same when it's checked: its mark is #000000 on #1b1f2a (a contrast of 1.3:1)",
            "this radio button looks the same when it's checked: its mark is #000000 on #1b1f2a (a contrast of 1.3:1), and \
                 so does another",
        ]
    );
    assert_eq!(lints("input { background: white }", BOTH).len(), 2, "white on white");
    // Through a background that isn't opaque.
    let clear = "body { background: #111; accent-color: #ffcc33 } input { background: rgba(255, 255, 255, 0.05) }";
    assert_eq!(lints(clear, BOTH).len(), 2);
}

#[test]
fn a_mark_with_no_room_is_a_warning() {
    assert_eq!(
        lints(
            "input { border: 6px solid gray; background: black }",
            "<input type=radio>"
        ),
        [
            "this radio button looks the same when it's checked: its mark is 0x0 px, as the radio button is 13x13 px with its borders"
        ]
    );
}

#[test]
fn marks_that_show_are_fine() {
    for css in [
        "",
        "input { padding: 10px 12px; font-size: 20px }",
        "input { accent-color: #ffcc33; border: 2px solid red }",
        "input { width: 24px; height: 24px }",
        // Its rule leaves them out, as the help says.
        "input:not([type=checkbox], [type=radio], [type=range]) { background: white }",
        // The page's own color for it.
        "input { background: #222 } ruin-check { border-color: white; background: white }",
    ] {
        assert_eq!(lints(css, BOTH), [""; 0], "{css}");
    }
}

#[test]
fn what_shows_it_another_way_is_fine() {
    for css in [
        "input { background: white } input:checked { background: #eee }",
        "input { background: white } input:checked { box-shadow: 0 0 0 2px blue }",
        "input { background: white } input:checked { border-width: 4px }",
        "input { background: white } ruin-check { display: none }",
        "input { background: white } input > ruin-check { visibility: hidden }",
        "input { background: white } input:checked::before { content: 'x' }",
        "input { background: linear-gradient(white, blue) }",
        "input { background: white; appearance: host(lamp) }",
        "input { background: white; opacity: 0 }",
        "input { background: white; width: 0; height: 0; border: none }",
        "input { display: none; background: white }",
    ] {
        assert_eq!(lints(css, BOTH), [""; 0], "{css}");
    }
}

/// Judging them checked leaves the page as it was, and a live frame right.
#[test]
fn the_page_is_left_as_it_was() {
    let css = "input { background: white } input:checked { margin-left: 30px } input:checked::after { content: 'on' }";
    let mut doc = Document::from_html("t.html", &format!("<style>{css}</style><body>{BOTH}</body>"));
    let fresh = doc.frame(VIEWPORT).display_list;
    doc.update(VIEWPORT);
    doc.mark_lints(VIEWPORT);
    doc.update(VIEWPORT);
    assert_eq!(doc.current().unwrap().display_list, fresh);
    assert_eq!(doc.frame(VIEWPORT).display_list, fresh);
}

/// The samples, and each system's native look.
#[test]
fn the_examples_have_none() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "html") {
            continue;
        }
        let native = path.ends_with("native.html");
        let platforms = crate::document::Platform::ALL.into_iter().map(Some).filter(|_| native);
        for platform in platforms.chain([None]) {
            let mut doc = Document::open(&path).unwrap();
            doc.set_platform(platform);
            let found = doc.mark_lints(VIEWPORT);
            assert!(
                found.is_empty(),
                "{} {platform:?}: {}",
                path.display(),
                doc.render_diagnostics(&found)
            );
        }
    }
}
