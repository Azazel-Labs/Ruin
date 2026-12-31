
use crate::dom::{Atoms, SourceId};
use crate::style::selector::PseudoElement;
use crate::style::sheet::{Origin, parse_sheet};

#[test]
fn rules_keep_what_applies() {
    let css = "input, input::placeholder { color: red; padding: 1px 2px; font: 12px serif }
            p::selection { background: var(--b); color: blue; font-size: 2em; --x: 1 }
            a::selection { background: red } b::selection { background: url(x.png) red }";
    let mut diags = Vec::new();
    let sheet = parse_sheet(css, SourceId(0), 7, Origin::Author, &mut Atoms::default(), &mut diags);
    let said: Vec<_> = diags.iter().map(|d| (d.code, &*d.message)).collect();
    assert_eq!(
        said,
        [
            (
                "not-in-pseudo-element",
                "`padding` doesn't apply to `::placeholder`; it's ignored"
            ),
            (
                "not-in-pseudo-element",
                "`font-size` doesn't apply to `::selection`; it's ignored"
            ),
            (
                "not-in-pseudo-element",
                "`background` doesn't apply to `::selection`; it's ignored"
            ),
        ]
    );
    let rules: Vec<_> = sheet
        .rules
        .iter()
        .map(|r| (r.selectors[0].element, r.selectors.len(), r.declarations.len()))
        .collect();
    let all = sheet.rules[0].declarations.len();
    assert_eq!(
        rules,
        [
            (PseudoElement::None, 1, all),
            (PseudoElement::Placeholder, 1, all - 4),
            (PseudoElement::Selection, 1, 3),
            (PseudoElement::Selection, 1, 1),
            (PseudoElement::Selection, 1, 1),
        ]
    );
}

#[test]
fn a_highlight_takes_what_moves_no_text() {
    let css = "p::highlight(a), p::spelling-error { color: red; text-decoration: wavy underline; padding: 0;
            text-underline-offset: 2px; text-shadow: 0 0 2px blue }";
    let mut diags = Vec::new();
    let sheet = parse_sheet(css, SourceId(0), 7, Origin::Author, &mut Atoms::default(), &mut diags);
    let said: Vec<_> = diags.iter().map(|d| &*d.message).collect();
    assert_eq!(
        said,
        [
            "`padding` doesn't apply to `::spelling-error`; it's ignored",
            "`padding` doesn't apply to `::highlight()`; it's ignored",
        ]
    );
    let kinds: Vec<_> = sheet.rules.iter().map(|r| r.selectors[0].element).collect();
    assert_eq!(kinds, [PseudoElement::SpellingError, PseudoElement::Highlight]);
    let kept = sheet.rules[0].declarations.len();
    assert_eq!(kept, sheet.rules[1].declarations.len());
    // `color`, the longhands of `text-decoration`, the offset and the shadow.
    assert!(kept >= 6, "{kept}");
}

#[test]
fn a_first_line_takes_what_text_has() {
    let css = "p::first-line { color: red; font-size: 2em; text-transform: uppercase; margin: 0; float: left }";
    let mut diags = Vec::new();
    let sheet = parse_sheet(css, SourceId(0), 7, Origin::Author, &mut Atoms::default(), &mut diags);
    let said: Vec<_> = diags.iter().map(|d| &*d.message).collect();
    assert_eq!(
        said,
        [
            "`margin` doesn't apply to `::first-line`; it's ignored",
            "`float` doesn't apply to `::first-line`; it's ignored",
        ]
    );
    let [rule] = &sheet.rules[..] else { panic!("one rule") };
    assert_eq!(
        (rule.selectors[0].element, rule.declarations.len()),
        (PseudoElement::FirstLine, 3)
    );
}
