use super::*;
use crate::style::{
    computed::Display,
    props::{Decl, parse},
    token::tokenize,
};
#[test]
fn list_display_types_and_marker_longhands_parse_strictly() {
    for (value, want) in [
        ("list-item", Display::ListItem),
        ("block flow list-item", Display::ListItem),
        ("list-item flow-root", Display::ListItemFlowRoot),
        ("inline list-item", Display::InlineListItem),
        ("flow-root inline list-item", Display::InlineListItemFlowRoot),
    ] {
        assert_eq!(parse("display", &tokenize(value)).unwrap(), [Decl::Display(want)]);
    }
    for value in [
        "list-item list-item",
        "list-item flex",
        "inline block list-item",
        "none list-item",
        "list-item flow flow-root",
    ] {
        assert!(parse("display", &tokenize(value)).is_err(), "{value}");
    }
    assert_eq!(
        parse("list-style-type", &tokenize("'Part '")).unwrap(),
        [Decl::ListStyleType(Type::String("Part ".into()))]
    );
    assert_eq!(
        parse("list-style-type", &tokenize("upper-latin")).unwrap(),
        [Decl::ListStyleType(Type::Counter(Style::Named("upper-latin".into())))]
    );
    assert_eq!(
        parse("list-style-position", &tokenize("inside")).unwrap(),
        [Decl::ListStylePosition(Position::Inside)]
    );
    for value in ["symbols()", "default", "decimal inside"] {
        assert!(parse("list-style-type", &tokenize(value)).is_err());
    }
}
#[test]
fn marker_uses_only_the_double_colon_selector() {
    let mut atoms = crate::dom::Atoms::default();
    let mut diagnostics = Vec::new();
    let sheet = crate::style::parse_sheet(
        "li::marker{color:red}li:marker{color:blue}",
        crate::dom::SourceId(0),
        0,
        crate::style::Origin::Author,
        &mut atoms,
        &mut diagnostics,
    );
    assert_eq!(sheet.rules.len(), 1);
    assert_eq!(
        sheet.rules[0].selectors[0].element,
        crate::style::selector::PseudoElement::Marker
    );
    assert_eq!(diagnostics.len(), 1);
}

#[test]
fn shorthand_disambiguates_none_and_resets_omitted_longhands() {
    use crate::style::values::BgImage;
    for (value, ty, position, url) in [
        ("none", Style::None, Position::Outside, None),
        ("none none", Style::None, Position::Outside, None),
        ("inside", Style::Disc, Position::Inside, None),
        ("none decimal", Style::Named("decimal".into()), Position::Outside, None),
        ("url(a.png) none", Style::None, Position::Outside, Some("a.png")),
        (
            "inside url(a.png) decimal",
            Style::Named("decimal".into()),
            Position::Inside,
            Some("a.png"),
        ),
        ("url(a.png)", Style::Disc, Position::Outside, Some("a.png")),
    ] {
        assert_eq!(
            parse("list-style", &tokenize(value)).unwrap(),
            [
                Decl::ListStyleType(Type::Counter(ty)),
                Decl::ListStylePosition(position),
                Decl::ListStyleImage(url.map(|u| Box::new(BgImage::Url(u.into()))))
            ],
            "{value}"
        );
    }
    for value in [
        "",
        "none none none",
        "none none decimal",
        "none url(a) decimal",
        "inside outside",
        "url(a) url(b)",
        "decimal disc",
        "url('')",
        "decimal,inside",
    ] {
        assert!(parse("list-style", &tokenize(value)).is_err(), "{value}");
    }
    assert!(parse("list-style", &tokenize("inside linear-gradient(red, blue) 'Go '")).is_ok());
    assert_eq!(parse("list-style", &tokenize("inherit")).unwrap().len(), 3);
}

#[test]
fn nested_marker_selectors_have_two_pseudo_types_and_reject_other_chains() {
    let mut atoms = crate::dom::Atoms::default();
    for (text, want) in [
        (
            "li::before::marker",
            crate::style::selector::PseudoElement::BeforeMarker,
        ),
        ("li::after::marker", crate::style::selector::PseudoElement::AfterMarker),
    ] {
        let selectors = crate::style::selector::parse_list(&tokenize(text), &mut atoms);
        assert!(selectors.is_ok(), "{text}: {selectors:?}");
        let selectors = selectors.unwrap();
        assert_eq!(selectors[0].element, want);
        assert_eq!(selectors[0].specificity, 3);
    }
    for text in [
        "li::marker::marker",
        "li::before::after",
        "li::before::marker:hover",
        "li::before :marker",
    ] {
        assert!(
            crate::style::selector::parse_list(&tokenize(text), &mut atoms).is_err(),
            "{text}"
        );
    }
}
