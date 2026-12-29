use super::*;

#[test]
fn examples_check_clean() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "html") {
            let mut doc = Document::open(&path).unwrap();
            // As the playground shows them, with its layouts.
            doc.define_layout("radial", crate::layout::custom::Radial);
            let frame = doc.frame(viewport());
            let mut all = doc.diagnostics();
            all.extend(frame.diagnostics);
            assert!(all.is_empty(), "{}", doc.render_diagnostics(&all));
        }
    }
}

#[test]
fn replacing_a_style_sheet_restyles() {
    let mut doc = Document::from_html("p.html", r#"<body><div id="a"></div></body>"#);
    doc.set_stylesheet("live.css", "#a { height: 10px }");
    let h = |doc: &mut Document| {
        let frame = doc.frame(viewport());
        let a = doc
            .tree()
            .descendants(doc.tree().root())
            .find(|&n| doc.selector(n) == "div#a")
            .unwrap();
        frame.layout.box_of(a).unwrap().rect.h
    };
    assert_eq!(h(&mut doc), 10.0);
    doc.set_stylesheet("live.css", "#a { height: 25px; colr: red }");
    assert_eq!(h(&mut doc), 25.0);
    let d = doc.diagnostics();
    assert_eq!(d.len(), 1);
    assert_eq!(d[0].code, "unknown-property");
    assert_eq!(d[0].help.as_deref(), Some("did you mean `color`?"));
}

/// As Notepad and PowerShell write them.
#[test]
fn files_may_start_with_what_marks_them_as_unicode() {
    let dir = std::env::temp_dir().join(format!("ruin-unicode-files-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let wide = |s: &str| s.encode_utf16().flat_map(u16::to_le_bytes).collect::<Vec<_>>();
    let page = "\u{feff}<link rel='stylesheet' href='a.css'><link rel='stylesheet' href='b.css'><p class='é'></p>";
    std::fs::write(dir.join("page.html"), page).unwrap();
    std::fs::write(dir.join("a.css"), "\u{feff}p { height: 10px }").unwrap();
    std::fs::write(
        dir.join("b.css"),
        wide("\u{feff}@charset \"utf-16\"; .é { margin: 0; width: 20px }"),
    )
    .unwrap();
    let mut doc = Document::open(dir.join("page.html")).unwrap();
    // An app may give a sheet's text as it read it, too.
    doc.set_stylesheet("live.css", "\u{feff}@charset \"utf-8\"; p { max-width: 15px }");
    std::fs::remove_dir_all(dir).unwrap();
    let frame = doc.frame(viewport());
    assert_eq!(doc.render_diagnostics(&doc.diagnostics()), "");
    let p = doc
        .tree()
        .descendants(doc.tree().root())
        .find(|&n| doc.selector(n) == "p.é")
        .unwrap();
    let rect = frame.layout.box_of(p).unwrap().rect;
    // The mark at the page's start would be a line of text over it.
    assert_eq!([rect.x, rect.y, rect.w, rect.h], [0.0, 0.0, 15.0, 10.0]);
}

#[test]
fn linked_sheets_cascade_in_the_page_order() {
    // A `<style>` after a link wins over it, one before it loses, as in a browser: links load after the page
    // opens, but their sheets take their place among its blocks.
    let html = r#"<head><style>#a { height: 5px; width: 5px }</style><link rel="stylesheet" href="a.css">
        <style>#a { height: 30px }</style><link rel="stylesheet" href="b.css"></head><body><div id="a"></div></body>"#;
    let mut doc = Document::from_html("p.html", html);
    doc.load_links_with(|href| {
        let css = match href {
            "a.css" => "#a { height: 10px; width: 10px; min-height: 1px }",
            _ => "#a { min-height: 2px }",
        };
        Ok((href.to_string(), css.to_string()))
    });
    let frame = doc.frame(viewport());
    let a = doc
        .tree()
        .descendants(doc.tree().root())
        .find(|&n| doc.selector(n) == "div#a")
        .unwrap();
    let rect = frame.layout.box_of(a).unwrap().rect;
    assert_eq!((rect.w, rect.h), (10.0, 30.0));
    // A host's own sheet still goes last.
    doc.set_stylesheet("host.css", "#a { height: 40px }");
    let frame = doc.frame(viewport());
    assert_eq!(frame.layout.box_of(a).unwrap().rect.h, 40.0);
}
