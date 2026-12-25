//! `Document::set_style`: declarations as values, against the same in a `style` attribute and a fresh frame.

use super::*;
use crate::jobs::Pool;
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

/// `style!` with values of the program's in it says what the same text does, and what it can't read is reported and
/// left out, the rest kept.
#[test]
#[cfg(feature = "components")]
fn a_style_takes_the_programs_values() {
    let (w, gap, color) = (62.5, 4, String::from("#3fcf8e"));
    let styles = [
        (crate::style! { width: {w}% }, "width: 62.5%"),
        (crate::style! { margin-left: -{w}px; }, "margin-left: -62.5px"),
        (
            crate::style! { color: #{"3e"}{"cf8e"}; padding:{gap}px {gap}{gap}px },
            "color: #3ecf8e; padding: 4px 44px",
        ),
        (
            crate::style! { height: 4px; color: {color} !important; margin: {gap + 1}px auto; opacity: 0.5; order: 2 },
            "height: 4px; color: #3fcf8e !important; margin: 5px auto; opacity: 0.5; order: 2",
        ),
        (
            crate::style! {
                width: calc({w}px + 1cqw); --accent: {color};
                background: linear-gradient(90deg, {&color} {[10, 20][1]}%, white)
            },
            "width: calc(62.5px + 1cqw); --accent: #3fcf8e; background: linear-gradient(90deg, #3fcf8e 20%, white)",
        ),
    ];
    for (style, text) in &styles {
        assert_eq!(Some(style), InlineStyle::parse(text).ok().as_ref(), "{text}");
    }
}

#[test]
#[cfg(feature = "components")]
fn a_value_a_style_cant_read_is_reported_and_left_out() {
    let mut doc = Document::from_html("p", PAGE);
    let n = doc.element_by_id("a").unwrap();
    for (value, code) in [("wide", "invalid-value"), ("9px; height: 9px", "invalid-value")] {
        let mut doc = Document::from_html("p", PAGE);
        let style = crate::style! { height: 70px; width: {value} };
        assert_eq!(style, style.clone());
        assert!(doc.set_style(n, &style));
        doc.update(viewport());
        let found: Vec<_> = (doc.current().unwrap().diagnostics)
            .iter()
            .map(|d| (d.code, d.message.as_str()))
            .collect();
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].0, code, "{found:?}");
        assert!(found[0].1.contains(value), "{found:?}");
        let rect = doc.frame(viewport()).layout.box_of(n).unwrap().rect;
        assert_eq!((rect.w, rect.h), (30.0, 70.0));
        // The same again changes nothing, and a good one is as if the bad never was.
        assert!(!doc.set_style(n, &style));
    }
    // In quotes, a `;` ends nothing.
    let quoted = "'a;b'";
    assert!(doc.set_style(n, crate::style! { content: {quoted} }));
    doc.update(viewport());
    assert!(doc.current().unwrap().diagnostics.is_empty());
}

/// On threads as on one, on svg and MathML elements as on others, with changes that reach many elements at once.
#[test]
fn styles_draw_the_same_on_threads_and_in_svg_and_mathml() {
    let mut html = String::from(
        "<style>body { margin: 0 } i { display: inline-block; width: 9px; height: 9px } .on i { background: green }</style>
        <math id=math><mfrac id=frac><mn>1</mn><mi id=x>x</mi></mfrac></math>
        <svg id=svg width=40 height=40><rect id=rect width=20 height=20 fill=red /></svg><div id=many>",
    );
    for i in 0..600 {
        html.push_str(&format!("<i id=i{i}>a</i>"));
    }
    let pages = [Pool::serial(), Pool::new(crate::jobs::Scoped(4))].map(|jobs| {
        let mut set = Document::from_html("p", &html);
        let mut attr = Document::from_html("p", &html);
        set.set_jobs(jobs);
        let mut lists = Vec::new();
        for (step, css) in [
            "width: 12px; color: red",
            "width: 3cqw; font-size: 20px; fill: blue",
            "opacity: 0.5; padding: 2px",
        ]
        .into_iter()
        .enumerate()
        {
            let style = InlineStyle::parse(css).unwrap();
            for id in ["math", "frac", "x", "svg", "rect", "many"]
                .map(String::from)
                .into_iter()
                .chain((0..600).step_by(step + 1).map(|i| format!("i{i}")))
            {
                let n = set.element_by_id(&id).unwrap();
                assert!(set.set_style(n, &style), "{id}");
                attr.set_attr(n, "style", Some(css));
            }
            for doc in [&mut set, &mut attr] {
                let many = doc.element_by_id("many").unwrap();
                doc.set_class(many, "on", step == 1);
                doc.update(viewport());
                assert_eq!(
                    doc.current().unwrap().display_list.clone(),
                    doc.frame(viewport()).display_list
                );
            }
            lists.push(set.current().unwrap().display_list.clone());
            assert_eq!(lists[step], attr.current().unwrap().display_list, "{css}");
        }
        lists
    });
    assert_eq!(pages[0], pages[1]);
}
