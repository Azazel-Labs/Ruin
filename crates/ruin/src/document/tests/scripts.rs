//! Text in scripts other than Latin: its language's shapes, letters that join, and lines cut short at their left.

use super::*;
use crate::text::FallbackFont;

fn doc(html: &str) -> Document {
    let mut doc = Document::from_html("scripts.html", html);
    let font = include_bytes!("../../../fonts/NotoSansArabic.woff2");
    assert!(doc.add_fallback_font(&FallbackFont::new(font.to_vec())));
    step(&mut doc, |_| ());
    doc
}

/// The glyphs of element `of`'s text, by number, and how wide it is.
fn glyphs(doc: &Document, of: &str) -> (Vec<u32>, f32) {
    let n = doc.element_by_id(of).unwrap();
    let layout = &doc.current().unwrap().layout;
    let t = layout.texts.iter().find(|t| t.owner == n).unwrap();
    let p = &t.paragraph;
    (p.glyphs.iter().map(|g| g.glyph).collect(), p.content_width)
}

/// A font's shapes for the language that `lang` says, as Urdu's four has one, on the element or around it, and changed.
#[test]
fn a_font_draws_the_shapes_of_the_texts_language() {
    let mut doc = doc(
        "<p id='none'>۴۶۷</p><p id='ur' lang='ur'>۴۶۷</p><p id='pk' lang='ur-PK'>۴۶۷</p>\
         <p id='fa' lang='fa'>۴۶۷</p><div id='around' lang='ur'><p id='in'>۴۶۷</p></div>",
    );
    let all = |doc: &Document| ["none", "ur", "pk", "fa", "in"].map(|id| glyphs(doc, id).0);
    let [none, ur, pk, fa, inside] = all(&doc);
    assert_ne!(ur, none);
    assert_eq!((&pk, &fa, &inside), (&ur, &none, &ur));
    let around = doc.element_by_id("around").unwrap();
    step(&mut doc, |d| assert!(d.set_attr(around, "lang", Some("fa")).changed()));
    assert_eq!(all(&doc)[4], none);
    step(&mut doc, |d| assert!(d.set_attr(around, "lang", None).changed()));
    assert_eq!(all(&doc)[4], none);
    let p = doc.element_by_id("none").unwrap();
    step(&mut doc, |d| assert!(d.set_attr(p, "lang", Some("ur")).changed()));
    assert_eq!(all(&doc)[0], ur);
}

/// Letter spacing doesn't part letters that join: they'd be drawn with gaps through them.
#[test]
fn letter_spacing_leaves_joined_letters_together() {
    let doc = doc("<p id='a'>کتاب</p><p id='b' style='letter-spacing: 10px'>کتاب</p>\
         <p id='c'>abcd</p><p id='d' style='letter-spacing: 10px'>abcd</p>");
    assert_eq!(glyphs(&doc, "a"), glyphs(&doc, "b"));
    assert!((glyphs(&doc, "d").1 - glyphs(&doc, "c").1 - 40.0).abs() < 0.01);
}

/// A word broken across lines keeps the shapes its letters have joined.
#[test]
fn a_word_broken_across_lines_stays_joined() {
    let doc =
        doc("<p id='a'>ببببببب</p><p id='b' style='width: 40px; word-break: break-all; font-size: 40px'>ببببببب</p>");
    let count = |of: &str| {
        let mut g = glyphs(&doc, of).0;
        g.sort_unstable();
        g
    };
    assert_eq!(count("a"), count("b"));
}

/// Where each drawn glyph of element `of` is, from the left of its box.
fn drawn(doc: &Document, of: &str) -> Vec<f32> {
    let n = doc.element_by_id(of).unwrap();
    let frame = doc.current().unwrap();
    let b = frame.layout.box_of(n).unwrap().rect;
    let list = &frame.display_list;
    let runs = list.cmds.iter().filter_map(|c| match c {
        Cmd::Glyphs { origin, glyphs, .. } => {
            Some(list.run(*glyphs).iter().map(|g| (origin[0] + g.x, origin[1] + g.y)))
        }
        _ => None,
    });
    let inside = runs.flatten().filter(|&(_, y)| y > b.y && y <= b.y + b.h);
    inside.map(|(x, _)| x - b.x).collect()
}

/// A line read from the right that runs past its box ends in an ellipsis at the left.
#[test]
fn a_line_read_from_the_right_is_cut_at_its_left() {
    let text = "یہ ایک لمبی سطر ہے جو اپنے خانے میں پوری نہیں آتی";
    let mut doc = doc(&format!(
        "<style>p {{ width: 120px; margin: 0; overflow: hidden; white-space: nowrap }} .cut {{ text-overflow: ellipsis }}
         .clamp {{ line-clamp: 1; white-space: normal }}</style>
         <p id='a' dir='rtl' class='cut' lang='ur'>{text}</p><p id='b' dir='rtl'>{text}</p>
         <p id='c' dir='rtl' class='clamp'>{text}</p><p id='d' dir='rtl' class='cut'>سطر</p>"
    ));
    let whole = drawn(&doc, "b");
    let left = |xs: &[f32]| xs.iter().copied().fold(f32::INFINITY, f32::min);
    assert!(left(&whole) < 0.0, "it runs out at the left");
    for id in ["a", "c"] {
        let cut = drawn(&doc, id);
        assert!(cut.len() < whole.len(), "{id}");
        // A clamp's is laid out with its line, whose glyphs are from the left; the other is drawn after its line.
        let (ellipsis, rest) = match id {
            "c" => cut.split_first().unwrap(),
            _ => cut.split_last().unwrap(),
        };
        assert!((0.0..60.0).contains(ellipsis), "{id}: {ellipsis}");
        assert!(rest.iter().all(|x| x > ellipsis), "{id}: {cut:?}");
    }
    assert_eq!(
        drawn(&doc, "d").len(),
        glyphs(&doc, "d").0.len(),
        "one that fits is whole"
    );
    let a = doc.element_by_id("a").unwrap();
    step(&mut doc, |d| assert!(d.set_class(a, "cut", false).changed()));
    assert_eq!(drawn(&doc, "a").len(), whole.len());
}

/// What a font has for all languages is found once, not for each on the page, and the edges letters join up to are
/// looked up, not looked for among all of a paragraph's.
#[test]
fn many_languages_and_many_padded_letters_are_laid_out_in_good_time() {
    let letter = |i: usize| char::from(b'a' + (i % 26) as u8);
    let languages: String = (0..500)
        .map(|i| {
            format!(
                "<span lang={}{}{}>word </span>",
                letter(i),
                letter(i / 26),
                letter(i / 676)
            )
        })
        .collect();
    let padded = "<b>ب</b>a ".repeat(5_000);
    for text in [languages, padded] {
        let mut doc = Document::from_html(
            "many.html",
            &format!("<style>b {{ padding: 0 1px }}</style><p>{text}</p>"),
        );
        let began = std::time::Instant::now();
        doc.update(viewport());
        let took = began.elapsed();
        assert!(took.as_secs() < 20, "{took:?}");
    }
}

#[test]
fn a_language_override_changes_shapes_but_keeps_the_element_language() {
    let html = r#"<style>
        .urdu { font-language-override: "URD" }
        .reset span { font: 24px sans-serif }
        span { display:inline-block; font-size:24px }
        span:lang(en) { padding-left: 10px }
    </style><div id="row" lang="en"><span id="text">۴۶۷۴۶۷</span></div>"#;
    let mut doc = doc(html);
    let row = doc.element_by_id("row").unwrap();
    let mut apply = |class: &str| {
        step(&mut doc, |doc| doc.set_attr(row, "class", Some(class)));
        let node = doc.element_by_id("text").unwrap();
        assert_eq!(doc.current().unwrap().layout.box_of(node).unwrap().padding[3], 10.0);
        glyphs(&doc, "text").0
    };
    let plain = apply("");
    assert_ne!(apply("urdu"), plain);
    assert_eq!(apply("urdu reset"), plain);
    assert_eq!(apply(""), plain);
}
