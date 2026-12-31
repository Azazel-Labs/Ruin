
use super::*;

#[test]
fn line_col_counts_from_one() {
    let s = Source::new("a", "ab\ncdé\nf");
    assert_eq!(s.line_col(0), (1, 1));
    assert_eq!(s.line_col(3), (2, 1));
    assert_eq!(s.line_col(7), (2, 4));
    // Inside the é, and past the end.
    assert_eq!(s.line_col(6), (2, 3));
    assert_eq!(s.line_col(99), (3, 2));
    assert_eq!(s.line(2), "cdé");
}

#[test]
fn text_points_at_the_span() {
    let mut sources = Sources::default();
    let id = sources.add("page.css", "a {\n  colr: red;\n}");
    let d = Diagnostic::warning("unknown-property", id, Span::new(6, 10), "`colr` isn't a CSS property")
        .with_help("did you mean `color`?");
    let text = render_text(&[d], &sources);
    assert_eq!(
        text,
        "page.css:2:3: warning[unknown-property]: `colr` isn't a CSS property\n  2 |   colr: red;\n    |   ^^^^\n  help: did you mean `color`?\n"
    );
}

#[test]
fn a_long_line_is_shown_around_the_span() {
    let mut sources = Sources::default();
    let line = format!("{}<b>{}", "x".repeat(1000), "y".repeat(1000));
    let id = sources.add("page.html", line.as_str());
    let at = |start, end| {
        let d = Diagnostic::warning("a", id, Span::new(start, end), "b");
        let text = render_text(&[d], &sources);
        let mut lines = text.lines().skip(1).map(|l| l.chars().skip(6).collect::<String>());
        (lines.next().unwrap(), lines.next().unwrap())
    };
    let (shown, caret) = at(1000, 1003);
    assert_eq!(shown.chars().count(), 201);
    assert!(shown.starts_with("…x") && shown.ends_with("y…"), "{shown}");
    assert_eq!(shown.find("<b>").map(|k| shown[..k].chars().count()), caret.find('^'));
    assert_eq!(caret.trim(), "^^^");
    let (shown, caret) = at(0, 1500);
    assert!(shown.starts_with("xx") && shown.ends_with('…'), "{shown}");
    assert_eq!(caret, "^".repeat(200));
}

#[test]
fn a_place_in_code_is_shown_with_its_line_when_there_is_one() {
    let site = CodeSite {
        file: "menu.luax".into(),
        line: 12,
        column: 3,
        function: None,
    };
    let mut sources = Sources::default();
    let known = sources.push(Source::of_site(&site, "  <dvi clas=\"x\">"));
    let unknown = sources.push(Source::of_site(&site, ""));
    let nowhere = sources.push(Source::of_code("dvi"));
    let text = |source| {
        render_text(
            &[Diagnostic::warning("c", source, Span::new(0, 4), "m").with_help("h")],
            &sources,
        )
    };
    assert_eq!(
        text(known),
        "menu.luax:12:3: warning[c]: m\n  12 |   <dvi clas=\"x\">\n     |   ^^^^\n  help: h\n"
    );
    assert_eq!(text(unknown), "menu.luax:12:3: warning[c]: m\n  help: h\n");
    assert_eq!(
        text(nowhere),
        "made by code:1:1: warning[c]: m\n  1 | <dvi>\n    | ^^^^\n  help: h\n"
    );
    assert!(sources.get(known).is_placed() && !sources.get(nowhere).is_placed());
}

#[test]
fn suggests_near_misses_only() {
    let props = ["color", "background-color", "border"];
    assert_eq!(suggest("colr", props), Some("color"));
    assert_eq!(suggest("backgrond-color", props), Some("background-color"));
    assert_eq!(suggest("zzz", props), None);
}
