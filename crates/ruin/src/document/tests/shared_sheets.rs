//! Documents linking the same big sheet share its parse; each must still draw and report what it would alone.

use super::*;

/// An app sheet over the size documents share, with a mistake in it; `tag` keeps each test's text its own.
fn app_css(tag: &str) -> String {
    let mut css = format!("/* {tag} */\n.panel {{ padding: 4px; color: #222 }}\n");
    for i in 0..24 {
        css.push_str(&format!(
            ".item-{i} {{ height: {h}px; background: #{c:02x}{c:02x}ee }}\n\
             .panel > .item-{i}:hover, .list li.item-{i}:not(.off) {{ border: 1px solid #333 }}\n\
             .row:has(> .item-{i}) .label {{ font-weight: 700 }}\n\
             li:nth-child(2n of .item-{i}) {{ margin-left: {i}px }}\n\
             .item-{i} {{ & .label {{ color: #{c:02x}0000 }} }}\n",
            h = 10 + i,
            c = i * 10,
        ));
    }
    css.push_str(".broken { colr: red }\n");
    css
}

/// A page linking the sheet; each names its own things, so its atoms are numbered differently.
fn page(n: usize) -> String {
    let own: String = (0..n).map(|k| format!("<b class='own-{n}-{k}'>{k}</b>")).collect();
    format!(
        "<html><body><div class='panel' id='p{n}'>{own}<ul class='list'>\
         <li class='item-{a} row'><span class='label'>one</span></li>\
         <li class='item-{b}'>two</li><li class='item-{a} off'>three</li></ul></div>\
         <link rel='stylesheet' href='app.css'></body></html>",
        a = n * 3 % 24,
        b = n * 5 % 24,
    )
}

fn open(n: usize, css: &str) -> Document {
    let mut doc = Document::from_html(&format!("page{n}.html"), &page(n));
    doc.load_links_with(|href| Ok((href.into(), css.into())));
    doc
}

/// What a document draws and reports, and the names it interned.
fn seen(doc: &mut Document) -> (DisplayList, String, Vec<String>) {
    doc.update(viewport());
    let live = doc.current().unwrap().display_list.clone();
    assert_eq!(live, doc.frame(viewport()).display_list);
    (
        live,
        format!("{:?}", doc.diagnostics()),
        doc.atoms().names().map(str::to_owned).collect(),
    )
}

#[test]
fn documents_sharing_a_sheet_draw_and_report_what_each_would_alone() {
    let css = app_css("shared documents");
    let mut open_docs = Vec::new();
    for n in 0..4 {
        let mut doc = open(n, &css);
        // A comment at the end changes no span, and makes a text no other document has: parsed alone.
        let mut alone = open(n, &format!("{css}/* alone {n} */"));
        assert_eq!(seen(&mut doc), seen(&mut alone), "document {n}");
        assert!(doc.diagnostics().iter().any(|d| d.code == "unknown-property"));
        open_docs.push(doc);
    }
    // Changes after sharing stay what a fresh frame draws.
    let doc = &mut open_docs[3];
    let panel = doc.element_by_id("p3").unwrap();
    step(doc, |d| {
        d.set_class(panel, "list", true);
    });
}

#[test]
fn reloading_a_shared_sheet_gives_each_document_the_new_text() {
    let css = app_css("reloaded");
    let mut docs: Vec<_> = (0..3).map(|n| open(n, &css)).collect();
    let edited = css.replace(".broken { colr: red }", ".panel { padding: 9px }");
    for (n, doc) in docs.iter_mut().enumerate() {
        seen(doc);
        step(doc, |d| d.set_stylesheet("app.css", &edited));
        let mut alone = open(n, &format!("{edited}/* alone {n} */"));
        // The names of the text before stay interned, as after any reload; what's drawn and said is the same.
        let (reloaded, reference) = (seen(doc), seen(&mut alone));
        assert_eq!((reloaded.0, reloaded.1), (reference.0, reference.1), "document {n}");
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    }
}
