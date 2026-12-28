use super::*;
use crate::dom::{Atoms, Diagnostic, SourceId};
use crate::style::sheet::{Origin, parse_sheet};
use crate::style::values::{Color, ColorValue, FontUnits, LengthCtx};

fn sheet(css: &str) -> (crate::style::StyleSheet, Vec<Diagnostic>) {
    let mut diags = Vec::new();
    let s = parse_sheet(css, SourceId(0), 0, Origin::Author, &mut Atoms::default(), &mut diags);
    (s, diags)
}

fn codes(d: &[Diagnostic]) -> Vec<&'static str> {
    d.iter().map(|d| d.code).collect()
}

fn computed(syntax: &str, text: &str) -> Result<String, Invalid> {
    Syntax::parse(syntax).unwrap().compute(text, None).map(|v| v.to_css())
}

const CTX: LengthCtx = LengthCtx {
    font_size: 10.0,
    line_height: 12.0,
    root_font_size: 20.0,
    root_line_height: 24.0,
    viewport: (1000.0, 500.0),
    container: (1000.0, 500.0),
    units: FontUnits::DEFAULT,
    root_units: FontUnits::DEFAULT,
};

#[test]
fn syntaxes_parse() {
    assert_eq!(Syntax::parse(" * ").unwrap(), Syntax::Universal);
    let s = Syntax::parse("<length> | auto | <color>#").unwrap();
    assert_eq!(s.to_string(), "<length> | auto | <color>#");
    assert_eq!(
        Syntax::parse("<length-percentage>+").unwrap().to_string(),
        "<length-percentage>+"
    );
    assert_eq!(Syntax::parse("<custom-ident>").unwrap().to_string(), "<custom-ident>");
    assert!(Syntax::parse("<length>").unwrap().interpolates());
    assert!(!Syntax::parse("small | big").unwrap().interpolates());
    for bad in [
        "",
        "<length",
        "<lengths>",
        "inherit",
        "<length> |",
        "1px",
        "<transform-list>+",
    ] {
        assert!(
            matches!(Syntax::parse(bad), Err(SyntaxError::Invalid(_))),
            "{bad}: {:?}",
            Syntax::parse(bad)
        );
    }
    for unsupported in ["<image>", "<url>", "<transform-function>", "<transform-list>", "<url>"] {
        assert!(
            matches!(Syntax::parse(unsupported), Err(SyntaxError::Unsupported(_))),
            "{unsupported}"
        );
    }
}

#[test]
fn values_compute_to_canonical_text() {
    assert_eq!(computed("<length>", "1in").unwrap(), "96px");
    assert_eq!(computed("<length>", "calc(10px + 2px)").unwrap(), "12px");
    assert_eq!(
        computed("<string>#", r#"'a "b"' , "c\\d""#).unwrap(),
        r#""a \"b\"", "c\\d""#
    );
    assert!(computed("<string>", "a").is_err());
    assert_eq!(computed("<length>", "2em"), Err(Invalid::Dependent));
    assert_eq!(computed("<length>", "50%"), Err(Invalid::NoMatch));
    assert_eq!(computed("<length-percentage>", "50%").unwrap(), "50%");
    assert_eq!(
        computed("<length-percentage>", "calc(50% + 4px)").unwrap(),
        "calc(4px + 50%)"
    );
    assert_eq!(computed("<percentage>", "12.5%").unwrap(), "12.5%");
    assert_eq!(computed("<number>", "calc(1 / 4)").unwrap(), "0.25");
    assert_eq!(computed("<integer>", "3").unwrap(), "3");
    assert_eq!(computed("<integer>", "3.5"), Err(Invalid::NoMatch));
    assert_eq!(computed("<angle>", "0.5turn").unwrap(), "180deg");
    assert_eq!(computed("<time>", "250ms").unwrap(), "0.25s");
    assert_eq!(computed("<resolution>", "192dpi").unwrap(), "2dppx");
    assert_eq!(computed("<color>", "red").unwrap(), "rgb(255 0 0)");
    assert_eq!(computed("<color>", "#00ff0080").unwrap(), "rgb(0 255 0 / 0.502)");
    assert_eq!(computed("<color>", "currentColor").unwrap(), "currentcolor");
    assert_eq!(computed("<length>+", "1px 2px  3px").unwrap(), "1px 2px 3px");
    assert_eq!(computed("<length>#", "1px,2px").unwrap(), "1px, 2px");
    assert_eq!(computed("<length> | auto", "auto").unwrap(), "auto");
    assert_eq!(computed("small | big", "Big"), Err(Invalid::NoMatch));
    assert_eq!(computed("<custom-ident>", "inherit"), Err(Invalid::NoMatch));
    assert_eq!(computed("*", " a  b ").unwrap(), "a  b");
    let s = Syntax::parse("<length>").unwrap();
    assert_eq!(s.compute("2em", Some(&CTX)).unwrap().to_css(), "20px");
    assert_eq!(s.compute("1rem", Some(&CTX)).unwrap().to_css(), "20px");
    assert_eq!(s.compute("10vw", Some(&CTX)).unwrap().to_css(), "100px");
    // What's written back parses back to the same value.
    for (syntax, text) in [
        ("<color>", "rgb(10 20 30 / 0.25)"),
        ("<angle>", "-1rad"),
        ("<length>", "0.3333px"),
    ] {
        let s = Syntax::parse(syntax).unwrap();
        let v = s.compute(text, None).unwrap();
        assert_eq!(s.compute(&v.to_css(), None).unwrap().to_css(), v.to_css());
    }
}

#[test]
fn values_mix_or_flip() {
    let v = |syntax: &str, text: &str| Syntax::parse(syntax).unwrap().compute(text, None).unwrap();
    let mix = |syntax: &str, a: &str, b: &str, t: f32| v(syntax, a).mix_or_flip(&v(syntax, b), t).to_css();
    assert_eq!(mix("<length>", "0px", "100px", 0.25), "25px");
    assert_eq!(mix("<percentage>", "0%", "100%", 0.5), "50%");
    assert_eq!(mix("<angle>", "0deg", "1turn", 0.5), "180deg");
    assert_eq!(mix("<integer>", "0", "3", 0.5), "2");
    assert_eq!(mix("<number>+", "0 10", "10 20", 0.5), "5 15");
    assert_eq!(
        v("<color>", "black").mix(&v("<color>", "white"), 0.5),
        Some(Value::One(Item::Color(ColorValue::Color(Color::rgba(
            0.5, 0.5, 0.5, 1.0
        )))))
    );
    // A length against a percentage, keywords, and lists of different lengths flip halfway.
    assert_eq!(mix("<length-percentage>", "10px", "50%", 0.4), "10px");
    assert_eq!(mix("<length-percentage>", "10px", "50%", 0.5), "50%");
    assert_eq!(mix("small | big", "small", "big", 0.49), "small");
    assert_eq!(mix("<length>+", "1px", "1px 2px", 0.6), "1px 2px");
    assert!(!v("*", "a").interpolates(&v("*", "b")));
}

#[test]
fn rules_parse_with_their_layer_and_media() {
    let (s, d) = sheet(
        "@property --size { syntax: '<length>'; inherits: false; initial-value: 4px }
         @layer base { @media (min-width: 1px) { @property --any { syntax: '*'; inherits: true } } }",
    );
    assert!(d.is_empty(), "{d:?}");
    assert_eq!(s.properties.len(), 2);
    let size = &s.properties[0].registration;
    assert_eq!(&*size.name, "--size");
    assert!(!size.inherits);
    assert_eq!(size.initial_text.as_deref(), Some("4px"));
    assert!(s.properties[0].layer.is_none() && s.properties[0].media.is_none());
    assert!(s.properties[1].layer.is_some() && s.properties[1].media.is_some());
    assert_eq!(s.properties[1].registration.initial, None);
}

#[test]
fn invalid_rules_are_dropped_and_reported() {
    for (css, code) in [
        (
            "@property size { syntax: '*'; inherits: true }",
            "invalid-property-rule",
        ),
        (
            "@property --a { inherits: true; initial-value: 1px }",
            "invalid-property-rule",
        ),
        (
            "@property --a { syntax: '<length>'; initial-value: 1px }",
            "invalid-property-rule",
        ),
        (
            "@property --a { syntax: '<length>'; inherits: true }",
            "invalid-property-rule",
        ),
        (
            "@property --a { syntax: '<length>'; inherits: maybe; initial-value: 1px }",
            "invalid-property-rule",
        ),
        (
            "@property --a { syntax: '<length>'; inherits: true; initial-value: 2em }",
            "invalid-property-rule",
        ),
        (
            "@property --a { syntax: '<length>'; inherits: true; initial-value: red }",
            "invalid-property-rule",
        ),
        (
            "@property --a { syntax: '<length>'; inherits: true; initial-value: var(--b) }",
            "invalid-property-rule",
        ),
        (
            "@property --a { syntax: <length>; inherits: true; initial-value: 1px }",
            "invalid-property-rule",
        ),
        (
            "@property --a { syntax: '<image>'; inherits: true; initial-value: none }",
            "unsupported-property-syntax",
        ),
        (
            "@property --a { syntax: '<length>'; inherits: true; initial-value: 1px !important }",
            "invalid-property-rule",
        ),
    ] {
        let (s, d) = sheet(css);
        assert!(s.properties.is_empty(), "{css}");
        assert_eq!(codes(&d), [code], "{css}");
        assert!(d[0].help.is_some(), "{css}");
    }
    // An unknown descriptor is reported, and the rule stands.
    let (s, d) = sheet("@property --a { syntax: '*'; inherits: true; color: red }");
    assert_eq!(s.properties.len(), 1);
    assert_eq!(codes(&d), ["invalid-property-descriptor"]);
}

#[test]
fn the_last_rule_in_cascade_order_wins() {
    let mut diags = Vec::new();
    let mut atoms = Atoms::default();
    let css = "@layer a, b;
        @layer b { @property --x { syntax: '<number>'; inherits: true; initial-value: 2 } }
        @layer a { @property --x { syntax: '<number>'; inherits: true; initial-value: 1 } }
        @property --y { syntax: '<number>'; inherits: true; initial-value: 1 }
        @property --y { syntax: '<number>'; inherits: false; initial-value: 3 }
        @media (max-width: 1px) { @property --y { syntax: '*'; inherits: true } }";
    let sheets = [parse_sheet(css, SourceId(0), 0, Origin::Author, &mut atoms, &mut diags)];
    assert!(diags.is_empty(), "{diags:?}");
    let index = crate::style::RuleIndex::new(&sheets, (800.0, 600.0));
    let r = index.registry();
    assert_eq!(r.get("--x").unwrap().initial_text.as_deref(), Some("2"));
    assert_eq!(r.get("--y").unwrap().initial_text.as_deref(), Some("3"));
    assert!(!r.get("--y").unwrap().inherits);
    // A host's registration wins over the sheets'.
    let mut index = index;
    let host = Registration::new("--y", "<length>", true, Some("1px")).unwrap();
    index.set_registered(&sheets, Arc::from([Arc::new(host)]));
    assert_eq!(
        index.registry().get("--y").unwrap().initial_text.as_deref(),
        Some("1px")
    );
    assert!(Registration::new("y", "*", true, None).is_err());
    assert!(Registration::new("--y", "<length>", true, Some("1em")).is_err());
    assert!(Registration::new("--y", "<length>", true, None).is_err());
}
