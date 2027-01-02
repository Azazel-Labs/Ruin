use super::*;
use crate::style::values::Color;

const HTML: &str = r#"<style>
.row { width:90px; height:25px; background:white; color:blue }
.row:lang(fr) { width:120px }
.row:lang(en) > span { color:red }
:lang(fr) + .row { height:35px }
:lang(fr) ~ .row > span { padding:3px }
.row:nth-child(even of :lang(fr)) { background:#fdd }
.row:nth-last-child(1 of :lang(fr)) > span { font-size:20px }
.row:not(:lang(fr,en))::before { content:'Other';color:#606 }
.row:lang(he) { border:2px solid green }
.row:lang(zh) { padding:4px }
.row:lang("") { opacity:0.5 }
</style><main id='p' lang='en'><div id='a' class='row'><span>A</span></div><div id='b' class='row' lang='fr'><span>B</span></div><div id='c' class='row'><span>C</span></div><div id='d' class='row' lang=''><span>D</span></div></main><section id='q' lang='fr'><div class='row'><span>Outside</span></div></section>"#;

#[test]
fn language_edits_and_reparenting_match_fresh_frames() {
    let mut d = Document::from_html("language.html", HTML);
    let p = d.element_by_id("p").unwrap();
    let q = d.element_by_id("q").unwrap();
    let a = d.element_by_id("a").unwrap();
    let b = d.element_by_id("b").unwrap();
    let c = d.element_by_id("c").unwrap();
    let empty = d.element_by_id("d").unwrap();
    for action in 0..14 {
        step(&mut d, |d| match action {
            1 => {
                d.set_attr(p, "lang", Some("fr-BE"));
            }
            2 => {
                d.set_attr(empty, "lang", None);
            }
            3 => {
                d.set_attr(a, "lang", Some("iw"));
            }
            4 => {
                d.set_attr(p, "lang", Some("cmn-Hans-CN"));
            }
            5 => {
                d.set_attr(b, "lang", None);
            }
            6 => {
                d.move_node(c, q, None).unwrap();
            }
            7 => {
                d.set_attr(q, "lang", Some(""));
            }
            8 => {
                d.move_node(a, q, Some(c)).unwrap();
            }
            9 => {
                d.set_attr(a, "lang", None);
            }
            10 => {
                d.set_attr(q, "lang", Some("fr"));
            }
            11 => {
                d.move_node(c, p, Some(b)).unwrap();
            }
            12 => {
                d.set_attr(p, "lang", None);
            }
            13 => {
                d.remove(b).unwrap();
            }
            _ => {}
        });
        assert!(d.diagnostics().is_empty(), "action {action}: {:?}", d.diagnostics());
    }
}

#[test]
fn language_filters_match_with_serial_and_worker_cascades() {
    let html = format!(
        "<style>.row {{height:12px;width:70px}} .row:lang(fr) {{width:100px}} :nth-last-child(2 of :lang(fr)) {{color:red}}</style><main id='root' lang='en'>{}</main>",
        (0..800)
            .map(|i| format!("<div class='row'><span id='r{i}'>Row</span></div>"))
            .collect::<String>()
    );
    let mut serial = Document::from_html("language.html", &html);
    serial.set_jobs(Pool::serial());
    let mut workers = Document::from_html("language.html", &html);
    workers.set_jobs(Pool::new(crate::jobs::Scoped(4)));
    for language in ["en", "fr-BE", "", "he"] {
        for d in [&mut serial, &mut workers] {
            d.set_attr(d.element_by_id("root").unwrap(), "lang", Some(language));
            d.update(viewport());
            assert_eq!(
                d.current().unwrap().display_list.clone(),
                d.frame(viewport()).display_list
            );
        }
        assert_eq!(
            serial.current().unwrap().display_list,
            workers.current().unwrap().display_list
        );
    }
}

/// A page's `<meta http-equiv="content-language">` is the language of what has no `lang` around it.
#[test]
fn a_page_says_its_language_in_a_meta() {
    let open = |meta: &str, lang: &str| {
        let html = format!(
            "<html{lang}><head>{meta}<style>p:lang(fr) {{ color: red }} p:lang('') {{ color: blue }}</style></head>\
             <body><p id='p'><q>x</q></p><div id='d'></div></body></html>"
        );
        let mut doc = Document::from_html("meta.html", &html);
        step(&mut doc, |_| {});
        doc
    };
    let is = |doc: &Document| {
        let p = doc.element_by_id("p").unwrap();
        let style = doc.current().unwrap().styles.get(p).unwrap();
        (style.color, style.text_spacing().language.primary().to_owned())
    };
    let (red, blue, black) = (Color::from_hex(0xff0000), Color::from_hex(0x0000ff), Color::from_hex(0));
    let meta = |content: &str| format!("<meta http-equiv='Content-Language' content='{content}'>");
    let mut doc = open(&meta(" fr-CA x"), "");
    assert_eq!(is(&doc), (red, "fr".to_owned()));
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(is(&open(&meta("fr"), " lang='en'")), (black, "en".to_owned()));
    for none in ["fr,en", "", " "] {
        let doc = open(&meta(none), "");
        assert_eq!(is(&doc), (blue, String::new()), "{none:?}");
        assert_eq!(doc.diagnostics()[0].code, "unsupported-meta");
    }
    // As `lang` changes, and what has it moves.
    let (html, p, d) = (
        doc.tree().node(doc.element_by_id("p").unwrap()).parent().unwrap(),
        doc.element_by_id("p").unwrap(),
        doc.element_by_id("d").unwrap(),
    );
    step(&mut doc, |doc| _ = doc.set_attr(html, "lang", Some("de")));
    assert_eq!(is(&doc), (black, "de".to_owned()));
    step(&mut doc, |doc| _ = doc.set_attr(html, "lang", None));
    assert_eq!(is(&doc), (red, "fr".to_owned()));
    step(&mut doc, |doc| _ = doc.set_attr(d, "lang", Some("en")));
    step(&mut doc, |doc| doc.move_node(p, d, None).unwrap());
    assert_eq!(is(&doc), (black, "en".to_owned()));
}

#[test]
fn a_page_put_in_another_language_matches_a_fresh_frame() {
    let html = "<html lang=en><body><p>One <q>two</q> three!</p><p lang=fr>Un <q>deux</q></p></body></html>";
    let mut doc = Document::from_html("language.html", html);
    let mut drawn = Vec::new();
    for language in ["", "ar", "de", "de", ""] {
        step(&mut doc, |d| _ = d.set_language(language));
        drawn.push(doc.current().unwrap().display_list.clone());
    }
    assert!(drawn[0] != drawn[1] && drawn[1] != drawn[2] && drawn[2] != drawn[0]);
    assert!(drawn[2] == drawn[3] && drawn[0] == drawn[4]);
}
