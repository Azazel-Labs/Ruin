use super::*;
use crate::document::Viewport;

const VIEW: Viewport = Viewport {
    width: 400.0,
    height: 300.0,
    auto_height: false,
};

fn open(body: &str) -> Document {
    let html = format!(
        "<html><head><style>body {{ margin: 0; font-size: 14px }} p {{ margin: 0 }}</style></head><body>{body}</body></html>"
    );
    let mut doc = Document::from_html("range.html", &html);
    doc.update(VIEW);
    doc
}

fn node(doc: &Document, id: &str) -> NodeId {
    doc.element_by_id(id).unwrap()
}

/// The document's own bytes of `r`, when both ends are in one text node.
fn source<'a>(doc: &'a Document, r: &TextRange) -> &'a str {
    assert_eq!(r.start.node, r.end.node);
    let NodeKind::Text(t) = &doc.tree().node(r.start.node).kind else {
        panic!("a text node")
    };
    &t[r.start.at..r.end.at]
}

#[test]
fn text_is_found_in_the_documents_own_nodes() {
    let doc = open("<p id=p>One\n   needle  in\ta <b>nee</b>dle stack</p><p>NEEDLE</p>");
    let found = doc.find_text("needle");
    assert_eq!(found.len(), 3);
    assert_eq!(source(&doc, &found[0]), "needle");
    assert_ne!(found[1].start.node, found[1].end.node, "across an inline element");
    assert_eq!(source(&doc, &found[2]), "NEEDLE", "in any case");
    // White space matches any, as it's laid out.
    let found = doc.find_text(" one needle in a needle ");
    assert_eq!(found.len(), 1);
    assert_eq!(doc.range_text(&found[0]), "One needle in a needle");
    assert!(doc.find_text("stack needle").is_empty(), "not from block to block");
    assert!(doc.find_text("  ").is_empty());
}

#[test]
fn hidden_and_generated_text_isnt_found() {
    let doc = open(
        "<style>.q::before { content: 'word ' } .v { visibility: hidden }</style>\
         <p class=q>word</p><p style='display: none'>word</p><p class=v>word</p>",
    );
    let found = doc.find_text("word");
    assert_eq!(found.len(), 1);
    assert_eq!(source(&doc, &found[0]), "word");
}

#[test]
fn ranges_are_placed_through_collapsed_and_transformed_text() {
    let doc = open(
        "<p id=a>  Two   spaces</p><p id=b style='text-transform: uppercase'>stra\u{df}e weg</p>\
         <p id=c>a<br>b <img> c<span style='display: inline-block'>box</span> d</p><pre id=d>x\n\ty  z</pre>",
    );
    let text = |id: &str, r: Range<usize>| doc.range_text(&TextRange::new(node(&doc, id), r));
    assert_eq!(text("a", 2..5), "Two");
    assert_eq!(text("a", 0..5), "Two", "from white space that isn't laid out");
    assert_eq!(text("a", 6..14), " spaces".trim_start(), "in the middle of a run of it");
    assert_eq!(text("a", 0..100), "Two spaces");
    assert_eq!(text("b", 0..7), "STRASSE", "a letter drawn as two");
    assert_eq!(text("b", 8..11), "WEG");
    assert_eq!(text("c", 0..1), "a");
    assert_eq!(text("c", 1..2), "b");
    assert_eq!(text("d", 0..7), "x\n y  z", "a tab is laid out as a space");
    assert_eq!(text("a", 3..3), "");
    // Over whole blocks.
    let r = TextRange {
        start: TextPosition {
            node: node(&doc, "a"),
            at: 8,
        },
        end: TextPosition {
            node: node(&doc, "b"),
            at: 4,
        },
    };
    assert_eq!(doc.range_text(&r), "spaces\nSTRA");
    let r = TextRange {
        start: r.end,
        end: r.start,
    };
    assert_eq!(doc.range_text(&r), "", "backwards");
}

#[test]
fn a_ranges_rectangles_are_its_lines() {
    let doc = open("<p id=p style='width: 60px; line-height: 20px'>first second third</p>");
    let p = node(&doc, "p");
    let rects = doc.text_rects(&TextRange::new(p, 6..18));
    assert_eq!(rects.len(), 2, "{rects:?}");
    assert_eq!((rects[0].x, rects[0].y, rects[0].h), (0.0, 20.0, 20.0));
    assert_eq!(rects[1].y, 40.0);
    assert!(doc.text_rects(&TextRange::new(p, 3..3)).is_empty());
}
