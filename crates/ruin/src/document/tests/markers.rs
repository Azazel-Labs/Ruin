//! Svg markers: a `marker`'s drawing on a path's vertices, turned along it and sized by its stroke.

use super::*;

const VP: Viewport = Viewport {
    width: 120.0,
    height: 80.0,
    auto_height: false,
};

/// A red arrowhead marker, 5 by 5 units with its point at the right, put on vertices by `refX` `reference`, with
/// `extra` on the marker; and shapes after it.
fn page(extra: &str, shapes: &str) -> String {
    format!(
        r#"<html><head><style>body{{margin:0;background:white}}</style></head><body><svg width="120" height="80">
        <defs><marker id="a" viewBox="0 0 5 5" markerWidth="5" markerHeight="5" refY="2.5" {extra}>
        <path d="M0 0 L5 2.5 L0 5 Z" fill="red"/></marker></defs>{shapes}</svg></body></html>"#
    )
}

/// The color of the pixel at `x`, `y`.
fn pixel(doc: &mut Document, x: u32, y: u32) -> [u8; 3] {
    doc.update(VP);
    let frame = doc.current().unwrap().clone();
    let image = doc.render(&frame, 1.0);
    let i = 4 * (y * image.width + x) as usize;
    [image.pixels[i], image.pixels[i + 1], image.pixels[i + 2]]
}

fn red(c: [u8; 3]) -> bool {
    c[0] > 200 && c[1] < 60 && c[2] < 60
}

#[test]
fn an_arrowhead_sits_on_the_lines_end_turned_along_it() {
    let line = r#"<line id="l" x1="10" y1="30" x2="80" y2="30" stroke="black" stroke-width="2" marker-end="url(#a)"/>
        <line x1="100" y1="10" x2="100" y2="50" stroke="black" stroke-width="2" marker-end="url(#a)"/>"#;
    let mut doc = Document::from_html("a.html", &page(r#"orient="auto""#, line));
    assert_eq!(doc.diagnostics(), &[]);
    // Twice the stroke's width: 10 by 10, from x 80, its point at 90.
    assert!(red(pixel(&mut doc, 83, 30)));
    assert!(red(pixel(&mut doc, 81, 26)));
    assert!(!red(pixel(&mut doc, 92, 30)));
    assert!(!red(pixel(&mut doc, 12, 30)), "only at the end");
    // The one down the page points down.
    assert!(red(pixel(&mut doc, 100, 53)));
    assert!(!red(pixel(&mut doc, 104, 51)));
    // It's hit as the line.
    assert_eq!(doc.hit_test(83.0, 33.0), doc.element_by_id("l"));
}

#[test]
fn start_mid_and_end_markers_go_on_their_vertices() {
    let shapes = r#"<polyline points="10 70 40 40 70 70" fill="none" stroke="black"
        style="marker: url(#a); marker-mid: none"/><path d="M90 10 h20" marker-mid="url(#a)" stroke="black"/>"#;
    let mut doc = Document::from_html("a.html", &page(r#"markerUnits="userSpaceOnUse" refX="2.5""#, shapes));
    assert_eq!(doc.diagnostics(), &[]);
    // In user units, centered on the vertex, unturned.
    assert!(red(pixel(&mut doc, 10, 70)));
    assert!(red(pixel(&mut doc, 70, 70)));
    assert!(!red(pixel(&mut doc, 40, 40)), "marker-mid: none");
    // A path with two vertices has no middle ones.
    assert!(!red(pixel(&mut doc, 90, 10)) && !red(pixel(&mut doc, 110, 10)));
}

#[test]
fn auto_start_reverse_turns_the_start_back_and_angles_turn_it_any_way() {
    let line = r#"<line x1="20" y1="30" x2="90" y2="30" stroke="black" marker-start="url(#a)" marker-end="url(#a)"/>"#;
    let mut doc = Document::from_html(
        "a.html",
        &page(r#"orient="auto-start-reverse" markerUnits="userSpaceOnUse""#, line),
    );
    // The start one points back, left of x 20; the end one on past 90.
    assert!(red(pixel(&mut doc, 17, 30)));
    assert!(!red(pixel(&mut doc, 22, 30)));
    assert!(red(pixel(&mut doc, 92, 30)));
    let mut doc = Document::from_html("a.html", &page(r#"orient="90deg" markerUnits="userSpaceOnUse""#, line));
    assert!(red(pixel(&mut doc, 19, 31)), "turned down");
    assert!(!red(pixel(&mut doc, 23, 30)));
}

#[test]
fn paint_order_can_put_markers_under_the_stroke() {
    let line = |order: &str| {
        format!(
            r#"<line x1="10" y1="30" x2="80" y2="30" stroke="black" stroke-width="2" marker-end="url(#a)"
            paint-order="{order}"/>"#
        )
    };
    let extra = r#"refX="2.5" markerUnits="userSpaceOnUse""#;
    let mut over = Document::from_html("a.html", &page(extra, &line("normal")));
    let mut under = Document::from_html("b.html", &page(extra, &line("markers")));
    assert!(red(pixel(&mut over, 79, 30)));
    assert!(pixel(&mut under, 79, 30)[0] < 60, "the stroke over it");
    assert!(red(pixel(&mut under, 78, 28)), "where the stroke isn't");
}

#[test]
fn changes_to_the_marker_and_the_shape_draw_as_fresh_frames() {
    let line = r#"<line id="l" x1="10" y1="30" x2="80" y2="30" stroke="black" stroke-width="2"/>"#;
    let mut doc = Document::from_html("a.html", &page("", line));
    doc.update(VP);
    let l = doc.element_by_id("l").unwrap();
    let marker = doc.element_by_id("a").unwrap();
    let check = |doc: &mut Document, what: &str| {
        doc.update(VP);
        let live = doc.current().unwrap().display_list.clone();
        assert_eq!(live, doc.frame(VP).display_list, "{what}");
    };
    assert!(doc.set_attr(l, "marker-end", Some("url(#a)")).changed());
    check(&mut doc, "marker set");
    assert!(red(pixel(&mut doc, 81, 30)));
    assert!(doc.set_attr(marker, "orient", Some("180")).changed());
    check(&mut doc, "marker turned");
    assert!(red(pixel(&mut doc, 78, 26)));
    assert!(!red(pixel(&mut doc, 83, 30)));
    assert!(doc.set_attr(l, "style", Some("marker: none")).changed());
    check(&mut doc, "marker off");
    assert!(!red(pixel(&mut doc, 78, 26)));
}

#[test]
fn markers_name_marker_elements_in_the_page_by_id() {
    for decl in ["marker-end: url(other.svg#a)", "marker-start: 3", "marker: auto"] {
        let doc = Document::from_html(
            "a.html",
            &format!("<html><head><style>path{{{decl}}}</style></head><body></body></html>"),
        );
        assert!(!doc.diagnostics().is_empty(), "`{decl}` is diagnosed");
    }
}
