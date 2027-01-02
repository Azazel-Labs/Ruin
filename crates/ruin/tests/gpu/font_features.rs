//! Font feature mutations must reach retained GPU pixels, including equal-advance substitutions.

use ruin::document::{Damage, Document, FrameDelta, Mirror, Viewport};

use crate::common::*;

#[allow(dead_code)]
#[path = "../../fonts/features/cases.rs"]
mod fixture;
use fixture::TextIn;

fn document(css: &str, text: &str, within: TextIn) -> Document {
    let mut doc = Document::from_html("features.html", &fixture::html(css, text, within));
    doc.load_fonts_with(|_| Ok(fixture::FONT.to_vec()));
    doc
}

#[test]
fn font_feature_deltas_match_known_pixels_on_cpu_and_retained_gpu() {
    let Some(gpu) = gpu() else { return };
    let viewport = Viewport {
        width: 200.0,
        height: 80.0,
        auto_height: false,
    };
    let text = "aA0fi x一";
    let steps = [
        ("", "aA0\u{e01a} \u{e01e}一"),
        (
            "font-variant-caps:all-small-caps",
            "\u{e000}\u{e001}0\u{e01a} \u{e01e}一",
        ),
        ("font-variant-numeric:slashed-zero", "aA\u{e00f}\u{e01a} \u{e01e}一"),
        ("font-variant-ligatures:none", "aA0fi x一"),
        ("font-feature-settings:'cv01' 2", "\u{e020}A0\u{e01a} \u{e01e}一"),
        ("font-variant-position:super", "\u{e007}A0\u{e01a} \u{e01e}一"),
        ("font-variant-east-asian:jis04", "aA0\u{e01a} \u{e01e}\u{e013}"),
        ("font:40px 'Ruin Features'", "aA0\u{e01a} \u{e01e}一"),
    ];
    for within in [TextIn::Html, TextIn::Svg] {
        for scale in [1.0, 1.5, 2.0] {
            let mut doc = document("", text, within);
            let subject = doc.element_by_id("subject").unwrap();
            let mut renderer = gpu.renderer.sibling();
            renderer.set_retained(true);
            let mut mirror = Mirror::new();
            let mut delta = FrameDelta::new();
            let mut original = None;
            for (index, (css, expected)) in steps.iter().enumerate() {
                doc.set_attr(subject, "style", Some(css));
                let damage = doc.update(viewport);
                assert_ne!(damage, Damage::None, "{css}, {within:?}");
                assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
                doc.record_delta(&damage, scale, &mut delta);
                mirror.apply(&delta);
                if delta.is_full()
                    || !renderer.patch(
                        &gpu.device,
                        &gpu.queue,
                        &mirror.list,
                        delta.ranges(),
                        &mut mirror.glyphs,
                    )
                {
                    renderer.prepare(&gpu.device, &gpu.queue, &mirror.list, &mut mirror.glyphs);
                }
                let size = (mirror.list.size.0.ceil() as u32, mirror.list.size.1.ceil() as u32);
                let actual = renderer.capture(&gpu.device, &gpu.queue, size);
                let mut oracle = document(fixture::ORACLE_CSS, expected, within);
                let frame = oracle.frame(viewport);
                let cpu = oracle.render(&frame, scale);
                let name = format!("font-features-{index}-{within:?}");
                check(&name, &cpu, &actual, scale);

                let mut fresh = gpu.renderer.sibling();
                let expected_gpu = fresh.render_image(&gpu.device, &gpu.queue, &mirror.list, &mut mirror.glyphs);
                assert_within_rounding(&name, &expected_gpu, &actual);
                if index == 0 {
                    original = Some(actual.pixels.clone());
                } else if index == steps.len() - 1 {
                    assert!(
                        original.as_ref().unwrap() == &actual.pixels,
                        "font reset must restore pixels"
                    );
                } else {
                    assert!(
                        original.as_ref().unwrap() != &actual.pixels,
                        "{css} must visibly change pixels"
                    );
                }
                doc.give_back_damage(damage);
            }
        }
    }
}
