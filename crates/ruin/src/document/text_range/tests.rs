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

/// Text the page makes, such as a list's numbers, is no part of a range over it.
#[test]
fn generated_text_is_left_out_of_ranges() {
    let doc = open(
        "<style>.q::before { content: 'Q' }</style>\
         <ol id=o><li>one</li><li class=q>two</li></ol>",
    );
    let r = TextRange::new(node(&doc, "o"), 0..6);
    assert_eq!(doc.range_text(&r), "one\ntwo");
}

/// White space between blocks, and what isn't shown, is where a range over a whole part of a page often starts or ends.
#[test]
fn a_range_may_start_and_end_in_what_isnt_laid_out() {
    let doc = open("<div id=d>\n <p>one</p>\n <p>two</p>\n <p style='display: none'>three</p>\n</div><p>four</p>");
    let d = node(&doc, "d");
    let all: usize = (doc.tree().descendants(d))
        .filter_map(|n| doc.tree().node(n).text())
        .map(str::len)
        .sum();
    assert_eq!(doc.range_text(&TextRange::new(d, 0..all)), "one\ntwo");
    assert_eq!(doc.range_text(&TextRange::new(d, 0..2)), "", "the white space alone");
}

/// A place has to be in the text, between two characters.
#[test]
fn places_are_checked() {
    let doc = open("<p id=p>caf\u{e9} <b>au</b> lait</p><hr id=h>");
    let p = node(&doc, "p");
    let check = |node, r: Range<usize>| doc.check_text(&TextRange::new(node, r));
    assert_eq!(check(p, 0..13), Ok(()));
    assert_eq!(check(p, 0..14), Err(SetError::Invalid), "past the end");
    assert_eq!(check(p, 0..4), Err(SetError::Invalid), "inside a letter");
    let h = node(&doc, "h");
    assert_eq!((check(h, 0..0), check(h, 0..1)), (Ok(()), Err(SetError::Invalid)));
}

/// A range's text and place in a drop cap and what follows it, and through a `::first-line`.
#[test]
fn ranges_go_through_first_letters_and_lines() {
    let doc = open(
        "<style>p::first-letter { float: left; font-size: 30px } p::first-line { text-transform: uppercase }</style>\
         <p id=p>Once upon a time</p>",
    );
    let p = node(&doc, "p");
    let found = doc.find_text("once upon");
    assert_eq!(found.len(), 1);
    assert_eq!(source(&doc, &found[0]), "Once upon");
    assert_eq!(doc.range_text(&found[0]), "ONCE UPON");
    assert_eq!(doc.text_rects(&found[0]).len(), 2, "the letter, and the rest");
    assert_eq!(doc.range_text(&TextRange::new(p, 0..1)), "O");
    assert_eq!(doc.range_text(&TextRange::new(p, 1..4)), "NCE");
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

#[test]
fn empty_elements_arent_in_what_text_says() {
    let doc =
        open("<p id=p>nee<i style='padding: 0 4px'></i>dle <b style='line-height: 3'></b>and mi\u{200c}ravad</p>");
    let found = doc.find_text("needle and");
    assert_eq!(found.len(), 1);
    assert_eq!(doc.range_text(&found[0]), "needle and");
    // The same letter is one of the text's own in Persian.
    let found = doc.find_text("mi\u{200c}ravad");
    assert_eq!(found.len(), 1);
    assert_eq!(doc.range_text(&found[0]), "mi\u{200c}ravad");
}

/// What lets a line break between a picture and a comma isn't text.
#[test]
fn text_beside_an_inline_box_is_what_the_page_says() {
    let doc = open("<p>red (<i style='display: inline-block; width: 9px'></i>), blue</p>");
    let found = doc.find_text("), blue");
    assert_eq!(found.len(), 1);
    assert_eq!(doc.range_text(&found[0]), "), blue");
    let all = doc.find_text("red")[0].start.node;
    let whole = TextRange {
        start: TextPosition { node: all, at: 0 },
        end: found[0].end,
    };
    let text = doc.range_text(&whole);
    assert!(!text.contains('\u{200b}'), "{text:?}");
}
