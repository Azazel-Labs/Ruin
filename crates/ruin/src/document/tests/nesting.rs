use super::*;

/// Nested rules style the page as their flat forms would: relative selectors, `&` compounds, nested media
/// following the viewport, declarations after a nested rule, and class changes restyling through them.
#[test]
fn nested_rules_style_and_restyle_the_page() {
    let mut doc = Document::from_html(
        "nesting.html",
        r"<style>
        .card {
            width: 100px; height: 10px;
            .title { width: 30px; height: 5px; }
            > .side { width: 20px; height: 5px; }
            &.wide { width: 200px; }
            @media (min-width: 5000px) { width: 50px; }
            height: 12px;
        }
        </style><div class='card' id='c'><p class='title' id='t'></p><div class='side' id='s'></div></div>",
    );
    let (c, t, s) = (
        doc.element_by_id("c").unwrap(),
        doc.element_by_id("t").unwrap(),
        doc.element_by_id("s").unwrap(),
    );
    step(&mut doc, |_| {});
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let size = |doc: &Document, n| doc.element_rect(n).map(|r| (r.w, r.h));
    assert_eq!(size(&doc, t), Some((30.0, 5.0)));
    assert_eq!(size(&doc, s), Some((20.0, 5.0)));
    assert_eq!(
        size(&doc, c).unwrap().0,
        100.0,
        "the media block doesn't apply at this width"
    );
    assert!(
        doc.element_rect(c).unwrap().h >= 12.0,
        "the declaration after the nested rules applies"
    );
    step(&mut doc, |d| {
        d.set_class(c, "wide", true);
    });
    assert_eq!(size(&doc, c).unwrap().0, 200.0);
}
