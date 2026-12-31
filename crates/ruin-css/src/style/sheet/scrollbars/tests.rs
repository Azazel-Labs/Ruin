
use crate::dom::{Atoms, Diagnostic, Severity, SourceId};
use crate::style::sheet::{Origin, parse_sheet};

fn said(css: &str) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    parse_sheet(css, SourceId(0), 5, Origin::Author, &mut Atoms::default(), &mut diags);
    diags
}

#[test]
fn a_sheet_hears_once_what_to_write_instead() {
    let css = "a { colr: red } .list::-webkit-scrollbar { width: 8px }
            ::-webkit-scrollbar-thumb:hover, ::-WebKit-Scrollbar-Track { background: red }
            @media (width > 1px) { ::-webkit-scrollbar { display: none } } b { colr: red }";
    let found = said(css);
    let codes: Vec<_> = found.iter().map(|d| d.code).collect();
    assert_eq!(codes, ["unknown-property", "unsupported-selector", "unknown-property"]);
    let d = &found[1];
    assert_eq!(d.severity, Severity::Warning);
    assert_eq!(d.span.start as usize, css.find("::-webkit").unwrap() + 5);
    let help = d.help.as_deref().unwrap();
    assert!(
        help.contains("`scrollbar-width`") && help.contains("`scrollbar-color`"),
        "{help}"
    );
}

#[test]
fn a_sheet_with_the_standard_property_hears_nothing() {
    for own in [
        "scrollbar-width: none",
        "scrollbar-color: red blue",
        "scrollbar-color: var(--a)",
        "scrollbar-width: inherit",
    ] {
        let css = format!("a::-webkit-scrollbar {{ display: none }} @media (width > 1px) {{ a {{ {own} }} }}");
        assert!(said(&css).is_empty(), "{own}: {:?}", said(&css));
    }
}

#[test]
fn a_rule_for_something_else_too_is_an_error_as_ever() {
    for selectors in [
        "p, a::-webkit-scrollbar",
        "a::-webkit-scrollbar, p",
        "a::-webkit-resizer",
        "a:is(b, ::-webkit-scrollbar)::nope",
    ] {
        let found = said(&format!("{selectors} {{ width: 8px }} a {{ scrollbar-width: none }}"));
        assert!(
            found
                .iter()
                .any(|d| d.code == "unsupported-selector" && d.severity == Severity::Error),
            "{selectors}: {found:?}"
        );
    }
}
