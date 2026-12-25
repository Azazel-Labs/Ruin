use super::*;
use crate::style::props;

fn control(name: &str, value: &str) -> FontControl {
    match parse_str(name, value)
        .unwrap_or_else(|e| panic!("{name}: {value}: {e:?}"))
        .remove(0)
    {
        Decl::FontControl(c) => c,
        d => panic!("{d:?}"),
    }
}

#[test]
fn axes_are_tags_with_numbers_the_last_of_each_winning() {
    let v = |s| control("font-variation-settings", s);
    assert_eq!(v("normal"), FontControl::Variations(None));
    assert_eq!(
        v("'wght' 350.5, \"GRAD\" -50, 'wght' calc(2 * 100)"),
        FontControl::Variations(Some([(*b"GRAD", -50.0), (*b"wght", 200.0)].into()))
    );
    for bad in [
        "",
        "'wght'",
        "'wgh' 1",
        "'weight' 1",
        "wght 400",
        "'wght' 400,",
        "'wght' 40%",
        "'wght' on",
    ] {
        assert!(parse_str("font-variation-settings", bad).is_err(), "{bad}");
    }
}

#[test]
fn widths_are_keywords_or_percentages_under_either_name() {
    for (value, percent) in [
        ("normal", 100.0),
        ("Ultra-Condensed", 50.0),
        ("semi-expanded", 112.5),
        ("80%", 80.0),
        ("0%", 0.0),
        ("calc(50% + 25%)", 75.0),
    ] {
        for name in ["font-width", "font-stretch"] {
            assert_eq!(control(name, value), FontControl::Width(percent), "{name}: {value}");
            assert_eq!(parse_str(name, value).unwrap()[0].longhand_name(), "font-width");
        }
    }
    for bad in ["-1%", "80", "80px", "wide", "normal 80%"] {
        assert!(parse_str("font-stretch", bad).is_err(), "{bad}");
    }
}

#[test]
fn oblique_takes_an_angle() {
    let style = |s| parse_str("font-style", s).map(|d| d[0].clone());
    assert_eq!(style("oblique"), Ok(Decl::FontStyle(FontStyle::Oblique(14))));
    assert_eq!(style("oblique -0.02turn"), Ok(Decl::FontStyle(FontStyle::Oblique(-7))));
    assert!(style("oblique 91deg").is_err() && style("italic 10deg").is_err());
    assert!(FontStyle::Italic.leans() && FontStyle::Oblique(5).leans());
    assert!(!FontStyle::Oblique(0).leans() && !FontStyle::Normal.leans());
    let font = parse_str("font", "oblique 10deg bold 12px serif").unwrap();
    assert_eq!(font[0], Decl::FontStyle(FontStyle::Oblique(10)));
    let font = parse_str("font", "oblique 12px serif").unwrap();
    assert_eq!(font[0], Decl::FontStyle(FontStyle::Oblique(14)));
}

#[test]
fn synthesis_names_what_may_be_made_up() {
    let kinds = |s: &str| {
        let [
            Decl::FontControl(FontControl::SynthesisWeight(weight)),
            Decl::FontControl(FontControl::SynthesisStyle(style)),
            Decl::FontControl(FontControl::SynthesisSmallCaps(caps)),
        ] = parse_str("font-synthesis", s).unwrap()[..]
        else {
            panic!("{s}")
        };
        (weight, style == SynthesisStyle::Auto, caps)
    };
    assert_eq!(kinds("none"), (false, false, false));
    assert_eq!(kinds("small-caps weight"), (true, false, true));
    assert_eq!(kinds("style position"), (false, true, false));
    for bad in ["", "auto", "weight weight", "none weight"] {
        assert!(parse_str("font-synthesis", bad).is_err(), "{bad}");
    }
    assert_eq!(
        control("font-synthesis-style", "oblique-only"),
        FontControl::SynthesisStyle(SynthesisStyle::ObliqueOnly)
    );
    assert_eq!(
        control("font-synthesis-weight", "none"),
        FontControl::SynthesisWeight(false)
    );
    assert_eq!(parse_str("font-synthesis", "unset").unwrap().len(), 3);
}

#[test]
fn sizes_are_adjusted_to_a_metric() {
    let v = |s| control("font-size-adjust", s);
    assert_eq!(v("none"), FontControl::SizeAdjust(FontSizeAdjust::None));
    assert_eq!(
        v("0.5"),
        FontControl::SizeAdjust(FontSizeAdjust::To(FontMetric::ExHeight, 0.5))
    );
    assert_eq!(
        v("cap-height .7"),
        FontControl::SizeAdjust(FontSizeAdjust::To(FontMetric::CapHeight, 0.7))
    );
    assert_eq!(
        v("ch-width from-font"),
        FontControl::SizeAdjust(FontSizeAdjust::FromFont(FontMetric::ChWidth))
    );
    for bad in ["-1", "cap-height", "0.5 ex-height", "auto", "none 1"] {
        assert!(parse_str("font-size-adjust", bad).is_err(), "{bad}");
    }
}

#[test]
fn palettes_are_the_fonts_or_a_rules() {
    let v = |s| control("font-palette", s);
    assert_eq!(v("light"), FontControl::Palette(FontPalette::Light));
    assert_eq!(
        v("--Mine"),
        FontControl::Palette(FontPalette::Named("--Mine".into(), Arc::from([])))
    );
    assert!(parse_str("font-palette", "mine").is_err());
    assert!(matches!(
        parse_str("font-palette", "palette-mix(in lch, light, dark)"),
        Err(DeclError::UnsupportedValue { .. })
    ));
}

/// `font` resets what it doesn't set but synthesis, and takes a width by its keyword alone.
#[test]
fn the_font_shorthand_sets_the_width_and_resets_the_controls() {
    let font = parse_str("font", "condensed bold 12px serif").unwrap();
    for c in [
        FontControl::Width(75.0),
        FontControl::Variations(None),
        FontControl::OpticalSizing(true),
        FontControl::SizeAdjust(FontSizeAdjust::None),
        FontControl::Palette(FontPalette::Normal),
    ] {
        assert!(font.contains(&Decl::FontControl(c.clone())), "{c:?}");
    }
    assert!(!font.contains(&Decl::FontControl(FontControl::SynthesisWeight(true))));
    assert!(parse_str("font", "80% 12px serif").is_err());
    assert!(parse_str("font", "condensed expanded 12px serif").is_err());
}

/// A style that has them all initial has no group of them, however it came by them.
#[test]
fn controls_are_kept_only_where_theyre_set() {
    let parent = {
        let mut s = ComputedStyle::initial();
        control("font-width", "75%").apply(&mut s);
        control("font-variation-settings", "'GRAD' 1").apply(&mut s);
        s
    };
    assert_eq!(parent.font_controls().width, 75.0);
    let mut child = ComputedStyle::inherit(&parent);
    assert_eq!(child.font_controls(), parent.font_controls());
    assert!(props::font_controls::copy(
        "font-stretch",
        &mut child,
        &ComputedStyle::initial()
    ));
    assert_eq!(child.font_controls().width, 100.0);
    assert!(child.font_controls().variations.is_some());
    control("font-variation-settings", "normal").apply(&mut child);
    assert!(child.font_control.is_none());
}

#[test]
fn font_language_override_takes_a_language_systems_tag() {
    let v = |s| control("font-language-override", s);
    assert_eq!(v("normal"), FontControl::LanguageOverride(None));
    assert_eq!(v("'SRB'"), FontControl::LanguageOverride(Some(*b"SRB ")));
    assert_eq!(v("\"IPPH\""), FontControl::LanguageOverride(Some(*b"IPPH")));
    for bad in ["SRB", "''", "'  '", "'SERBIAN'", "'\u{440}'", "'SRB' 'TRK'"] {
        assert!(parse_str("font-language-override", bad).is_err(), "{bad}");
    }
}
