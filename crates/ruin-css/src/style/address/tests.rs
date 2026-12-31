
use super::*;

#[test]
fn an_address_is_from_its_sheet() {
    for (sheet, address, expected) in [
        ("style.css", "a.png", "a.png"),
        ("ui/style.css", "a.png", "ui/a.png"),
        ("ui/style.css", "img/a.png#xywh=0,0,8,8", "ui/img/a.png#xywh=0,0,8,8"),
        ("ui/style.css", "./a.png", "ui/a.png"),
        ("ui/style.css", "../a.png", "a.png"),
        ("ui/style.css", "../../a.png", "../a.png"),
        ("../ui/style.css", "../../a.png", "../../a.png"),
        ("./ui/style.css?v=2/3", "a.png?x=../y", "ui/a.png?x=../y"),
        (r"ui\dark\style.css", "a.png", "ui/dark/a.png"),
        // Whole already, or nothing to put a folder before.
        ("ui/style.css", "", ""),
        ("ui/style.css", "#mark", "#mark"),
        ("ui/style.css", "/a.png", "/a.png"),
        ("ui/style.css", "data:image/png;base64,AA", "data:image/png;base64,AA"),
        ("ui/style.css", "pad:south", "pad:south"),
        ("ui/style.css", "https://a.example/b.png", "https://a.example/b.png"),
        ("data:text/css,x/y", "a.png", "a.png"),
        // A site's own rules.
        ("https://a.example/ui/style.css", "../a.png", "https://a.example/a.png"),
        (
            "https://a.example/ui/style.css",
            "../../a.png",
            "https://a.example/a.png",
        ),
        ("https://a.example/ui/style.css", "/a.png", "https://a.example/a.png"),
        (
            "https://a.example/ui/style.css",
            "//b.example/a.png",
            "https://b.example/a.png",
        ),
        ("https://a.example/style.css", "a.png", "https://a.example/a.png"),
        ("https://a.example", "a.png", "https://a.example/a.png"),
        // An engine's, and a computer's.
        ("res://ui/style.css", "../a.png", "res://a.png"),
        ("res://style.css", "a.png", "res://a.png"),
        ("/ui/style.css", "../../a.png", "/a.png"),
        (r"C:\ui\style.css", "a.png", r"C:\ui/a.png"),
        ("asset:ui/style.css", "a.png", "asset:ui/a.png"),
    ] {
        assert_eq!(resolve(sheet, address), expected, "{address} in {sheet}");
    }
}

#[test]
fn an_address_written_from_the_page_gets_the_one_to_write() {
    for (sheet, written, write) in [
        ("ui/style.css", "ui/dot.png", Some("url(dot.png)")),
        ("ui/style.css", "img/dot.png", Some("url(../img/dot.png)")),
        ("ui/dark/style.css", "ui/dark/a/dot.png", Some("url(a/dot.png)")),
        ("ui/dark/style.css", "ui/dot.png", Some("url(../../ui/dot.png)")),
        ("style.css", "dot.png", None),
        ("ui/style.css", "../dot.png", None),
        ("ui/style.css", "/dot.png", None),
        ("../ui/style.css", "dot.png", None),
        ("https://a.example/ui/style.css", "ui/dot.png", None),
    ] {
        let address = resolve(sheet, written);
        let help = from_page_help(sheet, &address);
        assert_eq!(help.is_some(), write.is_some(), "{written} in {sheet}: {help:?}");
        if let (Some(help), Some(write)) = (help, write) {
            assert!(help.contains(&format!("`{written}` from the page")), "{help}");
            assert!(help.ends_with(&format!("write `{write}`")), "{help}");
        }
    }
}

#[test]
fn a_copy_of_a_sheet_has_the_pages_addresses() {
    let css = r#"/* url(no.png) */ a { background: url( b.png ) red, url("c d.png"), url(#e); content: "url(f)" }"#;
    assert_eq!(
        rewrite(css, "ui/style.css"),
        r#"/* url(no.png) */ a { background: url("ui/b.png") red, url("ui/c d.png"), url(#e); content: "url(f)" }"#
    );
    assert!(matches!(rewrite(css, "style.css"), Cow::Borrowed(_)));
}
