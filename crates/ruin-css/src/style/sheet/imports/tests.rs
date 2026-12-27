use super::*;

fn parse(place: &Place, css: &str) -> (StyleSheet, Vec<Diagnostic>) {
    let mut diags = Vec::new();
    let sheet = parse_sheet_at(
        place,
        css,
        SourceId(0),
        0,
        Origin::Author,
        &mut Atoms::default(),
        &mut diags,
    );
    (sheet, diags)
}

fn at(address: &str, css: &str) -> (StyleSheet, Vec<Diagnostic>) {
    parse(&Place::at(address), css)
}

fn codes(diags: &[Diagnostic]) -> Vec<&'static str> {
    diags.iter().map(|d| d.code).collect()
}

/// An import as `address`, its layer and its media queries.
fn list(sheet: &StyleSheet) -> Vec<String> {
    sheet
        .imports
        .iter()
        .map(|i| {
            let mut s = i.address.to_string();
            if !i.place.layer.is_empty() {
                let _ = write!(s, " in {}", Path(&i.place.layer));
            }
            for m in &i.place.media {
                let _ = write!(s, " when {}", m.text);
            }
            s
        })
        .collect()
}

#[test]
fn an_import_names_a_sheet_and_its_place() {
    let css = r#"@charset "utf-8";
        @import "a.css";
        @import url(b.css);
        @import url("../c.css") layer(base.reset);
        @import 'd.css' screen and (min-width: 600px), print;
        @IMPORT "e.css" LAYER(theme) supports(display: flex) (width > 10px);
        @import "f.css" supports((display: flex) and (not (display: nonsense)));
        @import "https://a.example/g.css";
        p { color: red }"#;
    let (sheet, diags) = at("ui/main.css", css);
    assert_eq!(codes(&diags), [""; 0]);
    assert_eq!(
        list(&sheet),
        [
            "ui/a.css",
            "ui/b.css",
            "c.css in base.reset",
            "ui/d.css when screen and (min-width: 600px), print",
            "ui/e.css in theme when (width > 10px)",
            "ui/f.css",
            "https://a.example/g.css",
        ]
    );
    let a = sheet.imports[0].span;
    assert_eq!(&css[a.start as usize..a.end as usize], r#"@import "a.css";"#);
    assert_eq!(sheet.rules.len(), 1);
}

#[test]
fn a_sheet_that_isnt_supported_isnt_read_but_its_layer_is_there() {
    let (sheet, diags) = at(
        "a.css",
        r#"@import "b.css" layer(b) supports(display: nonsense); @layer a;"#,
    );
    assert_eq!(codes(&diags), [""; 0]);
    assert!(sheet.imports.is_empty());
    let names: Vec<_> = sheet.layers.iter().filter_map(|l| l.name.as_deref()).collect();
    assert_eq!(names, ["b", "a"]);
}

#[test]
fn an_import_after_a_rule_is_an_error() {
    for css in [
        r#"p { color: red } @import "a.css";"#,
        r#"@media print {} @import "a.css";"#,
        r#"@layer a {} @import "a.css";"#,
        r#"@font-face { font-family: x; src: url(x.ttf) } @import "a.css";"#,
        r#"@media print { @import "a.css"; }"#,
    ] {
        let (sheet, diags) = at("a.css", css);
        assert_eq!(codes(&diags), ["misplaced-import"], "{css}");
        assert!(sheet.imports.is_empty(), "{css}");
    }
    let (sheet, diags) = at("a.css", r#"@layer a, b; @import "a.css"; p { color: red }"#);
    assert_eq!((sheet.imports.len(), codes(&diags)), (1, vec![]));
}

#[test]
fn an_import_without_an_address_is_an_error() {
    for css in [
        "@import;",
        "@import foo.css;",
        r#"@import "";"#,
        "@import url(a.css b);",
    ] {
        let (sheet, diags) = at("a.css", css);
        assert!(!diags.is_empty(), "{css}");
        assert!(sheet.imports.is_empty(), "{css}");
    }
}

#[test]
fn what_is_around_an_import_is_around_what_it_imports() {
    let (outer, _) = at("a.css", r#"@layer z; @import "ui/b.css" layer(b) (width > 10px);"#);
    let (inner, diags) = parse(
        &outer.imports[0].place,
        r#"@import "c.css" layer(c) print; p { color: red }"#,
    );
    assert_eq!(codes(&diags), [""; 0]);
    assert_eq!(list(&inner), ["ui/c.css in b.c when (width > 10px) when print"]);
    let rule = &inner.rules[0];
    let layer = &inner.layers[rule.layer.unwrap() as usize];
    assert_eq!((layer.name.as_deref(), layer.parent), (Some("b"), None));
    assert!(rule.media.is_some());
    // The layers before it come first, though this sheet doesn't name them.
    assert_eq!(inner.layers[0].name.as_deref(), Some("z"));
}

#[test]
fn a_layer_without_a_name_is_its_own() {
    let (sheet, _) = at("a.css", r#"@import "b.css" layer; @import "c.css" layer;"#);
    let names: Vec<_> = sheet.imports.iter().map(|i| i.place.layer[0].clone()).collect();
    assert_ne!(names[0], names[1]);
    assert!(names.iter().all(|n| layer_name(Some(n)).is_none()));
    assert!(layer_name(Some(&"theme".into())).is_some());
}

#[test]
fn a_copy_written_out_says_the_same() {
    let css = r#"@import "c.css"; p { background: url(d.png) }"#;
    let (outer, _) = at("a.css", r#"@layer z; @import "ui/b.css" layer(b) (width > 10px);"#);
    let place = &outer.imports[0].place;
    let (inner, _) = parse(place, css);
    let cut: Vec<_> = inner
        .imports
        .iter()
        .map(|i| i.span.start as usize..i.span.end as usize)
        .collect();
    let copy = place.written(css, &cut);
    let (again, diags) = parse(&Place::default(), &copy);
    assert_eq!(codes(&diags), [""; 0], "{copy}");
    assert_eq!(again.rules.len(), 1);
    let names = |s: &StyleSheet| s.layers.iter().map(|l| l.name.clone()).collect::<Vec<_>>();
    assert_eq!(names(&again), names(&inner), "{copy}");
    assert_eq!(
        format!("{:?}", again.rules[0].declarations[0].decl),
        format!("{:?}", inner.rules[0].declarations[0].decl),
    );
    assert!(copy.contains("ui/d.png"), "{copy}");
}

#[test]
fn addresses_are_from_the_sheet() {
    let (sheet, _) = at(
        "ui/a.css",
        "p { background: url(b.png) } @font-face { font-family: x; src: url('../f.ttf') }",
    );
    let text = format!("{sheet:?}");
    assert!(text.contains("ui/b.png") && !text.contains("../f.ttf"), "{text}");
}
