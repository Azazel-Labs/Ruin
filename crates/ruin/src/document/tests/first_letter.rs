//! `::first-letter`: which letter it is, its style, drop caps, and following the text and the page as they change.

use super::*;
use crate::layout::TextLayout;
use crate::style::values::Color;

const RED: Color = Color::rgba(1.0, 0.0, 0.0, 1.0);

fn open(css: &str, body: &str) -> Document {
    let html = format!(
        "<html><head><style>body {{ margin: 0; font-size: 16px; line-height: 20px }} p {{ margin: 0 }} {css}</style></head><body>{body}</body></html>"
    );
    let mut doc = Document::from_html("letter.html", &html);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc.update(viewport());
    doc
}

fn id(doc: &Document, name: &str) -> NodeId {
    doc.element_by_id(name).unwrap()
}

fn texts(doc: &Document) -> &[TextLayout] {
    &doc.current().unwrap().layout.texts
}

/// The text laid out in `::first-letter` boxes, in no order, each with its color.
fn letters(doc: &Document) -> Vec<(String, Color)> {
    let (tree, styles) = (doc.tree(), &doc.current().unwrap().styles);
    let mut out: Vec<_> = tree
        .first_letters()
        .map(|(_, n, _)| {
            let t = tree.node(n).first_child().unwrap();
            (tree.node(t).text().unwrap().to_owned(), styles.get(n).unwrap().color)
        })
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

fn letter(doc: &Document) -> String {
    letters(doc).into_iter().map(|l| l.0).collect::<Vec<_>>().join("|")
}

#[test]
fn the_first_letter_is_styled_in_its_line() {
    let mut doc = open(
        "p::first-letter { color: red; font-size: 32px }",
        "<p id='p'>“Once upon a time</p><p id='q'>\n  <b>Bold</b> text</p>",
    );
    assert_eq!(letters(&doc), [("B".to_owned(), RED), ("“O".to_owned(), RED)]);
    // One line of text still, the letter's part in its own size.
    let t = &texts(&doc)[0];
    assert_eq!(&*t.content.text, "“Once upon a time");
    let sizes: Vec<_> = t.content.runs.iter().map(|r| (r.range.clone(), r.size)).collect();
    assert_eq!(sizes, [(0..4, 32.0), (4..19, 16.0)]);
    // In the element its text is in: bold here.
    let (_, b, _) = doc.tree().first_letters().find(|l| l.2.owner == id(&doc, "q")).unwrap();
    let style = doc.current().unwrap().styles.get(b).unwrap();
    assert_eq!((style.font_weight, style.font_size), (700, 32.0));
    // It isn't in the document's own structure, and the text is whole there.
    let p = id(&doc, "p");
    assert_eq!(doc.tree().children(p).count(), 1);
    let r = doc.current().unwrap().layout.texts[0].rect;
    assert_eq!(doc.hit_test(r.x + 12.0, r.y + 5.0), Some(p));
    step(&mut doc, |_| ());
}

/// A letter's change, and what comes to be before it, are as a fresh frame has them.
#[test]
fn it_follows_the_text_and_the_page() {
    let mut doc = open(
        ".on::first-letter, li::first-letter { color: red }",
        "<div id='d' class='on'><p id='p'>Once upon</p><p id='q'>a time</p></div><ul><li>item</li></ul>",
    );
    assert_eq!(letter(&doc), "O|i");
    let (d, p, q) = (id(&doc, "d"), id(&doc, "p"), id(&doc, "q"));
    let text = |doc: &Document| {
        texts(doc)
            .iter()
            .map(|t| t.content.text.to_string())
            .collect::<Vec<_>>()
    };
    step(&mut doc, |d| _ = d.set_text(p, "Once more"));
    assert_eq!((letter(&doc).as_str(), text(&doc)[0].as_str()), ("O|i", "Once more"));
    step(&mut doc, |d| _ = d.set_text(p, "(Now) then"));
    assert_eq!((letter(&doc).as_str(), text(&doc)[0].as_str()), ("(N|i", "(Now) then"));
    step(&mut doc, |d| _ = d.set_text(p, "I"));
    assert_eq!((letter(&doc).as_str(), text(&doc)[0].as_str()), ("I|i", "I"));
    // What's after an empty block isn't in the first line.
    step(&mut doc, |d| _ = d.set_text(p, "  "));
    assert_eq!(letter(&doc), "i");
    step(&mut doc, |d| _ = d.set_text(p, "Again"));
    assert_eq!(letter(&doc), "A|i");
    step(&mut doc, |doc| _ = doc.set_class(d, "on", false));
    assert_eq!(letter(&doc), "i");
    step(&mut doc, |doc| _ = doc.set_class(d, "on", true));
    assert_eq!(letter(&doc), "A|i");
    step(&mut doc, |d| _ = d.set_attr(p, "style", Some("display: none")));
    assert_eq!(letter(&doc), "a|i");
    step(&mut doc, |d| _ = d.set_attr(p, "style", None));
    step(&mut doc, |d| d.remove(p).unwrap());
    assert_eq!(letter(&doc), "a|i");
    let new = step_with(&mut doc, |doc| doc.create_text(d, Some(q), "First").unwrap());
    assert_eq!(letter(&doc), "F|i");
    step(&mut doc, |d| d.remove(new).unwrap());
    step(&mut doc, |d| d.remove(q).unwrap());
    assert_eq!(letter(&doc), "i");
}

fn step_with<T>(doc: &mut Document, change: impl FnOnce(&mut Document) -> T) -> T {
    let mut out = None;
    step(doc, |d| out = Some(change(d)));
    out.unwrap()
}

/// `float` makes a drop cap: a box in the corner of the paragraph, the lines beside it around it.
#[test]
fn a_floated_first_letter_is_a_drop_cap() {
    let mut doc = open(
        "p { width: 200px }
         p::first-letter { float: left; font-size: 40px; line-height: 40px; padding-right: 4px; color: red }",
        "<p id='p'><b>Once</b> upon a time there was a paragraph long enough for several lines of text beside and under it</p>",
    );
    assert_eq!(letters(&doc), [("O".to_owned(), RED)]);
    let (_, node, _) = doc.tree().first_letters().next().unwrap();
    let cap = doc.current().unwrap().layout.box_of(node).unwrap().rect;
    assert_eq!((cap.x, cap.y, cap.h), (0.0, 0.0, 40.0));
    let t = texts(&doc).iter().find(|t| t.content.text.starts_with("nce")).unwrap();
    let left: Vec<f32> = t.paragraph.lines.iter().map(|l| t.rect.x + t.shift(l) + l.x).collect();
    assert!(left.len() > 3, "{left:?}");
    assert_eq!(&left[..3], [cap.w, cap.w, 0.0]);
    // Selected and copied as the word it is.
    let user = User::FIRST;
    step(&mut doc, |d| _ = d.select_page(user));
    assert!(doc.page_selection(user).unwrap().starts_with("Once upon"));
}

/// Of blocks whose text starts at the same place, the innermost's rules win; and what isn't a letter in the first
/// line has none.
#[test]
fn only_a_line_that_starts_with_text_has_one() {
    let doc = open(
        "div::first-letter { color: blue } p::first-letter { color: red } span::first-letter { color: lime }
         p::before { content: '' } .q::before { content: 'Quote ' } .flex { display: flex } .out { float: left }
         .ib { display: inline-block }",
        "<div><p>Alpha</p></div>
         <p><img src='x.png' alt=''>Beta</p>
         <p class='flex'>Gamma</p>
         <p><span class='ib'>Delta</span></p>
         <p class='q'>Epsilon</p>
         <p><span>Zeta</span></p>
         <p><i class='out'>Eta</i>Theta</p>
         <p><input value='Iota'></p>
         <p><br>Kappa</p>
         <div><p></p>Lambda</div>
         <p style='white-space: pre'>\nMu</p>
         <p>&nbsp;Nu</p>
         <p lang='nl-BE'>IJzer</p>
         <p><ruby>Omega<rt>o</rt></ruby></p>",
    );
    let lime = Color::rgba(0.0, 1.0, 0.0, 1.0);
    let want = [
        ("A", RED),
        ("D", lime),
        ("IJ", RED),
        ("O", RED),
        ("Q", RED),
        ("T", RED),
        ("Z", RED),
    ];
    assert_eq!(letters(&doc), want.map(|(l, c)| (l.to_owned(), c)));
}

/// What `::first-letter` can't set is reported and left alone.
#[test]
fn a_first_letter_takes_only_some_properties() {
    let html = "<html><head><style>p:first-letter { color: red; display: block; position: absolute; margin-inline: 2px }</style></head>\
                <body><p>Text</p></body></html>";
    let mut doc = Document::from_html("letter.html", html);
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["not-in-pseudo-element", "not-in-pseudo-element"]);
    doc.update(viewport());
    assert_eq!(letters(&doc), [("T".to_owned(), RED)]);
    assert_eq!(&*texts(&doc)[0].content.text, "Text");
}

/// However many letters and lines there are, an update goes through them once, so a page of thousands isn't slower for
/// each than one of a few.
#[test]
fn many_letters_and_lines_are_gone_through_once() {
    use crate::document::generated::WALKS;
    let walks = |css: &str, many: usize| {
        let mut doc = open(css, &format!("<b id='e'>x</b>{}", "<p>ab</p>".repeat(many)));
        let mut each = Vec::new();
        for (id, text) in [("e", "new"), ("e", "newer")] {
            let node = doc.element_by_id(id).unwrap();
            let before = WALKS.get();
            step(&mut doc, |d| _ = d.set_text(node, text));
            each.push(WALKS.get() - before);
        }
        // All of them go, and come back.
        for on in [false, true] {
            let before = WALKS.get();
            step(&mut doc, |d| {
                let all: Vec<NodeId> = d.tree().descendants(d.tree().root()).collect();
                for n in all {
                    if d.tree().element(n).is_some_and(|e| d.atoms().name(e.tag) == "p") {
                        d.set_text(n, if on { "again" } else { "" });
                    }
                }
            });
            each.push(WALKS.get() - before);
        }
        each
    };
    for css in [
        "p::first-letter { color: red }",
        "p::first-letter { float: left; font-size: 30px }",
        "p::first-line { color: red }",
    ] {
        let few = walks(css, 3);
        assert!(few.iter().all(|&n| n > 0), "{css}: {few:?}");
        assert_eq!(walks(css, 60), few, "{css}");
    }
}
