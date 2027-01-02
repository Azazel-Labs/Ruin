//! Lines of Thai, Lao, Khmer and Burmese, which write no spaces between words, break between them.

use super::*;

const PAGE: &str = "<style>p { width: 1px; margin: 0; font-size: 16px; line-height: 20px }</style>\
                    <p id='text'>ภาษาไทย</p>";

fn height(doc: &mut Document, id: &str) -> f32 {
    doc.update(viewport());
    let el = doc.element_by_id(id).unwrap();
    doc.element_rect(el).unwrap().h
}

/// "Thai language", "read a book", "Lao language" and "new book" in Khmer, each on as many lines as it has words.
#[cfg(feature = "word-breaks")]
#[test]
fn lines_of_languages_without_spaces_break_between_words() {
    let mut doc = Document::from_html("words.html", PAGE);
    let el = doc.element_by_id("text").unwrap();
    for (text, words) in [
        ("ภาษาไทย", 2.0),
        ("อ่านหนังสือ", 2.0),
        ("ພາສາລາວ", 2.0),
        ("សៀវភៅថ្មី", 2.0),
        ("ภาษาไทย ภาษาไทย", 4.0),
        ("Ruin", 1.0),
        ("ภาษาไทย", 2.0),
    ] {
        doc.set_text(el, text);
        assert_eq!(height(&mut doc, "text"), words * 20.0, "{text}");
        assert!(doc.frame(viewport()).diagnostics.is_empty(), "{text}");
    }
}

#[test]
fn wbr_is_a_void_element_and_only_breaks_when_wrapping() {
    for text in ["ภาษา<wbr>ไทย", "alpha<wbr>beta"] {
        let mut doc = Document::from_html("wbr.html", &PAGE.replace("ภาษาไทย", text));
        let el = doc.element_by_id("text").unwrap();
        doc.set_style(el, "word-break", Some("manual")).unwrap();
        assert_eq!(height(&mut doc, "text"), 40.0);
        assert!(doc.frame(viewport()).diagnostics.is_empty());
        step(&mut doc, |d| {
            _ = d.set_style(el, "white-space", Some("nowrap")).unwrap()
        });
        assert_eq!(doc.element_rect(el).unwrap().h, 20.0);
        step(&mut doc, |d| _ = d.set_style(el, "width", Some("600px")).unwrap());
        step(&mut doc, |d| _ = d.set_style(el, "white-space", None).unwrap());
        assert_eq!(doc.element_rect(el).unwrap().h, 20.0);
    }
}

#[test]
fn explicit_word_breaks_work_with_automatic_detection_suppressed() {
    for rule in ["keep-all", "manual"] {
        let mut doc = Document::from_html("manual.html", PAGE);
        let el = doc.element_by_id("text").unwrap();
        doc.set_style(el, "word-break", Some(rule)).unwrap();
        assert_eq!(height(&mut doc, "text"), 20.0);
        assert!(doc.frame(viewport()).diagnostics.is_empty(), "{rule}");
        for (text, height) in [("ภาษา\u{200b}ไทย", 40.0), ("ภาษา ไทย", 40.0), ("ภาษาไทย", 20.0)]
        {
            step(&mut doc, |doc| _ = doc.set_text(el, text));
            assert_eq!(doc.element_rect(el).unwrap().h, height, "{rule}: {text}");
        }
        #[cfg(feature = "word-breaks")]
        {
            step(&mut doc, |doc| {
                _ = doc.set_style(el, "word-break", Some("normal")).unwrap()
            });
            assert_eq!(doc.element_rect(el).unwrap().h, 40.0);
        }
    }
}

/// Text that gains words letter by letter, as it's typed, is laid out as a fresh frame lays it out.
#[test]
fn typed_words_without_spaces_match_a_fresh_frame() {
    let mut doc = Document::from_html("words.html", PAGE);
    doc.update(viewport());
    let el = doc.element_by_id("text").unwrap();
    doc.set_style(el, "width", Some("90px")).unwrap();
    let text = "ภาษาไทยเขียนติดกัน ភាសាខ្មែរ မြန်မာ";
    for (at, _) in text.char_indices().chain([(text.len(), ' ')]) {
        step(&mut doc, |doc| {
            doc.set_text(el, &text[..at]);
        });
    }
}

/// Without the feature, the page says once why such text runs out of its box.
#[cfg(not(feature = "word-breaks"))]
#[test]
fn a_build_without_the_feature_says_so() {
    let mut doc = Document::from_html("words.html", &format!("{PAGE}<p>ພາສາລາວ</p>"));
    assert_eq!(height(&mut doc, "text"), 20.0);
    let codes: Vec<_> = doc.frame(viewport()).diagnostics.iter().map(|d| d.code).collect();
    assert_eq!(codes, ["word-breaks-feature"]);
}
