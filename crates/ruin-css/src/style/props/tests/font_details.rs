use super::*;
use crate::style::computed::{AdjustMetric, FontSizeAdjust, StyleSynthesis};

fn one(name: &str, value: &str) -> FontDetailDecl {
    match &parse_str(name, value).unwrap()[..] {
        [Decl::FontDetail(d)] => d.clone(),
        other => panic!("{name}: {value}: {other:?}"),
    }
}

#[test]
fn widths_are_keywords_or_percentages() {
    for (value, width) in [
        ("normal", 100.0),
        ("ultra-condensed", 50.0),
        ("Extra-Condensed", 62.5),
        ("semi-expanded", 112.5),
        ("ultra-expanded", 200.0),
        ("80%", 80.0),
        ("0%", 0.0),
        ("calc(50% + 25%)", 75.0),
    ] {
        assert_eq!(one("font-width", value), FontDetailDecl::Width(width), "{value}");
        // By the name it had before too.
        assert_eq!(one("font-stretch", value), FontDetailDecl::Width(width), "{value}");
    }
    for value in ["-1%", "80", "80px", "wide", "50% 100%", "auto", ""] {
        assert!(parse_str("font-width", value).is_err(), "{value}");
    }
}

#[test]
fn axes_are_kept_by_tag_and_the_last_of_one_given_twice_wins() {
    let axes = |v: &str| match one("font-variation-settings", v) {
        FontDetailDecl::Variations(a) => a.to_vec(),
        other => panic!("{other:?}"),
    };
    assert_eq!(axes("normal"), []);
    assert_eq!(
        axes("'wght' 650, \"GRAD\" -20.5"),
        [(*b"GRAD", -20.5), (*b"wght", 650.0)]
    );
    assert_eq!(
        axes("'wght' 1, 'slnt' calc(2 * -5), 'wght' 2"),
        [(*b"slnt", -10.0), (*b"wght", 2.0)]
    );
    for value in [
        "'wgh' 1",
        "'wght'",
        "wght 1",
        "'wght' 1px",
        "'wght' 1,",
        "'wght' on",
        "'wgh\u{e9}' 1",
    ] {
        assert!(parse_str("font-variation-settings", value).is_err(), "{value}");
    }
}

#[test]
fn a_size_is_adjusted_by_a_measure_and_a_number_or_the_font_s_own() {
    let of = |metric, value| FontDetailDecl::SizeAdjust(Some(FontSizeAdjust { metric, value }));
    assert_eq!(one("font-size-adjust", "none"), FontDetailDecl::SizeAdjust(None));
    for (value, metric, number) in [
        ("0.5", AdjustMetric::ExHeight, Some(0.5)),
        ("0", AdjustMetric::ExHeight, Some(0.0)),
        ("ex-height 0.5", AdjustMetric::ExHeight, Some(0.5)),
        ("CAP-HEIGHT 0.8", AdjustMetric::CapHeight, Some(0.8)),
        ("ch-width from-font", AdjustMetric::ChWidth, None),
        ("ic-width calc(1 / 2)", AdjustMetric::IcWidth, Some(0.5)),
        ("ic-height calc(-0.5)", AdjustMetric::IcHeight, Some(0.0)),
        ("from-font", AdjustMetric::ExHeight, None),
    ] {
        assert_eq!(one("font-size-adjust", value), of(metric, number), "{value}");
    }
    for value in [
        "",
        "-0.5",
        "0.5 cap-height",
        "ex-height",
        "ex-height none",
        "10px",
        "50%",
        "0.5 0.5",
        "auto",
    ] {
        assert!(parse_str("font-size-adjust", value).is_err(), "{value}");
    }
}

#[test]
fn synthesis_sets_each_of_its_longhands() {
    let four = |v: &str| {
        let decls = parse_str("font-synthesis", v).unwrap();
        let mut s = ComputedStyle::initial();
        for d in &decls {
            let Decl::FontDetail(d) = d else { panic!("{d:?}") };
            d.apply(&mut s);
        }
        let f = s.font_details().synthesis;
        [f.weight, f.style == StyleSynthesis::Auto, f.small_caps, f.position]
    };
    assert_eq!(four("none"), [false; 4]);
    assert_eq!(four("style"), [false, true, false, false]);
    assert_eq!(four("position weight small-caps style"), [true; 4]);
    for value in ["", "weight weight", "none weight", "auto", "bold"] {
        assert!(parse_str("font-synthesis", value).is_err(), "{value}");
    }
    assert_eq!(
        one("font-synthesis-weight", "none"),
        FontDetailDecl::SynthesisWeight(false)
    );
    assert_eq!(
        one("font-synthesis-style", "auto"),
        FontDetailDecl::SynthesisStyle(StyleSynthesis::Auto)
    );
    assert_eq!(
        one("font-synthesis-style", "oblique-only"),
        FontDetailDecl::SynthesisStyle(StyleSynthesis::ObliqueOnly)
    );
    let both = parse_str("font-synthesis", "oblique-only weight").unwrap();
    assert!(both.contains(&Decl::FontDetail(FontDetailDecl::SynthesisStyle(
        StyleSynthesis::ObliqueOnly
    ))));
    assert!(both.contains(&Decl::FontDetail(FontDetailDecl::SynthesisWeight(true))));
    assert!(parse_str("font-synthesis", "oblique-only style").is_err());
    assert_eq!(one("font-optical-sizing", "none"), FontDetailDecl::OpticalSizing(false));
}

#[test]
fn the_font_shorthand_takes_a_width_and_resets_the_axes() {
    let of = |v: &str| {
        let mut s = ComputedStyle::initial();
        s.set_font_details(|d| {
            d.variations = Arc::from([(*b"wght", 1.0)]);
            d.optical_sizing = false;
            d.size_adjust = Some(FontSizeAdjust {
                metric: AdjustMetric::ExHeight,
                value: Some(0.5),
            });
            d.synthesis.weight = false;
        });
        for d in parse_str("font", v).unwrap() {
            if let Decl::FontDetail(d) = d {
                d.apply(&mut s);
            }
        }
        s.font_details().clone()
    };
    let d = of("italic condensed 700 12px/1 serif");
    assert_eq!((d.width, d.optical_sizing, d.variations.len()), (75.0, true, 0));
    assert_eq!(d.size_adjust, None);
    // `font` leaves what may be synthesized as it is.
    assert!(!d.synthesis.weight);
    assert_eq!(of("12px serif").width, 100.0);
    assert!(parse_str("font", "condensed expanded 12px serif").is_err());
    assert!(parse_str("font", "75% 12px serif").is_err());
}
