//! Sheets that import others: `@import`, and addresses from where the sheet is.

use super::*;

const VIEW: Viewport = Viewport {
    width: 800.0,
    height: 600.0,
    auto_height: false,
};

/// Loads what `doc` waits for from `files`, one sheet at a time, as a host in its own time does. Returns the addresses
/// it asked for.
fn load(doc: &mut Document, files: &[(&str, &str)]) -> Vec<String> {
    let mut asked = Vec::new();
    while let Some(address) = doc.wanted_stylesheets().first().cloned() {
        match files.iter().find(|(a, _)| *a == address) {
            Some((_, css)) => doc.load_stylesheet(&address, css),
            None => doc.stylesheet_failed(&address, "there's no such file"),
        }
        asked.push(address);
    }
    asked
}

fn page(html: &str, files: &[(&str, &str)]) -> Document {
    let mut doc = Document::from_html("page.html", html);
    load(&mut doc, files);
    doc
}

/// The width of `#c`, once what's drawn is as in a frame made anew.
fn width(doc: &mut Document, view: Viewport) -> f32 {
    doc.update(view);
    let live = doc.current().unwrap().display_list.clone();
    let c = doc.element_by_id("c").unwrap();
    let w = doc.element_rect(c).unwrap().w;
    assert_eq!(live, doc.frame(view).display_list);
    w
}

fn codes(doc: &Document) -> Vec<&'static str> {
    doc.diagnostics().iter().map(|d| d.code).collect()
}

fn names(doc: &Document) -> Vec<&str> {
    doc.sheet_info.iter().skip(1).map(|s| &*s.name).collect()
}

const LINK: &str = "<link rel='stylesheet' href='ui/main.css'><div id='c'></div>";

#[test]
fn a_sheet_has_the_rules_of_those_it_imports() {
    let files = [
        (
            "ui/main.css",
            "@import 'a.css'; @import url('../b.css'); #c { height: 10px }",
        ),
        ("ui/a.css", "@import 'deep/c.css'; #c { width: 20px }"),
        ("ui/deep/c.css", "#c { width: 30px; min-width: 25px }"),
        ("b.css", "body { margin: 0 }"),
    ];
    let mut doc = Document::from_html("page.html", LINK);
    assert_eq!(
        load(&mut doc, &files),
        ["ui/main.css", "ui/a.css", "b.css", "ui/deep/c.css"]
    );
    assert_eq!(names(&doc), ["ui/deep/c.css", "ui/a.css", "b.css", "ui/main.css"]);
    assert_eq!(width(&mut doc, VIEW), 25.0);
    assert_eq!(codes(&doc), [""; 0]);
}

#[test]
fn the_order_they_come_in_makes_no_difference() {
    let html = "<style>@import 'a.css'; @import 'b.css'; @import 'c.css';</style><div id='c'></div>";
    let (a, b, c) = (
        "@import 'a2.css'; #c { width: 1px }",
        "@import 'b2.css'; #c { width: 2px }",
        "#c { width: 3px }",
    );
    let files = [
        ("a.css", a),
        ("b.css", b),
        ("c.css", c),
        ("a2.css", "#c { width: 4px }"),
        ("b2.css", "#c { width: 5px }"),
    ];
    let expected = names(&page(html, &files)).join(" ");
    assert_eq!(expected, "a2.css a.css b2.css b.css c.css page.html#style0");
    for first in ["c.css", "b.css", "a.css"] {
        let mut doc = Document::from_html("page.html", html);
        let css = files.iter().find(|(a, _)| *a == first).unwrap().1;
        doc.load_stylesheet(first, css);
        width(&mut doc, VIEW);
        load(&mut doc, &files);
        assert_eq!(names(&doc).join(" "), expected, "{first} first");
        assert_eq!(width(&mut doc, VIEW), 3.0);
    }
}

#[test]
fn an_import_has_its_layer_and_its_media() {
    let files = [
        (
            "ui/main.css",
            "@layer low; @import 'a.css' layer(high); @import 'b.css' layer(low); @import 'n.css' (width < 500px);
             @layer low { #c { height: 10px } }",
        ),
        ("ui/a.css", "#c { width: 20px }"),
        ("ui/b.css", "#c { width: 30px }"),
        ("ui/n.css", "#c { width: 40px }"),
    ];
    let mut doc = page(LINK, &files);
    let narrow = Viewport { width: 400.0, ..VIEW };
    assert_eq!(width(&mut doc, VIEW), 20.0);
    assert_eq!(width(&mut doc, narrow), 40.0);
    assert_eq!(width(&mut doc, VIEW), 20.0);
    assert_eq!(codes(&doc), [""; 0]);
}

#[test]
fn a_links_media_is_around_what_its_sheet_imports() {
    let html = "<link id='l' rel='stylesheet' href='m.css' media='(width < 500px)'><div id='c'></div>";
    let files = [("m.css", "@import 'a.css';"), ("a.css", "#c { width: 20px }")];
    let mut doc = page(html, &files);
    assert_eq!(width(&mut doc, VIEW), 800.0);
    let link = doc.element_by_id("l").unwrap();
    doc.set_attr(link, "media", Some("(width > 500px)"));
    assert_eq!(width(&mut doc, VIEW), 20.0);
    doc.remove(link).unwrap();
    assert_eq!(width(&mut doc, VIEW), 800.0);
    assert_eq!(names(&doc), [""; 0]);
}

#[test]
fn a_sheet_thats_replaced_keeps_what_it_still_imports() {
    let files = [
        ("ui/main.css", "@import 'a.css'; @import 'b.css' layer(x);"),
        ("ui/a.css", "@import 'a2.css'; #c { height: 10px }"),
        ("ui/a2.css", "#c { width: 20px }"),
        ("ui/b.css", "#c { width: 30px }"),
        ("ui/new.css", "#c { width: 50px }"),
    ];
    let mut doc = page(LINK, &files);
    assert_eq!(width(&mut doc, VIEW), 20.0);
    // Only what's new is asked for.
    doc.set_stylesheet("ui/main.css", "@import 'a.css' layer(x); @import 'b.css';");
    assert_eq!(doc.wanted_stylesheets(), [""; 0]);
    assert_eq!(width(&mut doc, VIEW), 30.0);
    doc.set_stylesheet("ui/main.css", "@import 'a.css'; @import 'new.css';");
    assert_eq!(names(&doc), ["ui/a2.css", "ui/a.css", "ui/main.css"]);
    assert_eq!(load(&mut doc, &files), ["ui/new.css"]);
    assert_eq!(width(&mut doc, VIEW), 50.0);
    // An imported one keeps its place.
    doc.set_stylesheet("ui/main.css", "@import 'a.css' (width < 500px); #c { width: 1px }");
    doc.set_stylesheet("ui/a.css", "@import 'a2.css'; #c { width: 60px !important }");
    assert_eq!(width(&mut doc, VIEW), 1.0);
    assert_eq!(width(&mut doc, Viewport { width: 400.0, ..VIEW }), 60.0);
    doc.set_stylesheet("ui/main.css", "");
    assert_eq!(names(&doc), ["ui/main.css"]);
    assert_eq!(codes(&doc), [""; 0]);
}

#[test]
fn sheets_that_import_each_other_are_read_once() {
    let files = [
        ("ui/main.css", "@import '../ui/a.css'; #c { height: 10px }"),
        ("ui/a.css", "@import 'main.css'; @import 'a.css'; #c { width: 20px }"),
    ];
    let mut doc = page(LINK, &files);
    assert_eq!(codes(&doc), ["circular-import", "circular-import"]);
    assert_eq!(width(&mut doc, VIEW), 20.0);
}

#[test]
fn a_page_imports_only_so_many_sheets() {
    // Each brings two of the next: without an end, 2^40.
    let mut doc = Document::from_html("page.html", "<style>@import '0.css';</style><div id='c'></div>");
    let mut reads = 0;
    doc.load_links_with(|address| {
        reads += 1;
        let n: u32 = address.strip_suffix(".css").unwrap().parse().unwrap();
        let next = n + 1;
        Ok((
            address.into(),
            format!("@import '{next}.css' print; @import '{next}.css'; #c {{ width: 9px }}"),
        ))
    });
    assert!(reads <= 256, "{reads}");
    assert!(names(&doc).len() <= 257);
    assert!(codes(&doc).contains(&"too-many-imports"));
    assert_eq!(width(&mut doc, VIEW), 9.0);
}

#[test]
fn an_import_that_cant_be_read_is_an_error_where_its_named() {
    let css = "@layer a;\n@import 'gone.css';";
    let doc = page(LINK, &[("ui/main.css", css)]);
    let d = &doc.diagnostics()[0];
    assert_eq!(d.code, "missing-stylesheet");
    assert_eq!(doc.sources().get(d.source).name, "ui/main.css");
    assert_eq!(&css[d.span.start as usize..d.span.end as usize], "@import 'gone.css';");
    // It goes when the rule does.
    let mut doc = doc;
    doc.set_stylesheet("ui/main.css", "");
    assert_eq!(codes(&doc), [""; 0]);
}

#[test]
fn ruins_own_sheets_can_be_imported() {
    let doc = Document::from_html(
        "page.html",
        "<style>@import 'ruin:native' layer(base); @import 'ruin:nothing';</style>",
    );
    assert!(doc.has_native_style());
    assert_eq!(doc.wanted_stylesheets(), [""; 0]);
    assert_eq!(codes(&doc), ["missing-stylesheet"]);
}

#[test]
fn a_hosts_sheet_can_import() {
    let mut doc = Document::from_html("page.html", "<style>#c { width: 5px }</style><div id='c'></div>");
    doc.set_stylesheet("theme", "@import 'a.css';");
    assert_eq!(load(&mut doc, &[("a.css", "#c { width: 20px }")]), ["a.css"]);
    assert_eq!(width(&mut doc, VIEW), 20.0);
}

#[test]
fn addresses_are_from_the_sheet_that_uses_them() {
    let files = [
        (
            "ui/main.css",
            "@import 'in/a.css'; :root { --own: url(own.png) }
             @font-face { font-family: x; src: url(x.ttf) }
             #d { background: url(main.png) } #c { background: url(main.png), var(--page) }
             #c::before { content: ''; background: var(--own) }",
        ),
        ("ui/in/a.css", "#c::after { content: ''; background: url(\"a.png\") }"),
    ];
    let html = "<style>:root { --page: url(page.png) } body { background: url(body.png) }</style>
        <link rel='stylesheet' href='ui/main.css'>
        <div id='c' style='border-image: url(inline.png) 1'></div><p style='background: var(--own)'>a</p>";
    let mut doc = page(html, &files);
    doc.update(VIEW);
    let c = doc.element_by_id("c").unwrap();
    let style = |n| format!("{:?}", doc.current().unwrap().styles.get(n).unwrap());
    let own = style(c);
    // A variable's address is from the sheet with the `var()`, as the standard has it.
    assert!(
        own.contains("\"ui/main.png\"") && own.contains("\"ui/page.png\""),
        "{own}"
    );
    let p = doc
        .tree()
        .descendants(doc.tree().root())
        .find(|&n| doc.tree().element(n).is_some_and(|e| doc.atoms().name(e.tag) == "p"));
    let p = style(p.unwrap());
    assert!(p.contains("\"own.png\""), "{p}");
    let images = doc.wanted_images();
    for src in ["ui/main.png", "body.png", "inline.png", "ui/in/a.png"] {
        assert!(images.iter().any(|i| i == src), "{src}: {images:?}");
    }
    assert_eq!(doc.wanted_fonts(), ["ui/x.ttf"]);
}

#[test]
fn a_file_named_from_the_page_is_missing_with_what_to_write() {
    let css = "@font-face { font-family: F; src: url(ui/f.ttf) } #c { background: url(ui/dot.png) } \
               a { background: url(gone.png) }";
    let mut doc = page(
        &format!("{LINK}<style>b {{ background: url(ui/none.png) }}</style>"),
        &[("ui/main.css", css)],
    );
    assert_eq!(doc.wanted_images(), ["ui/ui/dot.png", "ui/gone.png", "ui/none.png"]);
    for image in doc.wanted_images() {
        doc.image_failed(&image, "there's no such file");
    }
    doc.font_failed("ui/ui/f.ttf", "there's no such file".into());
    let found = doc.diagnostics();
    let help: Vec<Option<&str>> = found.iter().map(|d| d.help.as_deref()).collect();
    assert_eq!(help.len(), 4);
    let written = |n: usize, write: &str| assert!(help[n].is_some_and(|h| h.ends_with(write)), "{:?}", help[n]);
    written(0, "if the file is at `ui/dot.png` from the page, write `url(dot.png)`");
    written(
        1,
        "if the file is at `gone.png` from the page, write `url(../gone.png)`",
    );
    assert_eq!(help[2], None, "the page's own addresses are from the page");
    written(3, "if the file is at `ui/f.ttf` from the page, write `url(f.ttf)`");
}

/// How long what's around the page's imported sheets is, for each.
fn around(doc: &Document) -> u64 {
    doc.sheet_info.iter().map(|s| s.place.size()).sum()
}

#[test]
fn what_is_around_a_pages_imports_has_a_limit() {
    let mut names: Vec<_> = (0..5000).map(|i| format!("layer-{i}")).collect();
    let imports: String = (0..256)
        .map(|i| format!("@import '{i}.css' layer(layer-{i});"))
        .collect();
    let html = |names: &[String]| format!("<style>@layer {};{imports}</style><div id='c'></div>", names.join(","));
    let read = |html: &str| {
        let mut doc = Document::from_html("page.html", html);
        doc.load_links_with(|a| Ok((a.into(), "#c { width: 9px }".into())));
        doc
    };
    let mut doc = read(&html(&names));
    assert_eq!(codes(&doc), ["too-many-imports"]);
    assert!((1 << 20..=1 << 21).contains(&around(&doc)), "{}", around(&doc));
    assert_eq!(width(&mut doc, VIEW), 9.0);
    // As many as a big page has are fine.
    names.truncate(300);
    let mut doc = read(&html(&names));
    assert_eq!(codes(&doc), [""; 0]);
    assert_eq!(names_of_imports(&doc), 256);
    assert_eq!(width(&mut doc, VIEW), 9.0);

    // Sheets in each other, each in the layers and queries of all those around it.
    let long = "x".repeat(20_000);
    let mut doc = Document::from_html("page.html", "<style>@import '0';</style>");
    doc.load_links_with(|a| {
        let next = a.parse::<u32>().unwrap() + 1;
        Ok((a.into(), format!("@import '{next}' layer({long}) (min-width: 1px);")))
    });
    assert!(codes(&doc).contains(&"too-many-imports"));
    assert!(around(&doc) <= 1 << 21, "{}", around(&doc));
}

fn names_of_imports(doc: &Document) -> usize {
    doc.sheet_info.iter().filter(|s| s.import.is_some()).count()
}

#[test]
fn a_long_sheet_isnt_imported_again_and_again() {
    let long = format!("/*{}*/ #c {{ width: 9px }}", " ".repeat(1 << 20));
    let imports: String = (1..50)
        .map(|i| format!("@import 'a.css' (min-width: {i}px);"))
        .collect();
    let mut doc = page(
        &format!("<style>{imports}</style><div id='c'></div>"),
        &[("a.css", &long)],
    );
    assert_eq!(names_of_imports(&doc), 8, "one, and 7 more");
    assert!(codes(&doc).iter().all(|c| *c == "too-many-imports"));
    assert_eq!(width(&mut doc, VIEW), 9.0);
}
