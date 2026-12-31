
use super::*;
use crate::document::Viewport;

fn lints(html: &str) -> Vec<String> {
    let mut doc = Document::from_html("t.html", html);
    doc.update(Viewport {
        width: DECK_SCREEN.0,
        height: DECK_SCREEN.1,
        auto_height: false,
    });
    let found = doc.small_text_lints(DECK_TEXT_HEIGHT);
    found
        .into_iter()
        .map(|d| format!("{} {}", d.message, d.help.unwrap_or_default()))
        .collect()
}

#[test]
fn text_with_low_capitals_is_a_warning() {
    let found = lints(
        "<p style='font-size: 11px'>Small <b>and</b> bold</p><p style='font-size: 12px'>Enough</p>\
             <p style='font-size: 5px; color: transparent'>Hidden</p><p style='font-size: 11px'>   </p>",
    );
    assert_eq!(
        found,
        [
            "this text's capitals are 8.0px high, under 9px (its `font-size` is 11px) \
                 a `font-size` of 12px is enough here"
        ]
    );
}

#[test]
fn a_transform_counts() {
    assert_eq!(lints("<p style='font-size: 16px; scale: 0.5'>Halved</p>").len(), 1);
    assert_eq!(
        lints("<p style='font-size: 8px; scale: 2'>Doubled</p>"),
        [] as [&str; 0]
    );
    assert_eq!(
        lints("<p style='font-size: 16px; rotate: 90deg'>On its side</p>"),
        [] as [&str; 0]
    );
    assert_eq!(lints("<p style='font-size: 16px; scale: 0'>Gone</p>"), [] as [&str; 0]);
}
