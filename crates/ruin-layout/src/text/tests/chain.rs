//! What text falls back to, and how big and how tall its fonts are drawn.

use super::super::tuned::Wanted;
use super::tuned::{ruled, style};
use super::*;
use crate::style::computed::{AdjustMetric, FontSizeAdjust, FontStyle};

fn families(names: &[&str]) -> Vec<Arc<str>> {
    names.iter().map(|&n| Arc::from(n)).collect()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3 * a.abs().max(b.abs()).max(1.0)
}

/// `text` in `font`, on one line at 10px.
fn lay(e: &mut TextEngine, text: &str, font: FontId) -> Paragraph {
    let mut runs = run(e, text, 10.0);
    runs[0].font = font;
    e.layout(text, &runs, &unwrapped())
}

/// The face each glyph of `text` is drawn in, and the weight.
fn drawn_in(e: &mut TextEngine, text: &str, font: FontId) -> Vec<(usize, u16)> {
    let p = lay(e, text, font);
    assert!(p.glyphs.iter().all(|g| g.glyph != 0));
    p.glyphs.iter().map(|g| e.instance_of[g.font.0 as usize]).collect()
}

fn adjusted(metric: AdjustMetric, value: f32) -> FontDetails {
    FontDetails {
        size_adjust: Some(FontSizeAdjust {
            metric,
            value: Some(value),
        }),
        ..FontDetails::default()
    }
}

#[test]
fn what_a_font_lacks_comes_from_the_next_family_that_has_it() {
    let mut e = TextEngine::new();
    let capitals = ruled(&mut e, "capitals", INTER, "unicode-range: U+41-5A");
    let digits = ruled(&mut e, "digits", INTER, "unicode-range: U+30-39");
    let small = ruled(&mut e, "small", INTER, "unicode-range: U+61-7A");
    let list = families(&["capitals", "nowhere", "digits", "small", "sans-serif"]);
    let font = e.choose(&list, 400, FontStyle::Normal).font;
    let builtin = e.builtin;
    let faces = |e: &mut TextEngine, text: &str, font| -> Vec<usize> {
        drawn_in(e, text, font).into_iter().map(|(face, _)| face).collect()
    };
    assert_eq!(faces(&mut e, "A", font), [capitals]);
    assert_eq!(faces(&mut e, "Ab", font), [capitals, small]);
    assert_eq!(faces(&mut e, "A1b?", font), [capitals, digits, small, builtin]);
    // The same list is the same font, and another list isn't, though it starts with the same family.
    assert_eq!(e.choose(&list, 400, FontStyle::Normal).font, font);
    let other = e.choose(&families(&["capitals", "small"]), 400, FontStyle::Normal).font;
    assert_ne!(other, font);
    assert_eq!(faces(&mut e, "A1b", other), [capitals, builtin, small]);

    // A face added later is found by text laid out again.
    let marks = ruled(&mut e, "nowhere", INTER, "unicode-range: U+21-2F, U+3F");
    let font = e.choose(&list, 400, FontStyle::Normal).font;
    assert_eq!(faces(&mut e, "A1b?", font), [capitals, digits, small, marks]);
}

#[test]
fn the_built_in_font_stands_in_at_the_text_s_weight_and_slant() {
    let mut e = TextEngine::new();
    let capitals = ruled(&mut e, "capitals", INTER, "unicode-range: U+41-5A");
    let list = families(&["capitals"]);
    let (upright, slanted) = (e.builtin, e.builtin + 1);
    let bold = e.choose(&list, 700, FontStyle::Normal).font;
    assert_eq!(drawn_in(&mut e, "Ab", bold)[1], (upright, 700));
    let italic = e.choose(&list, 400, FontStyle::Italic).font;
    assert_eq!(drawn_in(&mut e, "Ab", italic), [(capitals, 400), (slanted, 400)]);
}

#[test]
fn a_rule_sizes_its_font() {
    let mut e = TextEngine::new();
    ruled(&mut e, "own", INTER, "");
    ruled(&mut e, "half", INTER, "size-adjust: 50%");
    ruled(&mut e, "none", INTER, "size-adjust: 0%");
    ruled(
        &mut e,
        "tall",
        INTER,
        "size-adjust: 50%; ascent-override: 200%; line-gap-override: 40%",
    );
    let mut font = |family: &str| e.choose(&families(&[family]), 400, FontStyle::Normal).font;
    let (own, half, none, tall) = (font("own"), font("half"), font("none"), font("tall"));
    let (was, now) = (e.metrics(own), e.metrics(half));
    assert!(near(now.0, 0.5 * was.0) && near(now.1, 0.5 * was.1) && near(now.2, 0.5 * was.2));
    let width = |e: &mut TextEngine, font| lay(e, "Hog", font).content_width;
    assert!(near(width(&mut e, half), 0.5 * width(&mut e, own)));
    assert!(near(e.font_edges(half).cap_height, 0.5 * e.font_edges(own).cap_height));
    let glyph = e.fonts[own.0 as usize].glyph('H').unwrap();
    let (was, now) = (e.glyph_ink(own, glyph).unwrap(), e.glyph_ink(half, glyph).unwrap());
    assert!(near(now[1], 0.5 * was[1]), "{was:?} {now:?}");
    // Of no size, it's there and draws nothing.
    assert_eq!(width(&mut e, none), 0.0);
    assert!(e.outline(none, glyph).is_empty());
    // What the rule says of its lines is of its size too.
    let (ascent, descent, height) = e.metrics(tall);
    assert!(
        near(ascent, 1.0) && near(descent, e.metrics(half).1),
        "{ascent} {descent}"
    );
    assert!(near(height, ascent + descent + 0.2), "{height}");
}

#[test]
fn text_adjusts_each_font_to_the_same_measure() {
    let mut e = TextEngine::new();
    ruled(&mut e, "own", INTER, "");
    ruled(&mut e, "big", INTER, "size-adjust: 300%");
    ruled(&mut e, "capitals", INTER, "size-adjust: 20%; unicode-range: U+41-5A");
    let units = e.font_units(&style("own", 400, FontDetails::default()));
    for (metric, has) in [
        (AdjustMetric::ExHeight, units.ex),
        (AdjustMetric::CapHeight, units.cap),
        (AdjustMetric::ChWidth, units.ch),
        (AdjustMetric::IcWidth, units.ic),
        (AdjustMetric::IcHeight, 1.0),
    ] {
        let now = e.font_units(&style("own", 400, adjusted(metric, 2.0 * has)));
        assert!(
            near(now.ex, 2.0 * units.ex) && near(now.ch, 2.0 * units.ch),
            "{metric:?}: {now:?}"
        );
        // In place of the size the font's rule gives it.
        let now = e.font_units(&style("big", 400, adjusted(metric, has)));
        assert!(near(now.ex, units.ex) && near(now.ch, units.ch), "{metric:?}: {now:?}");
    }
    // So do the fonts that stand in for it.
    let font = e.choose_for(&style(
        "capitals",
        400,
        adjusted(AdjustMetric::ExHeight, units.ex * 2.0),
    ));
    let p = lay(&mut e, "Hh", font.font);
    let plain = e.choose_for(&style("own", 400, FontDetails::default())).font;
    let was = lay(&mut e, "Hh", plain);
    assert_eq!(e.instance_of[p.glyphs[1].font.0 as usize].0, e.builtin);
    for (now, was) in p.glyphs.iter().zip(&was.glyphs) {
        assert!(near(now.advance, 2.0 * was.advance), "{now:?} {was:?}");
    }
    let details = adjusted(AdjustMetric::ExHeight, 0.0);
    let font = e.choose_for(&style("own", 400, details)).font;
    assert_eq!(lay(&mut e, "Hog", font).content_width, 0.0);
}

#[test]
fn fallback_fonts_are_adjusted_too() {
    const EMOJI: &[u8] = include_bytes!("../../../../ruin/fonts/emoji/Emoji.ttf");
    let mut e = TextEngine::new();
    assert!(e.add_fallback_face(&FallbackFont::new(EMOJI.to_vec())));
    let text = "\u{1f600}";
    let plain = e.choose_for(&style("inter", 400, FontDetails::default())).font;
    let twice = e
        .choose_for(&style("inter", 400, adjusted(AdjustMetric::IcHeight, 2.0)))
        .font;
    let (was, now) = (lay(&mut e, text, plain), lay(&mut e, text, twice));
    assert!(near(now.glyphs[0].advance, 2.0 * was.glyphs[0].advance));
    let found = e.instance_of[was.glyphs[0].font.0 as usize].0;
    let again = e
        .tuned(found, Wanted::REGULAR, &adjusted(AdjustMetric::IcHeight, 2.0), None)
        .0;
    assert_eq!(now.glyphs[0].font, again);
}
