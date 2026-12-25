use super::*;
use crate::document::{Cmd, FocusFrom, NodeId, User, Viewport};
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
    assert!(step(&mut doc, |doc| doc.highlight("word", found.clone())));
    assert!(!step(&mut doc, |doc| doc.highlight("word", found.clone())), "as it was");
    assert_eq!(
        inks(&doc),
        [(WHITE, 3), (BLACK, 5), (WHITE, 3), (Color::from_hex(0x0000ff), 3)]
    );
    assert_eq!(doc.media.highlights.len(), 3);
    // Over it, its background alone.
    let all = TextRange::new(id(&doc, "p"), 0..7);
    step(&mut doc, |doc| doc.highlight_over("late", 1, vec![all]));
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
    step(&mut doc, |doc| doc.highlight("late", Vec::new()));
    step(&mut doc, |doc| doc.highlight("word", Vec::new()));
    assert!(doc.media.highlights.is_empty());
    // A name no rule styles draws nothing.
    step(&mut doc, |doc| doc.highlight("nobody", found));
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
    step(&mut doc, |doc| doc.mark_text(TextMark::Misspelled, found));
    assert_eq!(waves(&doc), 1, "the page draws the other its own way");
    assert_eq!(fills(&doc).last().unwrap().0, Color::from_hex(0x0000ff));
    let cat = doc.find_text("cat");
    step(&mut doc, |doc| doc.mark_text(TextMark::Ungrammatical, cat.clone()));
    assert_eq!(waves(&doc), 2);
    step(&mut doc, |doc| doc.mark_text(TextMark::Target, cat));
    assert!(fills(&doc).iter().any(|f| f.0 == Color::from_hex(0xe9d2fd)));
}

#[test]
fn a_highlights_rules_change_without_layout() {
    let mut doc = open(
        ".on::highlight(w) { color: white; text-decoration: line-through } ::highlight(w) { background-color: #102030 }",
        "<p id=\"p\">some <b>bold</b> words</p>",
    );
    let r = TextRange::new(id(&doc, "p"), 2..12);
    step(&mut doc, |doc| doc.highlight("w", vec![r]));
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
            "unsupported-selector",
            "unsupported-selector"
        ],
        "{:?}",
        doc.diagnostics()
    );
}

/// What's selected in a text field is drawn as the page's `::selection` says, and with the user's box without one.
#[test]
fn a_page_styles_what_is_selected_in_a_field() {
    let css = "input, textarea { border: 0; padding: 0; margin: 0; color: #000 }
               .on ::selection { color: #fff; background: #00f }
               ruin-caret { display: none }";
    let doc = &mut open(
        css,
        "<div id='d' class='on'><input id='i' value='hello'><input id='p' type='password' value='hello'>
         <textarea id='a'>one two</textarea></div>",
    );
    let (i, p, a, d) = (id(doc, "i"), id(doc, "p"), id(doc, "a"), id(doc, "d"));
    let user = User::FIRST;
    let blue = Color::from_hex(0x00_00_ff);
    let selected = |doc: &Document| fills(doc).iter().filter(|(c, w)| *c == blue && *w > 1.0).count();
    let white = |doc: &Document| {
        inks(doc)
            .iter()
            .filter(|(c, _)| *c == WHITE)
            .map(|(_, n)| n)
            .sum::<usize>()
    };
    let own_box = |doc: &Document| {
        let tree = doc.tree();
        tree.descendants(tree.root())
            .filter(|&n| doc.tag_name(n) == Some("ruin-selection"))
            .any(|n| tree.element(n).unwrap().has_class(doc.atoms().get("on").unwrap()))
    };
    for field in [i, p, a] {
        step(doc, |d| d.focus(user, Some(field), FocusFrom::Keyboard));
        step(doc, |d| d.select(user, 1, 4));
        assert_eq!((selected(doc), white(doc), own_box(doc)), (1, 3, false));
        step(doc, |d| d.select(user, 2, 4));
        assert_eq!((selected(doc), white(doc)), (1, 2));
        step(doc, |d| d.insert_text(user, "x"));
        assert_eq!((selected(doc), white(doc)), (0, 0));
    }
    // Without the rule, the box; and with it again, not.
    step(doc, |d| d.select(user, 0, 3));
    step(doc, |doc| doc.set_class(d, "on", false));
    assert_eq!((selected(doc), white(doc), own_box(doc)), (0, 0, true));
    step(doc, |doc| doc.set_class(d, "on", true));
    assert_eq!((selected(doc), white(doc), own_box(doc)), (1, 3, false));
    step(doc, |d| d.focus(user, None, FocusFrom::Keyboard));
    assert_eq!((selected(doc), white(doc)), (0, 0));
}
