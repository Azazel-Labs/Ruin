use super::*;
use crate::document::{Cmd, NodeId, User, Viewport};
use crate::paint::Paint;

const VIEW: Viewport = Viewport {
    width: 400.0,
    height: 200.0,
    auto_height: false,
};

fn open(css: &str, body: &str) -> Document {
    let html = format!(
        "<html><head><style>body {{ margin: 0; font-size: 16px }} p {{ margin: 0 }} {css}</style></head><body>{body}</body></html>"
    );
    let mut doc = Document::from_html("highlight.html", &html);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc.update(VIEW);
    doc
}

/// Makes a change, brings the frame up to date and checks it against a fresh one.
fn step<T>(doc: &mut Document, change: impl FnOnce(&mut Document) -> T) -> T {
    let out = change(doc);
    let damage = doc.update(VIEW);
    let live = doc.current().unwrap().display_list.clone();
    let fresh = doc.frame(VIEW).display_list;
    assert_eq!(live, fresh, "after {damage:?}");
    out
}

fn id(doc: &Document, name: &str) -> NodeId {
    doc.element_by_id(name).unwrap()
}

/// The colors of the glyphs drawn, with how many in each, in the order drawn.
fn inks(doc: &Document) -> Vec<(Color, usize)> {
    let list = &doc.current().unwrap().display_list;
    let glyphs = list.cmds.iter().filter_map(|c| match c {
        Cmd::Glyphs { color, glyphs, .. } => Some((*color, glyphs.range().len())),
        _ => None,
    });
    glyphs.collect()
}

/// The solid colors filled, with how wide.
fn fills(doc: &Document) -> Vec<(Color, f32)> {
    let list = &doc.current().unwrap().display_list;
    let fills = list.cmds.iter().filter_map(|c| match c {
        Cmd::Fill {
            paint: Paint::Solid(color),
            shape,
            ..
        } => Some((*color, shape.rect.w)),
        _ => None,
    });
    fills.collect()
}

const WHITE: Color = Color::WHITE;
const BLACK: Color = Color::BLACK;

#[test]
fn a_page_colors_what_is_selected() {
    let mut doc = open(
        "p::selection { color: white; background-color: #102030 }",
        "<p>All of it</p>",
    );
    step(&mut doc, |doc| doc.select_page(User::FIRST));
    assert_eq!(inks(&doc), [(WHITE, 9)]);
    let fills = fills(&doc);
    assert_eq!(fills.last().unwrap().0, Color::from_hex(0x102030));
    step(&mut doc, |doc| doc.clear_page_selection(User::FIRST));
    assert_eq!(inks(&doc), [(BLACK, 9)]);
}

#[test]
fn a_selection_a_page_leaves_alone_is_the_users_color() {
    let mut doc = open("p::selection { text-shadow: 1px 1px red }", "<p>Text</p>");
    step(&mut doc, |doc| doc.select_page(User::FIRST));
    assert_eq!(
        fills(&doc).last().unwrap().0,
        Color::from_hex(COLORS[0]).with_alpha(0.35)
    );
    assert_eq!(inks(&doc), [(Color::from_hex(0xff0000), 4), (BLACK, 4)]);
    // Setting one color leaves out both of the default's, as in browsers.
    let mut doc = open("::selection { color: white }", "<p>Text</p>");
    let before = fills(&doc).len();
    step(&mut doc, |doc| doc.select_page(User::FIRST));
    assert_eq!(fills(&doc).len(), before);
    assert_eq!(inks(&doc), [(WHITE, 4)]);
}

/// Each kind of highlight inherits from the same of the element's parent, not from the element.
#[test]
fn highlights_inherit_from_highlights() {
    let mut doc = open(
        "body::selection { color: #010101; background-color: #020202 }
         .b { color: #030303 } .b::selection { background-color: #040404 }
         .c::selection { color: inherit; background-color: transparent }",
        "<p>one<span class=\"b\">two</span><span class=\"c\">six</span></p>",
    );
    step(&mut doc, |doc| doc.select_page(User::FIRST));
    let one = Color::from_hex(0x010101);
    assert_eq!(inks(&doc).iter().map(|i| i.1).sum::<usize>(), 9);
    assert!(inks(&doc).iter().all(|i| i.0 == one));
    let filled: Vec<_> = fills(&doc).iter().map(|f| f.0).collect();
    assert!(
        filled.ends_with(&[Color::from_hex(0x020202), Color::from_hex(0x040404)]),
        "{filled:?}"
    );
}

#[test]
fn an_app_highlights_text_by_name() {
    let mut doc = open(
        "::highlight(word) { color: white; background-color: #102030 }
         ::highlight(late) { background-color: #405060 }
         #q::highlight(word) { color: #0000ff }",
        "<p id=\"p\">one two one</p><p id=\"q\">one</p>",
    );
    let found = doc.find_text("one");
    assert_eq!(step(&mut doc, |doc| doc.set_highlight("word", &found)), Change::Changed);
    assert_eq!(
        step(&mut doc, |doc| doc.set_highlight("word", &found)),
        Change::Unchanged
    );
    assert_eq!(
        inks(&doc),
        [(WHITE, 3), (BLACK, 5), (WHITE, 3), (Color::from_hex(0x0000ff), 3)]
    );
    assert_eq!(doc.media.highlights.len(), 3);
    // Over it, its background alone.
    let all = TextRange::new(id(&doc, "p"), 0..7);
    step(&mut doc, |doc| doc.set_highlight("late", &[all]));
    let filled: Vec<_> = fills(&doc).iter().map(|f| f.0).collect();
    let (word, late) = (Color::from_hex(0x102030), Color::from_hex(0x405060));
    assert!(
        filled.ends_with(&[word, word, late, word]) || filled.ends_with(&[word, late, word, word]),
        "{filled:?}"
    );
    assert_eq!(inks(&doc)[0], (WHITE, 3), "its color shows through");
    // It stays with its text as that changes, and goes when it's taken away.
    let text = doc.tree().node(id(&doc, "p")).first_child().unwrap();
    step(&mut doc, |doc| doc.set_text(text, "other words here"));
    step(&mut doc, |doc| doc.set_highlight("late", &[]));
    step(&mut doc, |doc| doc.set_highlight("word", &[]));
    assert!(doc.media.highlights.is_empty());
    // A name no rule styles draws nothing.
    step(&mut doc, |doc| doc.set_highlight("nobody", &found));
    assert!(doc.media.highlights.is_empty());
}

#[test]
fn checked_and_linked_text_is_marked_as_browsers_do() {
    let mut doc = open(
        "#own::spelling-error { text-decoration: underline 2px solid blue }",
        "<p id=\"p\">teh cat</p><p id=\"own\">teh</p>",
    );
    let found = doc.find_text("teh");
    let waves = |doc: &Document| {
        let list = &doc.current().unwrap().display_list;
        list.cmds.iter().filter(|c| matches!(c, Cmd::Path { .. })).count()
    };
    step(&mut doc, |doc| doc.set_text_marks(TextMark::SpellingError, &found));
    assert_eq!(waves(&doc), 1, "the page draws the other its own way");
    assert_eq!(fills(&doc).last().unwrap().0, Color::from_hex(0x0000ff));
    let cat = doc.find_text("cat");
    step(&mut doc, |doc| doc.set_text_marks(TextMark::GrammarError, &cat));
    assert_eq!(waves(&doc), 2);
    step(&mut doc, |doc| doc.set_text_marks(TextMark::Target, &cat));
    assert!(fills(&doc).iter().any(|f| f.0 == Color::from_hex(0xe9d2fd)));
}

#[test]
fn a_highlights_rules_change_without_layout() {
    let mut doc = open(
        ".on::highlight(w) { color: white; text-decoration: line-through } ::highlight(w) { background-color: #102030 }",
        "<p id=\"p\">some <b>bold</b> words</p>",
    );
    let r = TextRange::new(id(&doc, "p"), 2..12);
    step(&mut doc, |doc| doc.set_highlight("w", &[r]));
    assert_eq!(inks(&doc).len(), 3);
    let p = id(&doc, "p");
    step(&mut doc, |doc| doc.set_class(p, "on", true));
    assert_eq!(
        inks(&doc).iter().filter(|i| i.0 == WHITE).map(|i| i.1).sum::<usize>(),
        10
    );
    step(&mut doc, |doc| doc.set_class(p, "on", false));
    assert!(inks(&doc).iter().all(|i| i.0 == BLACK));
}

/// Text drawn in no color of its own shows in a highlight's.
#[test]
fn a_highlight_shows_transparent_text() {
    let mut doc = open(
        "p { color: transparent } ::selection { color: white; background-color: black }",
        "<p>Secret</p>",
    );
    assert!(inks(&doc).is_empty());
    step(&mut doc, |doc| doc.select_page(User::FIRST));
    assert_eq!(inks(&doc), [(WHITE, 6)]);
}

#[test]
fn a_highlight_cant_move_text() {
    let doc = Document::from_html(
        "bad.html",
        "<html><head><style>
            p::selection { margin: 4px; font-size: 20px; background: red; --x: 1 }
            p, p::selection { padding: 0 }
            ::highlight() { color: red }
            ::part { color: red }
        </style></head><body><p>x</p></body></html>",
    );
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(
        codes,
        [
            "not-in-pseudo-element",
            "not-in-pseudo-element",
            "not-in-pseudo-element",
            "unsupported-selector",
            "unsupported-selector"
        ],
        "{:?}",
        doc.diagnostics()
    );
}

/// Of highlights that overlap, the one of the higher priority is on top, or else the later one.
#[test]
fn highlights_stack_by_priority() {
    let mut doc = open(
        "::highlight(a) { color: #ff0000 } ::highlight(b) { color: #00ff00 } ::selection { color: #0000ff }",
        "<p id=\"p\">text</p>",
    );
    let all = [TextRange::new(id(&doc, "p"), 0..4)];
    let top = |doc: &Document| inks(doc)[0].0;
    let (a, b) = (Color::from_hex(0xff0000), Color::from_hex(0x00ff00));
    // One set before there's any such highlight counts too.
    assert_eq!(step(&mut doc, |d| d.set_highlight_priority("a", 2)), Change::Changed);
    step(&mut doc, |d| d.set_highlight("a", &all));
    step(&mut doc, |d| d.set_highlight("b", &all));
    assert_eq!(top(&doc), a);
    assert_eq!(step(&mut doc, |d| d.set_highlight_priority("a", 2)), Change::Unchanged);
    step(&mut doc, |d| d.set_highlight_priority("a", 0));
    assert_eq!(top(&doc), b);
    step(&mut doc, |d| d.set_highlight_priority("b", -1));
    assert_eq!(top(&doc), a);
    step(&mut doc, |d| d.select_page(User::FIRST));
    assert_eq!(top(&doc), Color::from_hex(0x0000ff), "a selection is over them all");
}

/// Text in several ranges of one highlight is drawn in it once, so what shows through isn't darker there.
#[test]
fn ranges_of_one_highlight_that_overlap_are_drawn_once() {
    let mut doc = open(
        "::highlight(a) { background-color: #ff000080 }",
        "<p id=\"p\">some text</p>",
    );
    let p = id(&doc, "p");
    let before = fills(&doc).len();
    let ranges = [
        TextRange::new(p, 3..8),
        TextRange::new(p, 0..6),
        TextRange::new(p, 4..5),
    ];
    step(&mut doc, |d| d.set_highlight("a", &ranges));
    assert_eq!(fills(&doc).len(), before + 1);
}

#[test]
fn what_cant_be_marked_is_refused_and_changes_nothing() {
    let mut doc = open(
        "::highlight(a) { color: white }",
        "<p id=\"p\">\u{e9}t\u{e9}</p><p id=\"q\">x</p>",
    );
    let (p, q) = (id(&doc, "p"), id(&doc, "q"));
    let good = TextRange::new(p, 0..5);
    step(&mut doc, |d| d.set_highlight("a", &[good]));
    let invalid = Change::Failed(SetError::Invalid);
    assert_eq!(doc.set_highlight("", &[good]), invalid);
    assert_eq!(doc.set_highlight_priority("", 1), invalid);
    assert_eq!(doc.set_highlight("a", &[good, TextRange::new(p, 0..6)]), invalid);
    assert_eq!(
        doc.set_text_marks(TextMark::Target, &[TextRange::new(p, 1..2)]),
        invalid
    );
    doc.remove(q).unwrap();
    assert_eq!(
        doc.set_highlight("a", &[TextRange::new(q, 0..1)]),
        Change::Failed(SetError::Gone)
    );
    step(&mut doc, |_| ());
    assert_eq!(inks(&doc), [(WHITE, 3)]);
}

/// A highlight's shadow is under the text and all its lines but the one through it.
#[test]
fn highlights_draw_lines_and_shadows() {
    let mut doc = open(
        "::highlight(a) { color: #ff0000; text-shadow: 2px 1px #0000ff; text-decoration: line-through #00ff00 }",
        "<p id=\"p\">text</p>",
    );
    let r = TextRange::new(id(&doc, "p"), 0..2);
    step(&mut doc, |d| d.set_highlight("a", &[r]));
    let (blue, red) = (Color::from_hex(0x0000ff), Color::from_hex(0xff0000));
    assert_eq!(inks(&doc), [(blue, 2), (red, 2), (BLACK, 2)]);
    assert_eq!(fills(&doc).last().unwrap().0, Color::from_hex(0x00ff00));
}

/// A highlight stays with its text through a drop cap, and its color wins over a first line's.
#[test]
fn highlights_go_through_first_letters_and_lines() {
    let mut doc = open(
        "p::first-letter { float: left; color: #00ff00 } p::first-line { color: #0000ff }
         ::highlight(a) { color: #ff0000 }",
        "<p id=\"p\">one<br>two</p>",
    );
    let r = TextRange::new(id(&doc, "p"), 0..4);
    step(&mut doc, |d| d.set_highlight("a", &[r]));
    let red = inks(&doc)
        .iter()
        .filter(|i| i.0 == Color::from_hex(0xff0000))
        .map(|i| i.1)
        .sum::<usize>();
    assert_eq!(red, 4);
}
