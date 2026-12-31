use super::*;

/// A sheet over the sharing size with every kind of selector that holds atoms, diagnostics, keyframes, layers
/// and nesting; `tag` keeps each test's text its own, as tests run at once.
fn sheet_text(tag: &str) -> String {
    let mut css = format!("/* {tag} */\n@layer base, app;\n");
    for i in 0..12 {
        css.push_str(&format!(
            "@layer app {{ .card-{i} {{ color: red; padding: {i}px; &:hover {{ color: blue }} & > .icon {{ width: 1em }} }} }}\n\
             div#main-{i}.panel[data-k=\"{i}\" i]:lang(fr):not(.off, span):is(.a, p > em):where(:has(> img.thumb)):state(open-{i}) {{ margin: 0 }}\n\
             li:nth-child(2n+1 of .row-{i}, [hidden]) {{ unknown-prop-{i}: 1; color: var(--c-{i}) }}\n\
             @media (width > {i}00px) {{ .wide-{i} b {{ display: none }} }}\n\
             @supports selector(.probe-{i}) {{ .probe-{i} {{ gap: 2px }} }}\n\
             :bogus-{i} {{ color: red }}\n"
        ));
    }
    css.push_str("@keyframes spin { from { transform: rotate(0deg) } to { transform: rotate(360deg) } }\n");
    assert!(css.len() >= SHARED_FROM);
    css
}

/// A document's table before its sheets: what its markup interned, different for each document.
fn page_atoms(names: &[&str]) -> Atoms {
    let mut atoms = Atoms::default();
    for name in names {
        atoms.intern(name);
    }
    atoms
}

/// Sheet, diagnostics and names, as text to compare.
fn parsed(sheet: &StyleSheet, diags: &[Diagnostic], atoms: &Atoms) -> (String, String, Vec<String>) {
    (
        format!("{sheet:?}"),
        format!("{diags:?}"),
        atoms.names().map(str::to_owned).collect(),
    )
}

#[test]
fn each_document_gets_what_parsing_alone_gives() {
    let text = sheet_text("each document");
    let pages: [&[&str]; 4] = [
        &["html", "body", "div"],
        &["panel", "img", "fr", "lang", "card-3", "x"],
        &[],
        &["thumb", "data-k", "row-7", "li", "em", "span"],
    ];
    let mut kept = Vec::new();
    for (n, names) in pages.iter().enumerate() {
        for base in [0, 40] {
            let source = SourceId(n as u32 + 1);
            let (mut alone, mut alone_diags) = (page_atoms(names), Vec::new());
            let fresh = crate::style::parse_sheet(&text, source, base, Origin::Author, &mut alone, &mut alone_diags);
            let (mut atoms, mut diags) = (
                page_atoms(names),
                vec![Diagnostic::error("earlier", SourceId(9), Default::default(), "kept")],
            );
            let (sheet, shared) = parse_sheet_shared(&text, source, base, Origin::Author, &mut atoms, &mut diags);
            assert_eq!(diags.remove(0).code, "earlier", "diagnostics are appended");
            assert!(!alone_diags.is_empty());
            assert_eq!(
                parsed(&sheet, &diags, &atoms),
                parsed(&fresh, &alone_diags, &alone),
                "page {n}, base {base}"
            );
            kept.push(shared.expect("a long sheet is shared"));
        }
    }
    // One per place in a source; the first document parsed alone, the rest shared the second's parse.
    for (i, shared) in kept.iter().enumerate() {
        assert!(Arc::ptr_eq(shared, &kept[i % 2]));
    }
    assert!(kept[0].parsed.get().is_some() && kept[1].parsed.get().is_some());
}

#[test]
fn origins_are_shared_apart_and_short_sheets_not_at_all() {
    let text = sheet_text("origins");
    let mut atoms = Atoms::default();
    let (_, author) = parse_sheet_shared(&text, SourceId(1), 0, Origin::Author, &mut atoms, &mut Vec::new());
    let (_, agent) = parse_sheet_shared(&text, SourceId(1), 0, Origin::UserAgent, &mut atoms, &mut Vec::new());
    assert!(!Arc::ptr_eq(&author.unwrap(), &agent.unwrap()));
    let (sheet, none) = parse_sheet_shared(
        ".a { color: red }",
        SourceId(1),
        0,
        Origin::Author,
        &mut atoms,
        &mut Vec::new(),
    );
    assert!(none.is_none());
    assert_eq!(sheet.rules.len(), 1);
}

#[test]
fn a_page_of_the_webs_shares_with_its_own_kind() {
    let text = sheet_text("web") + ".card-1::-webkit-scrollbar { width: 8px }";
    let mut atoms = Atoms::default();
    let mut parse = |web: bool| {
        let place = Place::default().on_web(web);
        let mut diags = Vec::new();
        let (_, shared) = parse_sheet_in(&place, &text, SourceId(1), 0, Origin::Author, &mut atoms, &mut diags);
        let told = diags.iter().any(|d| d.message.contains("-webkit-scrollbar"));
        (shared.unwrap(), told)
    };
    let sheets = [false, true, false, true].map(&mut parse);
    assert!(Arc::ptr_eq(&sheets[0].0, &sheets[2].0) && Arc::ptr_eq(&sheets[1].0, &sheets[3].0));
    assert!(!Arc::ptr_eq(&sheets[0].0, &sheets[1].0));
    assert_eq!(sheets.each_ref().map(|s| s.1), [true, false, true, false]);
}

#[test]
fn a_sheet_no_document_keeps_is_parsed_afresh() {
    let text = sheet_text("forgotten");
    let mut atoms = Atoms::default();
    let first = parse_sheet_shared(&text, SourceId(1), 0, Origin::Author, &mut atoms, &mut Vec::new()).1;
    let second = parse_sheet_shared(&text, SourceId(1), 0, Origin::Author, &mut atoms, &mut Vec::new()).1;
    assert!(second.as_ref().unwrap().parsed.get().is_some());
    drop((first, second));
    let again = parse_sheet_shared(&text, SourceId(1), 0, Origin::Author, &mut atoms, &mut Vec::new()).1;
    assert!(again.unwrap().parsed.get().is_none(), "a new first use");
}

/// A style sheet has thousands of these: a value that would make them all larger goes in a box.
#[test]
fn declarations_stay_small() {
    assert!(size_of::<crate::style::sheet::Declaration>() <= 56);
}

/// What's kept to share a sheet has no copy of its text.
#[test]
fn the_text_is_held_once() {
    let page = crate::dom::SourceText::from(format!("<style>{}</style>", "a { color: red }\n".repeat(200)));
    let text = SheetText::part(&page, 7..page.len() - 8);
    let mut diags = Vec::new();
    let atoms = &mut Atoms::default();
    let (sheet, shared) = read_sheet_in(
        None,
        &Place::default(),
        &text,
        SourceId(0),
        7,
        Origin::Author,
        atoms,
        &mut diags,
    );
    assert_eq!(sheet.rules.len(), 200);
    assert!(std::ptr::eq(
        &*shared.expect("a long sheet is shared").text,
        &page[7..page.len() - 8]
    ));
}
