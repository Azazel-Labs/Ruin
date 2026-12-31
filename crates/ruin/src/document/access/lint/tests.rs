
use super::*;
use crate::layout::Viewport;

fn lints(html: &str) -> Vec<(&'static str, String)> {
    let mut d = Document::from_html("t.html", html);
    d.update(Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    });
    d.access_lints(User::FIRST)
        .into_iter()
        .map(|l| (l.code, l.message))
        .collect()
}

#[test]
fn contrast_is_wcags() {
    let black = Color {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 1.0,
    };
    let white = Color {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: 1.0,
    };
    assert!((contrast(black, white) - 21.0).abs() < 0.01);
    let grey = Color {
        r: 0.4627,
        g: 0.4627,
        b: 0.4627,
        a: 1.0,
    }; // #767676, the lightest grey that passes
    assert!((contrast(grey, white) - 4.54).abs() < 0.02);
}

#[test]
fn a_page_that_can_be_used_is_clean() {
    let found = lints(
        r#"<body><h1>Settings</h1><label for="n">Name</label><input id="n">
            <img src="x.png" alt="A cat"><button style="padding: 8px 16px">Save</button>
            <p>Read the <a href="/terms">terms</a>.</p></body>"#,
    );
    assert_eq!(found, vec![]);
}

#[test]
fn unnamed_small_and_faint_are_found() {
    let found = lints(
        r#"<body><input id="n"><button style="width: 16px; height: 16px; padding: 0"></button>
            <p style="color: #bbb">faint</p><div style="background: #222"><p style="color: #444">dark</p></div>
            <p style="color: #bbb; font-size: 30px">large and faint</p></body>"#,
    );
    let codes: Vec<_> = found.iter().map(|(c, _)| *c).collect();
    assert_eq!(codes.iter().filter(|c| **c == "access-unnamed").count(), 2, "{found:?}");
    assert!(codes.contains(&"access-target-size"), "{found:?}");
    assert_eq!(
        codes.iter().filter(|c| **c == "access-contrast").count(),
        3,
        "{found:?}"
    );
}
