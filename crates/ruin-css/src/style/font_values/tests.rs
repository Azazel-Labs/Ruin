use super::*;
use crate::dom::Atoms;
use crate::style::sheet::{Origin, parse_sheet};

fn sheet(css: &str) -> (StyleSheet, Vec<Diagnostic>) {
    let mut diags = Vec::new();
    let sheet = parse_sheet(css, SourceId(0), 0, Origin::Author, &mut Atoms::default(), &mut diags);
    (sheet, diags)
}

fn names(list: &[&str]) -> Arc<[Arc<str>]> {
    list.iter().map(|n| Arc::from(*n)).collect()
}

#[test]
fn a_palette_rule_names_families_a_base_and_colors() {
    let (s, diags) = sheet(
        "@font-palette-values --Mine { font-family: \"One Font\", Two Words; base-palette: dark;
           override-colors: 3 #0080ff, 0 rgb(255 0 0 / 50%), 3 white; }
         @font-palette-values --b { font-family: One; base-palette: 2 }",
    );
    assert!(diags.is_empty(), "{diags:?}");
    let [a, b] = &s.font_palettes[..] else { panic!() };
    assert_eq!(&*a.name, "--Mine", "names keep their case");
    assert_eq!(a.values.families, names(&["One Font", "Two Words"]));
    assert_eq!(a.values.base, PaletteBase::Dark);
    assert_eq!(*a.values.colors, [(0, [255, 0, 0, 128]), (3, [255; 4])]);
    assert_eq!(b.values.base, PaletteBase::Index(2));
    assert!(b.values.colors.is_empty());
}

#[test]
fn what_a_palette_rule_gets_wrong_is_said() {
    for (css, code, kept) in [
        (
            "@font-palette-values mine { font-family: A }",
            "invalid-font-palette-values",
            false,
        ),
        (
            "@font-palette-values --a { base-palette: 1 }",
            "invalid-font-palette-values",
            false,
        ),
        (
            "@font-palette-values --a { font-family: serif }",
            "invalid-font-descriptor",
            false,
        ),
        (
            "@font-palette-values --a { font-family: A; base-palette: -1 }",
            "invalid-font-descriptor",
            true,
        ),
        (
            "@font-palette-values --a { font-family: A; override-colors: 0 currentColor }",
            "invalid-font-descriptor",
            true,
        ),
        (
            "@font-palette-values --a { font-family: A; override-colors: red }",
            "invalid-font-descriptor",
            true,
        ),
        (
            "@font-palette-values --a { font-family: A; colors: 0 red }",
            "invalid-font-descriptor",
            true,
        ),
        (
            "@font-palette-values --a { font-family: A; @styleset { a: 1 } }",
            "unsupported-at-rule",
            true,
        ),
    ] {
        let (s, diags) = sheet(css);
        assert_eq!(diags[0].code, code, "{css}: {diags:?}");
        assert_eq!(s.font_palettes.len() == 1, kept, "{css}");
    }
}

#[test]
fn a_feature_rule_names_the_forms_of_a_familys_letters() {
    let (s, diags) = sheet(
        "@font-feature-values Font One, \"B\" {
           @styleset { nice: 12; two-sets: 1 3 }
           @character-variant { alpha: 1 2; beta: 7; }
           @SWASH { flowing: 1 }
         }
         p { color: red }",
    );
    assert!(diags.is_empty(), "{diags:?}");
    assert_eq!(s.rules.len(), 1, "what's after it is read");
    let [rule] = &s.font_features[..] else { panic!() };
    let got: Vec<_> = rule
        .values
        .iter()
        .map(|v| (v.kind, &*v.name, v.numbers.to_vec()))
        .collect();
    assert_eq!(
        got,
        [
            (AlternateKind::Styleset, "nice", vec![12]),
            (AlternateKind::Styleset, "two-sets", vec![1, 3]),
            (AlternateKind::CharacterVariant, "alpha", vec![1, 2]),
            (AlternateKind::CharacterVariant, "beta", vec![7]),
            (AlternateKind::Swash, "flowing", vec![1]),
        ]
    );
    assert_eq!(rule.values[0].families, names(&["Font One", "B"]));
}

#[test]
fn what_a_feature_rule_gets_wrong_is_said_and_the_rest_kept() {
    for (css, code, kept) in [
        (
            "@font-feature-values { @swash { a: 1 } }",
            "invalid-font-feature-values",
            None,
        ),
        (
            "@font-feature-values A { @swash { a: 1 2; b: 2 } }",
            "invalid-font-descriptor",
            Some(1),
        ),
        (
            "@font-feature-values A { @swash { a: -1; b: 2 } }",
            "invalid-font-descriptor",
            Some(1),
        ),
        (
            "@font-feature-values A { @character-variant { a: 1 2 3 } }",
            "invalid-font-descriptor",
            Some(0),
        ),
        (
            "@font-feature-values A { @fancy { a: 1 } @swash { b: 2 } }",
            "unsupported-at-rule",
            Some(1),
        ),
        (
            "@font-feature-values A { nice: 1; @swash { b: 2 } }",
            "invalid-font-descriptor",
            Some(1),
        ),
        (
            "@font-feature-values A { @swash { b 2 } }",
            "invalid-font-descriptor",
            Some(0),
        ),
    ] {
        let (s, diags) = sheet(css);
        assert_eq!(diags.len(), 1, "{css}: {diags:?}");
        assert_eq!(diags[0].code, code, "{css}: {diags:?}");
        assert_eq!(s.font_features.first().map(|r| r.values.len()), kept, "{css}");
    }
}

#[test]
fn each_kind_of_form_is_its_own_features() {
    use AlternateKind as K;
    for (kind, numbers, expected) in [
        (K::Stylistic, &[2][..], &[(*b"salt", 2)][..]),
        (K::Styleset, &[1, 20, 0, 100], &[(*b"ss01", 1), (*b"ss20", 1)]),
        (K::CharacterVariant, &[7], &[(*b"cv07", 1)]),
        (K::CharacterVariant, &[99, 3], &[(*b"cv99", 3)]),
        (K::Swash, &[1], &[(*b"swsh", 1), (*b"cswh", 1)]),
        (K::Ornaments, &[4], &[(*b"ornm", 4)]),
        (K::Annotation, &[0], &[(*b"nalt", 0)]),
    ] {
        let mut got = Vec::new();
        kind.features(numbers, |tag, v| got.push((tag, v)));
        assert_eq!(got, expected, "{kind:?} {numbers:?}");
    }
}
