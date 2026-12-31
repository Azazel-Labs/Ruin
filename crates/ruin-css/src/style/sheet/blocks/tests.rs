
use super::*;
use crate::style::token::tokenize;

#[test]
fn a_bracket_holds_all_up_to_its_own() {
    let after = |text: &str| {
        let toks = tokenize(text);
        let close = matching_brace(&toks, 0);
        toks.get(close).map(|t| text[t.span.end as usize..].to_owned())
    };
    assert_eq!(after("{a}b").as_deref(), Some("b"));
    assert_eq!(after("{(})}b").as_deref(), Some("b"));
    assert_eq!(after("{[(]})]}b").as_deref(), Some("b"));
    assert_eq!(after("{f(}{)]{}})}b").as_deref(), Some("b"));
    assert_eq!(after("{(}b"), None);
    // Deeper than one number holds, both ways.
    for n in [31, 32, 33, 64, 200] {
        let deep = format!("{{{}{}}}b", "([{".repeat(n), "}])".repeat(n));
        assert_eq!(after(&deep).as_deref(), Some("b"), "{n}");
        let one_short = format!("{{{}{}}}b", "([{".repeat(n), "}])".repeat(n - 1));
        assert_eq!(after(&one_short), None, "{n}");
    }
}

#[test]
fn what_is_open_at_the_end_is_closed() {
    let toks = tokenize("rgb([1");
    let (whole, first) = closed(&toks).unwrap();
    assert_eq!(first.tok, Tok::Function("rgb"));
    assert_eq!(
        whole[toks.len()..].iter().map(|t| t.tok).collect::<Vec<_>>(),
        [Tok::RBracket, Tok::RParen]
    );
    assert!(closed(&tokenize("rgb(1)] )")).is_none());
    assert!(closed(&[]).is_none());
}
/// The colors of the rules a sheet has once it's read, by their selectors, and the codes of what's wrong with it.
fn read(css: &str) -> (Vec<String>, Vec<&'static str>) {
    let mut diags = Vec::new();
    let mut atoms = crate::style::sheet::Atoms::default();
    let sheet = super::super::parse_sheet(
        css,
        SourceId(0),
        0,
        crate::style::Origin::Author,
        &mut atoms,
        &mut diags,
    );
    let rules = sheet.rules.iter().filter(|r| !r.declarations.is_empty());
    let selector = |span: Span| css[span.start as usize..].split([' ', '{']).next().unwrap().to_owned();
    (
        rules.map(|r| selector(r.span)).collect(),
        diags.iter().map(|d| d.code).collect(),
    )
}

#[test]
fn a_sheet_goes_on_after_a_mistake_where_css_says() {
    let all = |css: &str| {
        let (rules, codes) = read(css);
        (rules.join(" "), codes.join(" "))
    };
    let is = |css: &str, rules: &str, codes: &str| {
        assert_eq!(all(css), (rules.to_owned(), codes.to_owned()), "{css}");
    };
    // A stray `;` or `}` between rules takes the next with it.
    is("a{color:red}; b{color:red} i{color:red}", "a i", "stray-semicolon");
    is("a{color:red}} b{color:red} i{color:red}", "a i", "stray-brace");
    is("a{color:red};", "a", "");
    // A `}` in brackets doesn't close the rule.
    is("a{color:red; width:(}) } b{color:red}", "a b", "invalid-value");
    // What's open where the sheet ends is closed there.
    is("a{color:rgb(255,0,0", "a", "unclosed-block unclosed-bracket");
    // `<!--` and `-->` between rules are nothing.
    is("<!-- a{color:red} --> b{color:red}", "a b", "");
}
