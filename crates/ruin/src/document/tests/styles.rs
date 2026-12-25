//! `Document::set_style`: declarations as values, against the same in a `style` attribute and a fresh frame.

use super::*;
use crate::style::InlineStyle;
use crate::style::props::Decl;
use crate::style::values::{Length, Size};

const PAGE: &str = "<html><head><style>
    body { margin: 0; --gap: 6px } .box { width: 30px; height: 20px; background: #204060 !important }
    .box > i { display: block; width: 50%; height: 1em } #b { opacity: 0.5 }
    </style></head><body><div id='a' class='box'><i></i></div><div id='b' class='box'></div>
    <div id='c' class='box'></div></body></html>";

/// Declarations as values draw what they draw as the attribute's text, live and in a fresh frame, whether several
/// elements share them, and with an attribute over them.
#[test]
fn a_style_draws_what_the_attribute_does() {
    let mut set = Document::from_html("p", PAGE);
    let mut attr = Document::from_html("p", PAGE);
    set.update(viewport());
    attr.update(viewport());
    let styles = [
        "width: 60px; margin: 4px var(--gap); font-size: 30px",
        "background: red; opacity: 1 !important; width: calc(10% + 5px)",
        "width: 5cqw; height: inherit; border: 2px solid currentColor",
        "",
    ];
    for css in styles {
        let style = InlineStyle::parse(css).unwrap();
        for ids in [&["a"][..], &["b", "c"]] {
            for id in ids {
                let n = set.element_by_id(id).unwrap();
                set.set_style(n, &style);
                attr.set_attr(n, "style", Some(css));
            }
            step(&mut set, |_| {});
            attr.update(viewport());
            assert_eq!(
                set.frame(viewport()).display_list,
                attr.frame(viewport()).display_list,
                "{css} on {ids:?}"
            );
        }
    }
    // The attribute's win over it, and it's what's left when they go.
    let n = set.element_by_id("a").unwrap();
    let width = |doc: &mut Document| {
        step(doc, |_| {});
        doc.frame(viewport()).layout.box_of(n).unwrap().rect.w
    };
    set.set_style(n, InlineStyle::parse("width: 70px").unwrap());
    set.set_attr(n, "style", Some("width: 80px"));
    assert_eq!(width(&mut set), 80.0);
    set.set_attr(n, "style", None);
    assert_eq!(width(&mut set), 70.0);
    assert!(set.set_style(n, None));
    assert_eq!(width(&mut set), 30.0);
    assert!(set.diagnostics().is_empty(), "{:?}", set.diagnostics());
}

#[test]
fn the_same_style_again_changes_nothing() {
    let mut doc = Document::from_html("p", PAGE);
    doc.update(viewport());
    let a = doc.element_by_id("a").unwrap();
    let wide = |px: f32| InlineStyle::of([Decl::Width(Size::Length(Length::Px(px)))]);
    assert!(doc.set_style(a, wide(40.0)));
    doc.update(viewport());
    assert!(!doc.set_style(a, wide(40.0)));
    assert!(!doc.style_pending());
    for px in [41.0, 42.0] {
        assert!(doc.set_style(a, wide(px)));
        step(&mut doc, |_| {});
        assert_eq!(doc.frame(viewport()).layout.box_of(a).unwrap().rect.w, px);
    }
    // Only an element has one.
    let body = doc.body().unwrap();
    let text = doc.create_text(body, None, "x").unwrap();
    assert!(!doc.set_style(text, wide(1.0)));
    doc.remove(a).unwrap();
    assert!(!doc.set_style(a, wide(1.0)));
    assert!(doc.inline_style(a).is_none());
}

/// A template's copies have its style, and a style is any document's.
#[test]
fn copies_keep_a_style_and_documents_share_it() {
    let style = InlineStyle::parse("width: 44px").unwrap();
    let pages: Vec<_> = (0..2)
        .map(|_| {
            let mut doc = Document::from_html("p", PAGE);
            let a = doc.element_by_id("a").unwrap();
            doc.set_style(a, &style);
            let body = doc.body().unwrap();
            let copy = doc.insert_clone(body, None, a).unwrap();
            assert_eq!(doc.inline_style(copy), Some(&style));
            let frame = doc.frame(viewport());
            assert_eq!(frame.layout.box_of(copy).unwrap().rect.w, 44.0);
            frame.display_list
        })
        .collect();
    assert_eq!(pages[0], pages[1]);
}

#[cfg(feature = "components")]
#[test]
fn a_compiled_style_is_one_for_all_who_take_it() {
    let mut doc = Document::from_html("p", PAGE);
    let ids = ["a", "b"].map(|id| doc.element_by_id(id).unwrap());
    for n in ids {
        doc.set_style(n, crate::style! { width: 2 em; margin: 0 auto; color: # "3ecf8e" });
    }
    step(&mut doc, |_| {});
    let frame = doc.frame(viewport());
    for n in ids {
        assert_eq!(frame.layout.box_of(n).unwrap().rect.w, 32.0);
    }
    let [a, b] = ids.map(|n| doc.inline_style(n).unwrap().declarations().as_ptr());
    assert_eq!(a, b);
}
