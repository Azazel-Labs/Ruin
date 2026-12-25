//! Style sheets that `css!` and `include_css!` compiled, against their text parsed.

use super::*;
use crate::dom::Atoms;
use crate::style::{CompiledSheet, compiled, parse_sheet};

/// `text` compiled as the macros compile it.
fn compile(text: &str) -> &'static CompiledSheet {
    let mut atoms = Atoms::default();
    let sheet = parse_sheet(text, SourceId(0), 0, Origin::Author, &mut atoms, &mut Vec::new());
    let written = compiled::write(text, &sheet, &atoms).unwrap();
    Box::leak(Box::new(CompiledSheet::new(
        Box::leak(text.into()),
        Box::leak(written.extra.into()),
        Box::leak(written.rules.into()),
        written.version,
    )))
}

/// Every sheet in the repository's examples, and Ruin's own, reads back as it parses.
#[test]
fn every_examples_sheet_reads_back_as_parsed() {
    fn sheets(dir: &Path, found: &mut Vec<(String, String)>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                sheets(&path, found);
                continue;
            }
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or_default();
            if !matches!(ext, "html" | "css") {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            let name = path.display().to_string();
            if ext == "css" {
                found.push((name, text));
                continue;
            }
            let mut rest = text.as_str();
            while let Some(start) = rest.find("<style") {
                let Some(open) = rest[start..].find('>').map(|i| start + i + 1) else {
                    break;
                };
                let Some(end) = rest[open..].find("</style>").map(|i| open + i) else {
                    break;
                };
                found.push((name.clone(), rest[open..end].to_owned()));
                rest = &rest[end..];
            }
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut found = Vec::new();
    sheets(&root.join("../../examples"), &mut found);
    sheets(&root.join("src"), &mut found);
    assert!(found.len() > 50, "found {} sheets", found.len());
    for (name, text) in found {
        let (mut a, mut b) = (Atoms::default(), Atoms::default());
        let parsed = parse_sheet(&text, SourceId(3), 0, Origin::Author, &mut a, &mut Vec::new());
        let read = compile(&text).read(SourceId(3), Origin::Author, &mut b).unwrap();
        assert!(a.names().eq(b.names()), "{name}");
        assert!(
            format!("{parsed:?}") == format!("{read:?}"),
            "{name} reads back as another sheet"
        );
    }
}

/// The page is the same with either, live too: a sheet replaced by the other kind, and one read twice.
#[test]
fn a_compiled_sheet_draws_the_page_its_text_draws() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let html = std::fs::read_to_string(dir.join("hud.html")).unwrap();
    let css = std::fs::read_to_string(dir.join("hud.css")).unwrap();
    let compiled = compile(&css);
    let page = |sheet: Css<'_>| {
        let mut doc = Document::from_html("hud.html", &html);
        doc.set_stylesheet("hud.css", sheet);
        doc
    };
    let mut text = page(Css::Text(&css));
    let expected = text.frame(viewport());
    // The second document that uses a big sheet keeps it for the ones after.
    let mut docs = [page(compiled.into()), page(compiled.into()), page(compiled.into())];
    for doc in &mut docs {
        let frame = doc.frame(viewport());
        assert_eq!(frame.display_list, expected.display_list);
        assert_eq!(format!("{:?}", doc.diagnostics()), format!("{:?}", text.diagnostics()));
    }
    // Replaced and put back, both ways alike: what changes can transition.
    let [doc, ..] = &mut docs;
    for (a, b) in [
        (Css::Text(".gone { color: red }"), Css::Text(".gone { color: red }")),
        (Css::Text(&css), compiled.into()),
    ] {
        text.set_stylesheet("hud.css", a);
        doc.set_stylesheet("hud.css", b);
        step(doc, |_| {});
        text.update(viewport());
        assert_eq!(doc.frame(viewport()).display_list, text.frame(viewport()).display_list);
    }
}

/// Origins other than the author's are the document's to give: a user's reads as an author's does, and the user
/// agent's is parsed.
#[test]
fn a_compiled_sheet_takes_its_origin() {
    let sheet = compile("p { width: 10px; user-select: none }");
    for origin in [Origin::Author, Origin::User, Origin::UserAgent] {
        let mut doc = Document::from_html("t", "<style>p { width: 20px }</style><p id=a></p>");
        doc.set_stylesheet_with_origin("s", sheet, origin);
        let a = doc.element_by_id("a").unwrap();
        let wide = if origin == Origin::Author { 10.0 } else { 20.0 };
        assert_eq!(
            doc.frame(viewport()).layout.box_of(a).unwrap().rect.w,
            wide,
            "{origin:?}"
        );
    }
}

#[cfg(feature = "components")]
#[test]
fn css_macros_compile_what_the_document_reads() {
    const FILES: &CompiledSheet = crate::include_css!("data/compiled-a.css", "data/compiled-b.css");
    let sheet = crate::css! {
        .a:hover > .b, .c { --gap: 4px; width: calc(100% - 2 em); color: # "3ecf8e" }
        @media (max-width: 600px) { .a { font-family: "Inter", sans-serif } }
    };
    for sheet in [FILES, sheet] {
        assert!(sheet.compiled_len() > 0, "{sheet:?} wasn't compiled");
        let (mut a, mut b) = (Atoms::default(), Atoms::default());
        let read = sheet.read(SourceId(0), Origin::Author, &mut a).expect("this version's");
        let parsed = parse_sheet(sheet, SourceId(0), 0, Origin::Author, &mut b, &mut Vec::new());
        assert_eq!(read.rules.len(), 3 - sheet.contains("hover") as usize);
        // The `inspect` feature keeps sources the macro's build doesn't.
        assert_eq!(format!("{:?}", read.rules), format!("{:?}", parsed.rules));
        assert!(a.names().eq(b.names()));
    }
    assert!(FILES.text().ends_with("/* The second file. */\n.two { margin: 0 }\n"));
}
