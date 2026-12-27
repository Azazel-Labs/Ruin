use super::*;

#[test]
fn metrics_are_part_of_cache_identity_and_worker_layout() {
    let mut engine = TextEngine::new();
    for text in ["one two three", "x\n\nx", "abc אבג"] {
        let mut runs = run(&mut engine, text, 20.0);
        let (a, d, _) = engine.metrics(runs[0].font);
        for height in [None, Some(10.0), Some(40.0)] {
            runs[0].line_height = height;
            for (strut_height, trim) in [None, Some(5.0), Some(50.0)].into_iter().zip(trims()) {
                let metrics = LineMetrics {
                    height: Some(30.0),
                    strut: strut_height.map(|h| LineStrut::new(a * 16.0, d * 16.0, h)),
                    trim,
                };
                for width in [None, Some(45.0)] {
                    let params = ParagraphParams {
                        metrics,
                        width,
                        wrap: true,
                        ..unwrapped()
                    };
                    let cached = engine.layout(text, &runs, &params);
                    let fresh = engine.layout_uncached(text, &runs, &params).0;
                    assert_eq!(cached, fresh, "{text:?} {height:?} {params:?}");
                    assert_eq!(
                        engine.measure(text, &runs, &params),
                        (fresh.content_width, fresh.height)
                    );
                }
                let mut direct = Paragraph::default();
                let accepted = engine.unwrapped_into(text, &runs, metrics, None, &mut direct);
                let (fonts, workers) = engine.workers(2);
                for worker in workers {
                    let mut actual = Paragraph::default();
                    let got = fonts.unwrapped_into(worker, text, &runs[0], metrics, None, &mut actual);
                    // Workers hand back what reads glyph outlines.
                    assert_eq!(got, accepted && !metrics.trim.inks());
                    if got {
                        assert_eq!(actual, direct);
                    }
                }
            }
        }
    }
}

/// One of each kind of trim, cycling with the other parameters.
fn trims() -> impl Iterator<Item = LineTrim> {
    [
        LineTrim::default(),
        LineTrim {
            start: Some(TrimEdge::Metric(12.0)),
            end: Some(TrimEdge::Metric(0.0)),
        },
        LineTrim {
            start: Some(TrimEdge::Ink { fallback: 14.0 }),
            end: None,
        },
    ]
    .into_iter()
}

#[test]
fn mixed_run_heights_share_a_baseline_without_sharing_leading() {
    let mut engine = TextEngine::new();
    let mut runs = run(&mut engine, "ab", 30.0);
    runs[0].range = 0..1;
    runs[0].line_height = Some(30.0);
    runs.push(TextRun {
        features: Default::default(),
        range: 1..2,
        size: 20.0,
        ..runs[0].clone()
    });
    let p = engine.layout("ab", &runs, &unwrapped());
    assert!(p.height > 30.0);
    assert_eq!(p.glyphs[0].y, p.glyphs[1].y);
    runs[1].line_height = Some(60.0);
    let changed = engine.layout("ab", &runs, &unwrapped());
    assert!(changed.height > p.height);
    assert_eq!(changed, engine.layout_uncached("ab", &runs, &unwrapped()).0);
}

/// A box alone in its line is laid out as the general way lays it out, which a width it fits takes.
#[test]
fn a_box_alone_is_laid_out_as_any_line_is() {
    let mut engine = TextEngine::new();
    let text = "\u{fffc}";
    let mut runs = run(&mut engine, text, 16.0);
    let aligns = [
        VerticalAlign::default(),
        VerticalAlign::Raise(7.3),
        VerticalAlign::Raise(-21.7),
        VerticalAlign::Top,
        VerticalAlign::Bottom,
    ];
    for vertical_align in aligns {
        runs[0].vertical_align = vertical_align;
        for (width, ascent, descent) in [(40.3, 13.1, 4.2), (90.0, 31.7, 9.9), (0.0, 0.0, 0.0), (-5.0, 3.0, 40.1)] {
            runs[0].inline_box = Some(Box::new(InlineBox { width, ascent, descent }));
            for edges in [[0.0; 2], [3.3, 4.1]] {
                runs[0].edges = edges;
                for (strut, trim) in [(12.7, 5.6), (0.0, 0.0), (30.1, -3.0)].into_iter().zip(trims()) {
                    let metrics = LineMetrics {
                        height: Some(19.0),
                        strut: Some(LineStrut {
                            above: strut.0,
                            below: strut.1,
                        }),
                        trim,
                    };
                    let alone = ParagraphParams { metrics, ..unwrapped() };
                    let general = ParagraphParams {
                        width: Some(1000.0),
                        ..alone
                    };
                    assert_eq!(
                        engine.layout_uncached(text, &runs, &alone).0,
                        engine.layout_uncached(text, &runs, &general).0,
                        "{:?} {metrics:?}",
                        runs[0]
                    );
                }
            }
        }
    }
}
