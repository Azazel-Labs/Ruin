use super::*;
use crate::dom::{Atoms, Diagnostic, SourceId};
use crate::style::{Origin, parse_sheet};

fn sheet(css: &str) -> (StyleSheet, Vec<Diagnostic>) {
    let mut diags = Vec::new();
    let sheet = parse_sheet(css, SourceId(0), 0, Origin::Author, &mut Atoms::default(), &mut diags);
    (sheet, diags)
}

/// The rules in force in a document of these sheets.
fn in_force(css: &[&str]) -> Arc<FontRules> {
    let sheets: Vec<StyleSheet> = css.iter().map(|c| sheet(c).0).collect();
    let media = Matches::new(&sheets, Default::default());
    FontRules::for_sheets(&sheets, &media, &LayerOrder::new(&sheets, &media))
}

#[test]
fn palette_rules_keep_the_last_valid_value_of_each_descriptor() {
    let (s, diags) = sheet(
        "@font-palette-values --C {
            font-family: foo; font-family: bar, 'Foo Bar', big blue;
            base-palette: 1; base-palette: 'baz'; base-palette: 2; base-palette: -1; base-palette: 1 2;
            override-colors: 'a' #123; override-colors: 3 #112233, 4 rgb(68, 85, 102); override-colors: 0;
        }",
    );
    let [r] = &s.font_values.palettes[..] else {
        panic!("{s:?}")
    };
    assert_eq!(&*r.name, "--C");
    assert_eq!(
        r.families.iter().map(|f| &**f).collect::<Vec<_>>(),
        ["bar", "Foo Bar", "big blue"]
    );
    assert_eq!(r.base, BasePalette::Index(2));
    assert_eq!(
        r.colors,
        [(3, Color::from_hex(0x112233)), (4, Color::from_hex(0x445566))]
    );
    assert_eq!(diags.len(), 5, "{diags:#?}");
    assert!(diags.iter().all(|d| d.code == "invalid-font-palette-values"));
}

#[test]
fn what_a_palette_rule_does_not_take_is_reported() {
    for prelude in ["", "A", "--A --B"] {
        let (s, diags) = sheet(&format!("@font-palette-values {prelude} {{ font-family: a }}"));
        assert!(s.font_values.palettes.is_empty(), "{prelude}");
        assert_eq!(diags.len(), 1, "{prelude}");
    }
    for bad in [
        "font: 12px a",
        "font-family: a, serif",
        "font-family: 1",
        "base-palette: ident",
        "base-palette:",
        "base-palette: initial",
        "override-colors: ident #123",
        "override-colors: 0 'red'",
        "override-colors: 0 #123, 1",
        "override-colors: 0 #123 1",
        "override-colors: -1 #123",
        "override-colors: 0 canvas",
        "override-colors: 0 currentcolor",
        "override-colors: 0 light-dark(white, black)",
        "override-colors: 0 color-mix(in lch, red, currentcolor)",
    ] {
        let (s, diags) = sheet(&format!("@font-palette-values --A {{ font-family: a; {bad} }}"));
        let [r] = &s.font_values.palettes[..] else {
            panic!("{bad}")
        };
        assert_eq!(r.families, [Arc::from("a")], "{bad}");
        assert_eq!((r.base, r.colors.len()), (BasePalette::Index(0), 0), "{bad}");
        assert_eq!(diags.len(), 1, "{bad}: {diags:?}");
    }
    // One for no font is likely a mistake.
    assert_eq!(sheet("@font-palette-values --A { base-palette: dark }").1.len(), 1);
    // An empty name is a name.
    let (s, diags) = sheet("@font-palette-values -- { font-family: '' }");
    assert_eq!((&*s.font_values.palettes[0].name, diags.len()), ("--", 0));
}

#[test]
fn feature_value_rules_read_what_is_valid_around_what_is_not() {
    let (s, diags) = sheet(
        "@font-feature-values Fira, 'Fira Two' {
            @styleset { round: 3 14; bad: 1.5; b\\61d: -1; Round: 2 }
            @bongo { a: 1 }
            @character-variant { g: 5; g2: 5 2; g3: 1 2 3 }
            junk;
            @swash { big: 1 2; small: 0; }
            @ornaments; @annotation { boxed: 4 }
            @stylistic { alt: 2 ",
    );
    let [r] = &s.font_values.features[..] else {
        panic!("{s:?}")
    };
    assert_eq!(r.families, [Arc::from("Fira"), Arc::from("Fira Two")]);
    let read: Vec<_> = r.values.iter().map(|v| (v.kind, &*v.name, &v.numbers[..])).collect();
    use Alternate::*;
    assert_eq!(
        read,
        [
            (Styleset, "round", &[3, 14][..]),
            (Styleset, "Round", &[2]),
            (CharacterVariant, "g", &[5]),
            (CharacterVariant, "g2", &[5, 2]),
            (Swash, "small", &[0]),
            (Annotation, "boxed", &[4]),
            (Stylistic, "alt", &[2]),
        ]
    );
    assert_eq!(diags.len(), 7, "{diags:#?}");
    for bad in ["", "bongo, sans-serif", "bongo,, super", "bongo,*", "'super' bongo"] {
        let (s, diags) = sheet(&format!(
            "@font-feature-values {bad} {{ @styleset {{ a: 1 }} }} p {{ color: red }}"
        ));
        assert!(s.font_values.features.is_empty(), "{bad}");
        assert_eq!((s.rules.len(), diags.len()), (1, 1), "{bad}");
    }
}

#[test]
fn a_name_means_what_the_strongest_rule_that_has_it_says() {
    let rules = in_force(&[
        "@layer one, two, three;
         @layer three { @font-feature-values Fwf { @styleset { foo: 1; bar: 1 } } }
         @layer one { @font-feature-values fwf { @styleset { foo: 2; bar: 2; baz: 2 } } }
         @layer two { @font-feature-values fwf { @styleset { baz: 3 } } }",
        "@font-feature-values other { @styleset { foo: 9 } @swash { foo: 8 } }
         @media (min-width: 1px) { @font-feature-values fwf { @styleset { foo: 7 } } }",
    ]);
    let of = |kind, name: &str, family: &str| {
        let names = [(kind, Arc::from(name))];
        rules.numbers(&names, family).first().map(|(_, n)| n.to_vec())
    };
    assert_eq!(of(Alternate::Styleset, "foo", "FWF"), Some(vec![1]));
    assert_eq!(of(Alternate::Styleset, "baz", "fwf"), Some(vec![3]));
    assert_eq!(of(Alternate::Styleset, "Foo", "fwf"), None);
    assert_eq!(of(Alternate::Swash, "foo", "fwf"), None);
    assert_eq!(of(Alternate::Swash, "foo", "other"), Some(vec![8]));

    let rules = in_force(&["@font-palette-values --a { font-family: X; base-palette: 1 }
        @font-palette-values --a { font-family: Y; base-palette: 2 }
        @font-palette-values --a { font-family: x; override-colors: 0 red }"]);
    let base = |family| rules.palette("--a", family).map(|r| (r.base, r.colors.len()));
    // The later takes the place of the whole of the one before.
    assert_eq!(base("X"), Some((BasePalette::Index(0), 1)));
    assert_eq!(base("y"), Some((BasePalette::Index(2), 0)));
    assert_eq!(base("z"), None);
}

#[test]
fn names_stand_for_opentype_features() {
    let rules = in_force(&["@font-feature-values F {
        @stylistic { a: 2 } @styleset { a: 1 20 21 0; b: 7 } @character-variant { a: 5; b: 99 3; c: 100; d: 0 }
        @swash { a: 3 } @ornaments { a: 0 } @annotation { a: 4 } }"]);
    let of = |names: &[(Alternate, &str)]| {
        let details = FontDetails {
            alternates: Some(names.iter().map(|&(k, n)| (k, n.into())).collect()),
            rules: Some(rules.clone()),
            ..FontDetails::default()
        };
        details.alternate_features("f")
    };
    use Alternate::*;
    assert_eq!(of(&[(Stylistic, "a"), (Stylistic, "b")]), [(*b"salt", 2)]);
    let sets = of(&[(Styleset, "a"), (Styleset, "b")]);
    assert_eq!(sets, [(*b"ss01", 1), (*b"ss20", 1), (*b"ss07", 1)]);
    let variants = of(&["a", "b", "c", "d"].map(|n| (CharacterVariant, n)));
    assert_eq!(variants, [(*b"cv05", 1), (*b"cv99", 3)]);
    assert_eq!(of(&[(Swash, "a")]), [(*b"swsh", 3), (*b"cswh", 3)]);
    assert_eq!(
        of(&[(Ornaments, "a"), (Annotation, "a")]),
        [(*b"ornm", 0), (*b"nalt", 4)]
    );
    // One that's there twice counts where it's last, as the later of two settings does.
    let rules = in_force(&["@font-feature-values F { @character-variant { a: 5 1; b: 5 2 } @styleset { c: 3 3 3 } }"]);
    let names = [CharacterVariant, CharacterVariant, CharacterVariant, Styleset].into_iter();
    let details = FontDetails {
        alternates: Some(names.zip(["a", "b", "a", "c"].map(Arc::from)).collect()),
        rules: Some(rules),
        ..FontDetails::default()
    };
    assert_eq!(
        details.alternate_features("f"),
        [(*b"cv05", 2), (*b"cv05", 1), (*b"ss03", 1)]
    );
}

#[test]
fn any_number_of_names_and_numbers_are_gone_over_once() {
    const MANY: usize = 100_000;
    let details = |names: Vec<(Alternate, Arc<str>)>, css: &str| FontDetails {
        alternates: Some(names.into_iter().collect()),
        rules: Some(in_force(&[css])),
        ..FontDetails::default()
    };
    let numbers: String = (0..MANY).map(|i| format!(" {}", i % 30)).collect();
    let one = details(
        vec![(Alternate::Styleset, "a".into()); MANY],
        &format!("@font-feature-values F {{ @styleset {{ a:{numbers} }} }}"),
    );
    assert_eq!(one.alternate_features("f").len(), 20);
    let named = |i: usize| format!("n{i}");
    let values: String = (0..MANY).map(|i| format!("{}: {};", named(i), 1 + i % 99)).collect();
    let many = details(
        (0..MANY)
            .map(|i| (Alternate::CharacterVariant, named(i).into()))
            .collect(),
        &format!("@font-feature-values F {{ @character-variant {{ {values} }} }}"),
    );
    let began = std::time::Instant::now();
    assert_eq!(many.alternate_features("f").len(), MANY);
    // Each name against each value would be ten thousand million steps.
    assert!(began.elapsed().as_secs() < 20);
}
