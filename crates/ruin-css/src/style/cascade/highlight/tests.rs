
use super::*;
use crate::dom::parse;
use crate::style::computed::DecorationStyle;
use crate::style::sheet::parse_sheet;
use crate::style::values::Length;

/// How text marked as `kind`, or under the name `kind` is, is drawn in the element of id `id`.
fn style(css: &str, html: &str, id: &str, kind: Result<HighlightKind, &str>) -> HighlightStyle {
    let mut atoms = Atoms::default();
    let mut diags = Vec::new();
    let page = parse(SourceId(0), html, &mut atoms);
    let sheets = [parse_sheet(css, SourceId(1), 0, Origin::Author, &mut atoms, &mut diags)];
    let index = RuleIndex::new(&sheets, (800.0, 600.0));
    let kind = kind.unwrap_or_else(|name| HighlightKind::Named(atoms.intern(name)));
    let name = atoms.get(id);
    let node = page
        .tree
        .descendants(page.tree.root())
        .find(|&n| page.tree.element(n).is_some_and(|e| e.id == name))
        .unwrap();
    let mut input = |styles: Option<&mut Styles>, diags: &mut Vec<Diagnostic>| {
        let input = CascadeInput {
            tree: &page.tree,
            atoms: &mut atoms,
            sheets: &sheets,
            index: &index,
            source: SourceId(0),
            viewport: (800.0, 600.0),
            fonts: None,
        };
        match styles {
            None => (Some(compute(input, diags)), Vec::new()),
            Some(s) => (None, highlight_styles(input, s, &[(kind, node)], diags)),
        }
    };
    let mut styles = input(None, &mut diags).0.unwrap();
    let found = input(Some(&mut styles), &mut diags).1.remove(0);
    assert!(diags.is_empty(), "{diags:?}");
    found
}

fn colors(css: &str, html: &str, id: &str) -> HighlightStyle {
    style(css, html, id, Ok(HighlightKind::Selection))
}

const HTML: &str = r#"<main id="m"><p id="p">a <b id="b">b</b></p></main>"#;

/// Each color is of the nearest element that sets it, `currentColor` and `var()` are of the element the rule
/// matched, and with no rule there's none.
#[test]
fn selection_colors_come_from_the_nearest_rule() {
    let hex = |v| Some(Color::from_hex(v));
    assert_eq!(colors("p { color: red }", HTML, "b"), HighlightStyle::default());
    let css = "main { --c: #0000ff } main::selection { color: #ff0000; background: var(--c) }
            p { color: #00ff00 } p::selection { background: currentColor } b::selection { color: unset }";
    let of = |ink, background| HighlightStyle {
        ink: hex(ink),
        background: hex(background),
        ..HighlightStyle::default()
    };
    assert_eq!(colors(css, HTML, "m"), of(0xff0000, 0x0000ff));
    assert_eq!(colors(css, HTML, "p"), of(0xff0000, 0x00ff00));
    assert_eq!(colors(css, HTML, "b"), of(0xff0000, 0x00ff00));
    // The usual order of rules, whatever their selectors are of.
    let css = "#p::selection { color: #0000ff } p::selection { color: #ff0000 } ::selection { color: #00ff00 }";
    assert_eq!(colors(css, HTML, "p").ink, hex(0x0000ff));
    assert_eq!(colors(css, HTML, "b").ink, hex(0x00ff00));
    assert!(!colors(css, HTML, "b").background.is_some());
}

/// Each kind has its own rules, and each name of `::highlight()`.
#[test]
fn kinds_and_names_have_their_own_rules() {
    let css = "::highlight(a) { color: #ff0000 } ::highlight(b), ::target-text { color: #00ff00 }
            p::spelling-error { color: #0000ff }";
    let ink = |kind| style(css, HTML, "b", kind).ink;
    assert_eq!(ink(Err("a")), Some(Color::from_hex(0xff0000)));
    assert_eq!(ink(Err("b")), Some(Color::from_hex(0x00ff00)));
    assert_eq!(ink(Err("c")), None);
    assert_eq!(ink(Ok(HighlightKind::TargetText)), Some(Color::from_hex(0x00ff00)));
    assert_eq!(ink(Ok(HighlightKind::SpellingError)), Some(Color::from_hex(0x0000ff)));
    assert_eq!(ink(Ok(HighlightKind::GrammarError)), None);
    assert_eq!(ink(Ok(HighlightKind::Selection)), None);
}

/// Lines and shadows are the highlight's own, not the text's, in its color unless they say another.
#[test]
fn lines_and_shadows_are_the_highlights_own() {
    let css = "p { text-decoration: line-through; text-shadow: 1px 1px red; -webkit-text-fill-color: gray;
                text-underline-offset: 9px; font-size: 20px }
            p::highlight(a) { color: #ff0000; text-decoration: underline wavy; text-shadow: 0.5em 0 currentColor }
            b::highlight(a) { text-decoration: none } main::highlight(b) { background: #0000ff }";
    let a = style(css, HTML, "p", Err("a"));
    let red = Color::from_hex(0xff0000);
    assert_eq!(a.ink, Some(red));
    let lines = a.lines.unwrap();
    assert!(lines.line_through.is_none() && lines.overline.is_none());
    let line = lines.underline.unwrap();
    assert_eq!(
        (line.color, line.style, line.offset),
        (red, DecorationStyle::Wavy, None)
    );
    let shadow = a.shadow.unwrap();
    assert_eq!(shadow.len(), 1);
    assert_eq!(
        (shadow[0].x, shadow[0].color),
        (Length::Px(10.0), ColorValue::Color(red))
    );
    // Taken away inside, while the rest goes on.
    let inside = style(css, HTML, "b", Err("a"));
    assert_eq!(inside.lines, Some(Decorations::default()));
    assert_eq!(inside.ink, Some(red));
    let b = style(css, HTML, "b", Err("b"));
    assert_eq!(
        (b.lines.is_none(), b.shadow.is_none(), b.sets_colors()),
        (true, true, true)
    );
}
