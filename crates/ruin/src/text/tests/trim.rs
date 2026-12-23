//! Trimming paragraphs' first and last lines to their text's edges.

use super::*;

fn trimmed(start: Option<TrimEdge>, end: Option<TrimEdge>) -> ParagraphParams {
    ParagraphParams {
        metrics: LineMetrics {
            height: Some(40.0),
            trim: LineTrim { start, end },
            ..LineMetrics::default()
        },
        ..unwrapped()
    }
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

#[test]
fn the_built_in_fonts_edges_sit_in_order() {
    let mut engine = TextEngine::new();
    let font = run(&mut engine, "x", 20.0)[0].font;
    let e = engine.font_edges(font);
    // Measured from its glyphs, not the fallbacks.
    assert!(e.x_height > 0.3 && e.x_height < e.cap_height, "{e:?}");
    assert!(e.cap_height > 0.5 && e.cap_height < e.ascent, "{e:?}");
    assert!(!close(e.cap_height, 0.66) && !close(e.x_height, 0.5), "{e:?}");
    assert!(close(e.ideographic[0] + e.ideographic[1], 1.0), "{e:?}");
    assert_eq!(engine.font_edges(font), e);
    let [bottom, top] = engine
        .glyph_ink(font, engine.fonts[font.0 as usize].glyph('H').unwrap())
        .unwrap();
    assert!(close(bottom, 0.0) && close(top, e.cap_height), "{bottom} {top}");
    // A space draws nothing.
    assert_eq!(
        engine.glyph_ink(font, engine.fonts[font.0 as usize].glyph(' ').unwrap()),
        None
    );
}

#[test]
fn metric_trims_take_the_first_lines_top_and_the_last_lines_bottom() {
    let mut engine = TextEngine::new();
    let runs = run(&mut engine, "Hello there friend", 20.0);
    let wrap = |p: ParagraphParams| ParagraphParams {
        width: Some(60.0),
        wrap: true,
        ..p
    };
    let full = engine.layout("Hello there friend", &runs, &wrap(trimmed(None, None)));
    assert_eq!(full.lines.len(), 3);
    let cap = 14.0;
    let both = engine.layout(
        "Hello there friend",
        &runs,
        &wrap(trimmed(Some(TrimEdge::Metric(cap)), Some(TrimEdge::Metric(0.0)))),
    );
    // The first line now starts at its capitals' top; every line moves up by what came off.
    let off = full.lines[0].baseline - cap;
    assert!(
        close(both.lines[0].top, 0.0) && close(both.lines[0].baseline, cap),
        "{:?}",
        both.lines[0]
    );
    for (a, b) in full.lines.iter().zip(&both.lines).skip(1) {
        assert!(close(b.top, a.top - off) && close(b.baseline, a.baseline - off));
    }
    for (a, b) in full.glyphs.iter().zip(&both.glyphs) {
        assert!(close(b.y, a.y - off));
    }
    // The last line ends at its baseline.
    let last = both.lines.last().unwrap();
    assert!(close(both.height, last.baseline), "{} {last:?}", both.height);
    assert!(close(last.top + last.height, both.height));
    // The middle line keeps its height.
    assert!(close(both.lines[1].height, full.lines[1].height));
}

#[test]
fn an_edge_past_the_line_grows_it() {
    let mut engine = TextEngine::new();
    let runs = run(&mut engine, "Hi", 20.0);
    let p = engine.layout(
        "Hi",
        &runs,
        &trimmed(Some(TrimEdge::Metric(30.0)), Some(TrimEdge::Metric(30.0))),
    );
    assert!(
        close(p.lines[0].baseline, 30.0) && close(p.height, 60.0),
        "{:?} {}",
        p.lines[0],
        p.height
    );
}

#[test]
fn ink_trims_go_to_the_glyphs_drawn() {
    let mut engine = TextEngine::new();
    let font = run(&mut engine, "x", 20.0)[0].font;
    let e = engine.font_edges(font);
    let ink = Some(TrimEdge::Ink { fallback: 0.0 });
    // Lowercase without ascenders or descenders: x-height tall.
    let runs = run(&mut engine, "xo", 20.0);
    let p = engine.layout("xo", &runs, &trimmed(ink, ink));
    assert!(
        (p.height - e.x_height * 20.0).abs() < 0.6,
        "{} {}",
        p.height,
        e.x_height * 20.0
    );
    // `y` reaches under the baseline.
    let runs = run(&mut engine, "xy", 20.0);
    let q = engine.layout("xy", &runs, &trimmed(ink, ink));
    assert!(q.height > p.height + 2.0);
    // Spaces alone go to the fallback.
    let runs = run(&mut engine, "  ", 20.0);
    let fallback = Some(TrimEdge::Ink { fallback: 5.0 });
    let s = engine.layout("  ", &runs, &trimmed(fallback, fallback));
    assert!(close(s.height, 10.0), "{}", s.height);
    // Workers can't read outlines, so they hand ink trims back.
    let (fonts, workers) = engine.workers(1);
    let mut out = Paragraph::default();
    let metrics = trimmed(ink, ink).metrics;
    assert!(!fonts.unwrapped_into(&mut workers[0], "xo", &runs[0], metrics, None, &mut out));
}

#[test]
fn fitted_lines_are_trimmed_at_the_size_they_grew_to() {
    let mut engine = TextEngine::new();
    let text = "Hi HHHHHHHHH";
    let runs = run(&mut engine, text, 20.0);
    let (cap, under) = (14.0, 5.0);
    for (lines, scale_height) in [
        (FitLines::PerLineAll, true),
        (FitLines::PerLineAll, false),
        (FitLines::Consistent, true),
        (FitLines::Box, true),
    ] {
        let fitted = |trim: LineTrim| ParagraphParams {
            metrics: LineMetrics {
                trim,
                ..LineMetrics::default()
            },
            // A line for each word, the first growing much more than the second.
            width: Some(150.0),
            wrap: true,
            fit: Some(TextFit {
                grow: true,
                lines,
                limit: None,
                scale_height,
                height: None,
            }),
            ..unwrapped()
        };
        let p = engine.layout(
            text,
            &runs,
            &fitted(LineTrim {
                start: Some(TrimEdge::Metric(cap)),
                end: Some(TrimEdge::Metric(under)),
            }),
        );
        let by = |l: &Line| p.glyphs[l.glyphs.start].size / 20.0;
        let (first, last) = (&p.lines[0], p.lines.last().unwrap());
        assert!(by(first) > 1.0, "{lines:?} grew by {}", by(first));
        // The first line's top is its capitals' as they're drawn, and the last's bottom its own.
        assert!(
            (first.baseline - first.top - cap * by(first)).abs() < 0.05,
            "{lines:?} {first:?}"
        );
        assert!(
            (p.height - last.baseline - under * by(last)).abs() < 0.05,
            "{lines:?} {last:?}"
        );
    }
}
