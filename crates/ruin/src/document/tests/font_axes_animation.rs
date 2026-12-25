//! `font-weight`, `font-style`, `font-width` and `font-variation-settings` transition and animate to the values Chrome
//! gives (`Axes.ttf`'s letters are as wide as its `wdth` says), and a live frame mid-flight is the frame built from
//! scratch at the same time.

use super::*;
use crate::style::computed::FontStyle;
use crate::style::transition::FontAxes;

static AXES: &[u8] = include_bytes!("../../../fonts/axes/Axes.ttf");

fn page(rules: &str) -> Document {
    let mut doc = Document::from_html(
        "font-axes",
        &format!(
            "<style>@font-face{{font-family:F;src:url(Axes.ttf)}}body{{margin:0}}\
             #a{{font-family:F;font-size:100px;font-optical-sizing:none;width:max-content}}{rules}</style>\
             <div id='a'>a<span id='c'>a</span></div>"
        ),
    );
    doc.load_fonts_with(|_| Ok(AXES.to_vec()));
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc
}

/// What `#c`, inside, is drawn with, and how wide `#a` is.
fn drawn(doc: &Document) -> (FontAxes, f32) {
    let frame = doc.current().unwrap();
    let of = |id| doc.element_by_id(id).unwrap();
    let axes = FontAxes::of(frame.styles.get(of("c")).unwrap());
    (axes, frame.layout.box_of(of("a")).unwrap().rect.w)
}

fn set(doc: &mut Document, class: &str, on: bool) {
    let n = doc.element_by_id("a").unwrap();
    step(doc, |d| {
        d.set_class(n, class, on);
    });
}

fn at(doc: &mut Document, time: f64) -> Damage {
    step(doc, |d| d.set_time(time))
}

fn settings(of: &FontAxes) -> Vec<(&str, f32)> {
    let v = of.variations.as_deref().unwrap_or_default();
    v.iter()
        .map(|(tag, v)| (std::str::from_utf8(tag).unwrap(), *v))
        .collect()
}

/// A declaration for each end, and what Chrome draws a quarter, half and three quarters of the way, as weight, width,
/// slant and settings, with the two letters' width.
type Case = (
    &'static str,
    &'static str,
    bool,
    [(f32, FontStyle, &'static str, f32); 3],
);

fn cases() -> Vec<Case> {
    use FontStyle::{Italic, Normal, Oblique};
    vec![
        (
            "font-weight:400",
            "font-weight:900",
            true,
            [
                (525.0, Normal, "", 100.0),
                (650.0, Normal, "", 100.0),
                (775.0, Normal, "", 100.0),
            ],
        ),
        (
            "font-width:100%",
            "font-stretch:200%",
            true,
            [
                (400.0, Normal, "", 125.0),
                (400.0, Normal, "", 150.0),
                (400.0, Normal, "", 175.0),
            ],
        ),
        (
            "font-style:normal",
            "font-style:oblique 8deg",
            true,
            [
                (400.0, Oblique(2), "", 100.0),
                (400.0, Oblique(4), "", 100.0),
                (400.0, Oblique(6), "", 100.0),
            ],
        ),
        (
            "font-style:normal",
            "font-style:italic",
            false,
            [
                (400.0, Normal, "", 100.0),
                (400.0, Italic, "", 100.0),
                (400.0, Italic, "", 100.0),
            ],
        ),
        (
            "font-variation-settings:'TALL' 0,'wdth' 100",
            "font-variation-settings:'wdth' 200,'TALL' 100",
            true,
            [
                (400.0, Normal, "TALL 25 wdth 125", 125.0),
                (400.0, Normal, "TALL 50 wdth 150", 150.0),
                (400.0, Normal, "TALL 75 wdth 175", 175.0),
            ],
        ),
        (
            "font-variation-settings:normal",
            "font-variation-settings:'TALL' 100",
            false,
            [
                (400.0, Normal, "", 100.0),
                (400.0, Normal, "TALL 100", 100.0),
                (400.0, Normal, "TALL 100", 100.0),
            ],
        ),
    ]
}

fn check(doc: &Document, want: (f32, FontStyle, &str, f32), what: &str) {
    let (axes, width) = drawn(doc);
    let mut said: Vec<_> = settings(&axes).iter().map(|(t, v)| format!("{t} {v}")).collect();
    said.sort();
    let got = (f32::from(axes.weight), axes.style, said.join(" "));
    assert_eq!(got, (want.0, want.1, want.2.to_owned()), "{what}");
    assert!((width - want.3).abs() < 0.1, "{what}: {width} wide, not {}", want.3);
}

#[test]
fn what_chooses_a_font_transitions_and_animates_as_in_chrome() {
    for (from, to, mixes, steps) in cases() {
        for animation in [false, true] {
            let how = if animation {
                "#a.on{animation:k 1s linear both}".to_owned()
            } else {
                format!("#a{{transition:all 1s linear}}#a.on{{{to}}}")
            };
            let mut doc = page(&format!("@keyframes k{{from{{{from}}}to{{{to}}}}}#a{{{from}}}{how}"));
            step(&mut doc, |_| {});
            set(&mut doc, "on", true);
            // Values that don't mix change at once in a transition, and halfway between keyframes.
            assert_eq!(doc.is_animating(), mixes || animation, "{to}");
            for (time, want) in [0.25, 0.5, 0.75].into_iter().zip(steps) {
                at(&mut doc, time);
                let want = if mixes || animation { want } else { steps[2] };
                check(&doc, want, &format!("{to} at {time}, animation {animation}"));
            }
            at(&mut doc, 1.0);
            assert!(!doc.is_animating() || animation, "{to}");
        }
    }
}

#[test]
fn a_font_transition_turns_back_and_outlives_other_changes() {
    let mut doc = page("#a{transition:font 1s linear}#a.on{font-weight:900;font-width:200%}#a.red{color:red}");
    step(&mut doc, |_| {});
    set(&mut doc, "on", true);
    at(&mut doc, 0.5);
    set(&mut doc, "red", true);
    check(&doc, (650.0, FontStyle::Normal, "", 150.0), "after an unrelated change");
    set(&mut doc, "on", false);
    // Halfway there, the way back takes half the time.
    at(&mut doc, 0.75);
    check(&doc, (525.0, FontStyle::Normal, "", 125.0), "on the way back");
    at(&mut doc, 1.0);
    check(&doc, (400.0, FontStyle::Normal, "", 100.0), "back");
    assert!(!doc.is_animating());
}

#[test]
fn a_transition_wins_over_important_and_an_animation_does_not() {
    let mut doc = page(
        "@keyframes k{to{font-weight:900}}#a{font-weight:400!important;transition:font-weight 1s linear}         #a.on{font-weight:800!important}#a.k{transition:none;animation:k 1s linear}",
    );
    step(&mut doc, |_| {});
    set(&mut doc, "on", true);
    at(&mut doc, 0.5);
    check(&doc, (600.0, FontStyle::Normal, "", 100.0), "transition");
    set(&mut doc, "k", true);
    at(&mut doc, 1.0);
    check(&doc, (800.0, FontStyle::Normal, "", 100.0), "animation");
}

#[test]
fn a_font_transition_is_drawn_in_so_many_steps() {
    let mut doc = page("#a{font-weight:100;transition:font-weight 1s linear}#a.on{font-weight:1000}");
    step(&mut doc, |_| {});
    set(&mut doc, "on", true);
    let mut weights = std::collections::BTreeSet::new();
    for i in 0..=500 {
        doc.set_time(f64::from(i) / 500.0);
        doc.update(Viewport {
            width: 600.0,
            height: 500.0,
            auto_height: false,
        });
        weights.insert(drawn(&doc).0.weight);
    }
    assert_eq!(weights.len(), 65, "{weights:?}");
}
