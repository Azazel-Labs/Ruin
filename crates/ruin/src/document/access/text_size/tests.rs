use super::*;

const VIEW: Viewport = Viewport {
    width: 600.0,
    height: 400.0,
    auto_height: false,
};
/// Text that follows the setting.
const FOLLOWS: &str = ":root { font-size: calc(16px * env(preferred-text-scale)) } body { margin: 0 }";

/// What a page is told at twice the text size: each code, and what it's about.
fn lints(css: &str, body: &str) -> Vec<(&'static str, String)> {
    let page = format!("<html><style>{css}</style><body>{body}</body></html>");
    let mut doc = Document::from_html("page.html", &page);
    let found = doc.text_size_lints(VIEW, 2.0);
    assert_eq!(doc.env_variables().text_scale, 1.0, "the page is left as it was");
    let at = |d: &Diagnostic| page[d.span.start as usize..].split_once('>').unwrap().0.to_string() + ">";
    found.iter().map(|d| (d.code, at(d))).collect()
}

#[test]
fn a_page_that_follows_the_setting_is_fine() {
    assert!(
        lints(
            FOLLOWS,
            "<h1>Title</h1><p>Words that wrap where they have to, on this page</p>"
        )
        .is_empty()
    );
    let native = "<html><link rel=stylesheet href='ruin:native'><body><p>Words</p><button>Go</button></body></html>";
    assert!(
        Document::from_html("page.html", native)
            .text_size_lints(VIEW, 2.0)
            .is_empty()
    );
}

#[test]
fn text_that_does_not_follow_is_named() {
    assert_eq!(
        lints("p { font-size: 20px }", "<p>One</p><p>Two</p>"),
        [("text-size-ignored", "<html>".into())]
    );
    let css = format!("{FOLLOWS} .hint {{ font-size: 12px }}");
    let body = "<p>Grows</p><div class=hint><p>Stays</p><b>too</b></div><div class=hint>And here</div>";
    assert_eq!(
        lints(&css, body),
        [("text-size-ignored", "<div class=hint>".into())],
        "once for those alike"
    );
    // Told at what may be to blame, with the size of the text itself.
    let page = "<style>b { font-size: calc(20px * env(preferred-text-scale)) } p { font-size: 12px }</style><b>Grows</b><p>Stays</p>";
    let found = Document::from_html("page.html", page).text_size_lints(VIEW, 2.0);
    assert!(found[0].message.starts_with("the 12px text in this"), "{found:?}");
}

#[test]
fn text_that_is_cut_off_is_named() {
    let cut = |css: &str| lints(&format!("{FOLLOWS} div {{ {css} }}"), "<div>A few words</div>");
    let found = [("text-cut-off", "<div>".to_string())];
    assert_eq!(cut("height: 24px; overflow: hidden"), found);
    assert_eq!(cut("width: 120px; overflow: hidden; white-space: nowrap"), found);
    assert_eq!(
        cut("width: 120px; overflow: hidden; white-space: nowrap; text-overflow: ellipsis"),
        found
    );
    assert_eq!(
        cut(
            "width: 100px; overflow: hidden; display: -webkit-box; -webkit-line-clamp: 1; -webkit-box-orient: vertical"
        ),
        found
    );
    assert_eq!(
        cut("position: fixed; bottom: 0; right: 0; height: 24px; white-space: pre; width: 100px"),
        found
    );
    // It can be scrolled to, it grows, or it's cut off at the usual size too.
    assert!(cut("height: 24px; overflow: auto").is_empty());
    assert!(cut("min-height: 24px; overflow: hidden").is_empty());
    assert!(cut("height: 4px; overflow: hidden").is_empty());
    assert!(cut("height: 24px; overflow: hidden; visibility: hidden").is_empty());
}

#[test]
fn a_scroll_container_in_a_box_that_cuts_shows_its_text() {
    let css =
        format!("{FOLLOWS} .card {{ height: 100px; overflow: hidden }} .list {{ height: 100px; overflow-y: auto }}");
    let body = format!(
        "<div class=card><div class=list>{}</div></div>",
        "<p>A row</p>".repeat(9)
    );
    assert!(lints(&css, &body).is_empty());
}

#[test]
fn text_over_other_text_is_named() {
    let css = format!("{FOLLOWS} p {{ height: 24px; margin: 0 }}");
    let body = "<p>One line that wraps once it's twice as big, and so needs another</p><p class=next>The next</p>";
    assert_eq!(lints(&css, body), [("text-overlaps", "<p class=next>".into())]);
    // A menu with a background hides what's under it.
    let css = format!(
        "{FOLLOWS} menu {{ position: absolute; top: 30px; left: 0; margin: 0; padding: 0; background: white }}"
    );
    let body = "<menu>One<br>Two</menu><p style='margin: 70px 0 0'>Under it</p>";
    assert!(lints(&css, body).is_empty());
    let clear = css.replace("background: white", "color: red");
    assert_eq!(lints(&clear, body), [("text-overlaps", "<menu>".into())]);
}

#[test]
fn a_size_with_a_transition_is_judged_at_its_end() {
    let css = format!("{FOLLOWS} div {{ transition: font-size 2s; font-size: 1rem; height: 24px; overflow: hidden }}");
    assert_eq!(lints(&css, "<div>Words</div>"), [("text-cut-off", "<div>".into())]);
}
