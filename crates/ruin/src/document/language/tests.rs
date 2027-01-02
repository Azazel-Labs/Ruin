use super::*;

fn says(doc: &Document, id: &str) -> (Option<String>, Option<String>) {
    let node = doc.element_by_id(id).unwrap();
    let [lang, dir] = SAID_BY.map(|name| doc.attr(node, name).map(str::to_owned));
    (lang, dir)
}

fn said(lang: &str, dir: &str) -> (Option<String>, Option<String>) {
    (Some(lang.into()), Some(dir.into()))
}

#[test]
fn a_page_is_in_the_players_language_until_it_has_its_own_back() {
    let mut doc = Document::from_html("p", "<html id=h lang=en><body><p id=p dir=ltr>Hello</p></body></html>");
    assert_eq!(doc.set_language(""), Change::Unchanged);
    assert_eq!(doc.set_language("ar_EG"), Change::Changed);
    assert_eq!(says(&doc, "h"), said("ar-EG", "rtl"));
    assert_eq!(says(&doc, "p"), (None, Some("ltr".into())));
    assert_eq!(doc.set_language("ar-EG"), Change::Unchanged);
    assert_eq!(doc.set_language("not a language"), Change::Failed(SetError::Invalid));
    assert_eq!(says(&doc, "h"), said("ar-EG", "rtl"));
    doc.set_language("de");
    assert_eq!(says(&doc, "h"), said("de", "ltr"));
    doc.set_language("");
    assert_eq!(says(&doc, "h"), (Some("en".into()), None));

    // What the page says since is its own.
    doc.set_language("de");
    let html = doc.element_by_id("h").unwrap();
    doc.set_attr(html, "lang", Some("fr"));
    doc.set_language("");
    assert_eq!(says(&doc, "h"), (Some("fr".into()), None));
}

#[test]
fn a_page_without_html_says_it_on_each_part() {
    let mut doc = Document::from_html("p", "<p id=a>One</p> text <p id=b lang=fr>Two</p>");
    doc.set_language("he");
    assert_eq!(
        [says(&doc, "a"), says(&doc, "b")],
        [said("he", "rtl"), said("he", "rtl")]
    );
    let a = doc.element_by_id("a").unwrap();
    doc.remove(a).unwrap();
    assert_eq!(doc.set_language("he"), Change::Changed);
    doc.set_language("");
    assert_eq!(says(&doc, "b"), (Some("fr".into()), None));
}

#[test]
fn languages_read_their_way() {
    for l in [
        "ar",
        "ar-EG",
        "fa",
        "he-IL",
        "ur",
        "ckb",
        "pa-PK",
        "pa-Arab",
        "az-IR",
        "ff-Adlm",
        "AR",
        "uz-Arab-AF",
    ] {
        assert!(reads_right_to_left(l), "{l}");
    }
    for l in [
        "en",
        "ku",
        "pa",
        "az",
        "ar-Latn",
        "ks-Deva",
        "zh-Hant-TW",
        "de-x-arab",
        "ha",
        "ja",
        "",
    ] {
        assert!(!reads_right_to_left(l), "{l}");
    }
}
