use super::*;
use crate::style::computed::FontStyle;
mod cells;
mod chain;
mod distribute;
mod features;
mod joined;
mod languages;
mod line_metrics;
mod spacing;
mod trim;
pub(super) mod tuned;

pub(super) fn run(e: &mut TextEngine, text: &str, size: f32) -> Vec<TextRun> {
    let f = e.choose(&[Arc::from("sans-serif")], 400, FontStyle::Normal).font;
    vec![TextRun {
        features: Default::default(),
        line_height: None,
        range: 0..text.len(),
        font: f,
        size,
        style: 0,
        language: Default::default(),
        letter_spacing: 0.0,
        inline_box: None,
        vertical_align: VerticalAlign::default(),
        edges: [0.0; 2],
        spaces: Default::default(),
        spacing: Default::default(),
    }]
}

pub(super) fn unwrapped() -> ParagraphParams {
    ParagraphParams {
        width: None,
        wrap: false,
        break_words: BreakWords::Overflowing,
        align: TextAlign::Left,
        metrics: (None).into(),
        base_rtl: None,
        max_lines: None,
        fit: None,
        wrap_style: Default::default(),
    }
}

#[test]
fn lays_out_and_wraps() {
    let mut e = TextEngine::new();
    let text = "Hello wide world";
    let runs = run(&mut e, text, 16.0);
    let one = e.layout(text, &runs, &unwrapped());
    assert_eq!(one.lines.len(), 1);
    assert!(
        one.content_width > 80.0 && one.content_width < 160.0,
        "{}",
        one.content_width
    );
    let narrow = ParagraphParams {
        width: Some(one.content_width * 0.6),
        wrap: true,
        break_words: BreakWords::Overflowing,
        align: TextAlign::Left,
        metrics: (Some(20.0)).into(),
        base_rtl: None,
        max_lines: None,
        fit: None,
        wrap_style: Default::default(),
    };
    let two = e.layout(text, &runs, &narrow);
    assert!(two.lines.len() >= 2);
    assert!(
        (two.height - 20.0 * two.lines.len() as f32).abs() < 0.01,
        "{}",
        two.height
    );
    let min = e.min_content_width(text, &runs, None, None);
    assert!(min < one.content_width && min > 20.0);
}

#[test]
fn explicit_line_heights_allow_negative_leading() {
    let mut e = TextEngine::new();
    for text in [
        "Hello",
        "Héllo",
        "Hello world again and again",
        "Héllo wörld again and again",
        "One\ntwo\nthree",
    ] {
        let runs = run(&mut e, text, 24.0);
        // Warm the font and exercise the ASCII shortcut on the following layouts too.
        e.layout(text, &runs, &unwrapped());
        let (ascent, descent, _) = e.metrics(runs[0].font);
        for height in [0.0, 8.0, 16.0, 28.8] {
            for width in [None, Some(85.0)] {
                let params = ParagraphParams {
                    width,
                    wrap: width.is_some(),
                    metrics: (Some(height)).into(),
                    base_rtl: None,
                    ..unwrapped()
                };
                let p = e.layout(text, &runs, &params);
                for (i, line) in p.lines.iter().enumerate() {
                    assert!(
                        (line.height - height).abs() < 0.001,
                        "{text:?}: {} != {height}",
                        line.height
                    );
                    assert!((line.top - i as f32 * height).abs() < 0.001);
                    let baseline = 0.5 * (height - (ascent + descent) * 24.0) + ascent * 24.0;
                    assert!((line.baseline - line.top - baseline).abs() < 0.001);
                }
                assert!((p.height - p.lines.len() as f32 * height).abs() < 0.001);
            }
        }
    }
}

/// A paragraph said to be in one font, size and style is, however it was laid out.
#[test]
fn paragraphs_said_to_be_one_style_are() {
    let mut e = TextEngine::new();
    let texts = ["12.34", "Hello wide world", "Two\nlines", "caf\u{e9} na\u{ef}ve", ""];
    let mut said = 0;
    // Twice: the built-in font is made the first time the general way lays out with it.
    for text in texts.iter().chain(&texts) {
        let runs = run(&mut e, text, 16.0);
        let mut two = run(&mut e, text, 16.0);
        two.extend(run(&mut e, text, 20.0));
        let half = text.len() / 2;
        (two[0].range, two[1].range) = (0..half, half..text.len());
        for (runs, width) in [(&runs, None), (&runs, Some(40.0)), (&two, None)] {
            let params = ParagraphParams { width, ..unwrapped() };
            for p in [e.layout(text, runs, &params), e.layout_uncached(text, runs, &params).0] {
                if p.one_style && !text.is_empty() {
                    said += 1;
                    let first = &p.glyphs[0];
                    assert!(
                        p.glyphs
                            .iter()
                            .all(|g| (g.font, g.size, g.style) == (first.font, first.size, first.style)),
                        "{text:?}"
                    );
                }
            }
        }
    }
    assert!(said > 0, "plain ASCII on one line is one style");
}

/// Text set at its min-content width breaks between words only, and no word breaks; set any narrower, one
/// does.
#[test]
fn min_content_is_the_narrowest_without_breaking_words() {
    let texts = [
        "Hello wide world",
        "Short",
        "Two\nparagraphs here",
        "AVATAR Toyota WAVE Yo, To. Te Tr",
        "Wrapping is a thing that happens to long text",
        "Total: $1,234.56 (12.5%) -> 99 / 100",
        "mixed\tTabs and  doubled  spaces",
        "Zero\u{200b}width\u{200b}spaces\u{200b}break words",
        "\u{5e9}\u{5dc}\u{5d5}\u{5dd}\u{200b}\u{5e2}\u{5d5}\u{5dc}\u{5dd} \u{5d5}\u{5e2}\u{5d5}\u{5d3}",
    ];
    let mut e = TextEngine::new();
    for text in texts {
        let runs = run(&mut e, text, 14.0);
        let min = e.min_content_width(text, &runs, Some(18.0), None);
        let at = |e: &mut TextEngine, width: f32| {
            let params = ParagraphParams {
                width: Some(width),
                wrap: true,
                break_words: BreakWords::Overflowing,
                align: TextAlign::Left,
                metrics: (Some(18.0)).into(),
                base_rtl: None,
                max_lines: None,
                fit: None,
                wrap_style: Default::default(),
            };
            e.layout(text, &runs, &params)
        };
        // Lines start at the text's start, after a break, or after a space, tab or zero-width space.
        let whole = |p: &Paragraph| {
            p.lines.iter().all(|l| {
                let before = text[..l.range.start].chars().next_back();
                matches!(before, None | Some(' ' | '\t' | '\n' | '\u{200b}'))
            })
        };
        assert!(
            whole(&at(&mut e, min + 1e-3)),
            "{text:?} at its min-content width {min}"
        );
        assert!(!whole(&at(&mut e, min * 0.95)), "{text:?} narrower than {min}");
    }
}

#[test]
fn fitted_lines_grow_or_shrink_to_their_width() {
    let mut e = TextEngine::new();
    let params = |width, wrap, fit| ParagraphParams {
        width: Some(width),
        wrap,
        break_words: BreakWords::Overflowing,
        align: TextAlign::Left,
        metrics: (Some(18.0)).into(),
        base_rtl: None,
        max_lines: None,
        fit: Some(fit),
        wrap_style: Default::default(),
    };
    let fit = |grow, lines, limit, scale_height| TextFit {
        grow,
        lines,
        limit,
        scale_height,
        height: None,
    };
    let near = |a: f32, b: f32| (a - b).abs() < 0.05;
    // One line too wide shrinks to its width, its glyphs smaller, its height kept.
    let text = "Hello wide world";
    let runs = run(&mut e, text, 14.0);
    let shrink = fit(false, FitLines::Consistent, None, false);
    let natural = e.layout(
        text,
        &runs,
        &ParagraphParams {
            width: None,
            fit: None,
            ..params(0.0, false, shrink)
        },
    );
    let w = natural.lines[0].width;
    let p = e.layout(text, &runs, &params(w / 2.0, false, shrink));
    assert!(near(p.lines[0].width, w / 2.0), "{} for {}", p.lines[0].width, w / 2.0);
    assert!(p.glyphs.iter().all(|g| near(g.size, 7.0)));
    assert_eq!(p.height, 18.0);
    // Its limit keeps it from shrinking past it.
    let p = e.layout(
        text,
        &runs,
        &params(w / 2.0, false, fit(false, FitLines::Consistent, Some(0.8), false)),
    );
    assert!(near(p.lines[0].width, w * 0.8));
    // Shrinking leaves a line that fits as it is.
    let p = e.layout(text, &runs, &params(w * 2.0, false, shrink));
    assert_eq!(p.glyphs, natural.glyphs);
    // Growing fills the room, its height scaled with it.
    let p = e.layout(
        text,
        &runs,
        &params(w * 2.0, false, fit(true, FitLines::Consistent, None, true)),
    );
    assert!(near(p.lines[0].width, w * 2.0));
    assert!(near(p.height, 36.0) && near(p.glyphs[0].size, 28.0));
    // Wrapped lines grow by one factor, the widest filling the width; per line, all but the last fill it.
    let text = "Wrapping is a thing that happens to long text";
    let runs = run(&mut e, text, 14.0);
    let p = e.layout(
        text,
        &runs,
        &params(150.0, true, fit(true, FitLines::Consistent, None, false)),
    );
    let widest = p.lines.iter().map(|l| l.width).fold(0.0, f32::max);
    assert!(near(widest, 150.0), "{widest}");
    assert!(p.lines.len() > 2);
    let sizes: Vec<f32> = p.lines.iter().map(|l| p.glyphs[l.glyphs.start].size).collect();
    assert!(sizes.windows(2).all(|s| s[0] == s[1]), "{sizes:?}");
    let p = e.layout(
        text,
        &runs,
        &params(150.0, true, fit(true, FitLines::PerLine, None, false)),
    );
    let (last, rest) = p.lines.split_last().unwrap();
    assert!(rest.iter().all(|l| near(l.width, 150.0)), "{:?}", p.lines);
    assert!(last.width < 150.0 && p.glyphs[last.glyphs.start].size == 14.0);
    let p = e.layout(
        text,
        &runs,
        &params(150.0, true, fit(true, FitLines::PerLineAll, None, false)),
    );
    assert!(p.lines.iter().all(|l| near(l.width, 150.0)), "{:?}", p.lines);
    // Lines stack: each starts where the one before ends.
    let p = e.layout(
        text,
        &runs,
        &params(150.0, true, fit(true, FitLines::PerLine, None, true)),
    );
    assert!(p.lines.windows(2).all(|l| near(l[0].top + l[0].height, l[1].top)));
    assert!(near(p.height, p.lines.iter().map(|l| l.height).sum()));
}

#[test]
fn box_fitted_text_wraps_again_at_one_size_that_fits_its_box() {
    let mut e = TextEngine::new();
    let params = |width: f32, fit: TextFit| ParagraphParams {
        width: Some(width),
        wrap: true,
        break_words: BreakWords::Overflowing,
        align: TextAlign::Left,
        metrics: (Some(18.0)).into(),
        base_rtl: None,
        max_lines: None,
        fit: Some(fit),
        wrap_style: Default::default(),
    };
    let fit = |grow, limit, scale_height, height| TextFit {
        grow,
        lines: FitLines::Box,
        limit,
        scale_height,
        height,
    };
    let one_size = |p: &Paragraph| {
        let size = p.glyphs[0].size;
        assert!(p.glyphs.iter().all(|g| g.size == size), "{p:?}");
        size
    };
    let text = "Wrapping is a thing that happens to long text";
    let runs = run(&mut e, text, 14.0);
    let natural = e.layout(
        text,
        &runs,
        &ParagraphParams {
            fit: None,
            ..params(150.0, fit(false, None, true, None))
        },
    );
    assert!(natural.height > 40.0);
    // Too tall for its box: one smaller size, wrapped again, that fits it.
    let p = e.layout(text, &runs, &params(150.0, fit(false, None, true, Some(40.0))));
    let size = one_size(&p);
    assert!(
        size < 14.0 && p.height <= 40.0 + 1e-3 && p.content_width <= 150.0 + 1e-3,
        "{p:?}"
    );
    assert!(
        p.lines
            .windows(2)
            .all(|l| (l[0].top + l[0].height - l[1].top).abs() < 1e-3)
    );
    // A line height that isn't the font's stays as it is.
    let p = e.layout(text, &runs, &params(150.0, fit(false, None, false, Some(40.0))));
    assert!(
        one_size(&p) < 14.0 && p.lines.iter().all(|l| l.height == 18.0) && p.height <= 40.0,
        "{p:?}"
    );
    // Its limit stops it shrinking, too tall or not.
    let p = e.layout(text, &runs, &params(150.0, fit(false, Some(0.9), true, Some(10.0))));
    assert!((one_size(&p) - 12.6).abs() < 1e-3);
    // Room to spare: a bigger size that still fits, and no bigger one up to a percent more.
    let p = e.layout(text, &runs, &params(150.0, fit(true, None, true, Some(200.0))));
    assert!(
        one_size(&p) > 14.0 && p.height <= 200.0 + 1e-3 && p.content_width <= 150.0 + 1e-3,
        "{p:?}"
    );
    let next = e.layout(
        text,
        &runs,
        &params(150.0, fit(true, Some(one_size(&p) / 14.0 * 1.01), true, Some(200.0))),
    );
    // (Found again a little under that, within the search's precision.)
    assert!(
        one_size(&next) <= one_size(&p) * 1.005,
        "{} after {}",
        one_size(&next),
        one_size(&p)
    );
    // Without a height, a word grows to fill the width; a box that fits shrinks nothing.
    let runs = run(&mut e, "Hello", 14.0);
    let p = e.layout("Hello", &runs, &params(150.0, fit(true, None, true, None)));
    assert!(p.content_width <= 150.0 + 1e-3 && p.content_width > 149.0, "{p:?}");
    let natural = e.layout(
        "Hello",
        &runs,
        &ParagraphParams {
            fit: None,
            ..params(150.0, fit(false, None, true, None))
        },
    );
    let p = e.layout("Hello", &runs, &params(150.0, fit(false, None, true, Some(100.0))));
    assert_eq!(p.glyphs, natural.glyphs);
    // Nothing to see grows nothing.
    let runs = run(&mut e, " ", 14.0);
    let p = e.layout(" ", &runs, &params(150.0, fit(true, None, true, None)));
    assert_eq!(p.height, 18.0);
}

#[test]
fn a_clamp_keeps_its_first_lines_and_says_so() {
    let mut e = TextEngine::new();
    let text = "Wrapping is a thing that happens to long text";
    let runs = run(&mut e, text, 14.0);
    let params = |max_lines| ParagraphParams {
        width: Some(60.0),
        wrap: true,
        break_words: BreakWords::Overflowing,
        align: TextAlign::Left,
        metrics: (Some(18.0)).into(),
        base_rtl: None,
        max_lines,
        fit: None,
        wrap_style: Default::default(),
    };
    let all = e.layout(text, &runs, &params(None));
    assert!(all.lines.len() > 2 && !all.clamped);
    let two = e.layout(text, &runs, &params(Some(2)));
    assert!(two.clamped);
    assert_eq!(&two.lines[..], &all.lines[..2]);
    assert_eq!(two.glyphs.len(), all.lines[1].glyphs.end);
    assert_eq!(two.height, 36.0);
    let many = e.layout(text, &runs, &params(Some(50)));
    assert!(!many.clamped);
    assert_eq!(many.lines.len(), all.lines.len());
    // Lines the text breaks itself are clamped unwrapped too.
    let lines = "one\ntwo\nthree";
    let runs = run(&mut e, lines, 14.0);
    let p = e.layout(
        lines,
        &runs,
        &ParagraphParams {
            width: None,
            wrap: false,
            ..params(Some(2))
        },
    );
    assert!(p.clamped);
    assert_eq!(p.lines.len(), 2);
}

#[test]
fn cached_layouts_match_fresh_ones() {
    let texts = [
        "Hello wide world",
        "Short",
        "Two\nparagraphs here",
        "",
        "Wrapping is a thing that happens to long text",
    ];
    let widths = [None, Some(30.0), Some(60.0), Some(118.5), Some(400.0)];
    let aligns = [TextAlign::Left, TextAlign::Center, TextAlign::Right];
    let mut cached = TextEngine::new();
    for text in texts {
        for &width in &widths {
            for &align in &aligns {
                let grow = TextFit {
                    grow: true,
                    lines: FitLines::Consistent,
                    limit: None,
                    scale_height: true,
                    height: None,
                };
                let shrink = TextFit {
                    grow: false,
                    lines: FitLines::PerLine,
                    limit: Some(0.5),
                    scale_height: false,
                    height: None,
                };
                let boxed = TextFit {
                    grow: true,
                    lines: FitLines::Box,
                    limit: Some(3.0),
                    scale_height: true,
                    height: Some(40.0),
                };
                let cases = [false, true].into_iter().flat_map(|w| {
                    [
                        (w, None, None),
                        (w, Some(1), None),
                        (w, Some(2), None),
                        (w, None, Some(grow)),
                        (w, Some(2), Some(shrink)),
                        (w, None, Some(boxed)),
                        (
                            w,
                            Some(2),
                            Some(TextFit {
                                grow: false,
                                height: Some(20.0),
                                ..boxed
                            }),
                        ),
                    ]
                });
                for (wrap, max_lines, fit) in cases {
                    let params = ParagraphParams {
                        width,
                        wrap,
                        break_words: BreakWords::Overflowing,
                        align,
                        metrics: (Some(18.0)).into(),
                        base_rtl: None,
                        max_lines,
                        fit,
                        wrap_style: Default::default(),
                    };
                    let runs = run(&mut cached, text, 14.0);
                    let fresh = TextEngine::new().layout_uncached(text, &runs, &params).0;
                    if let Some(m) = max_lines {
                        assert!(fresh.lines.len() <= usize::from(m), "{text:?} {params:?} clamped");
                    }
                    assert_eq!(cached.layout(text, &runs, &params), fresh, "{text:?} {params:?}");
                }
            }
        }
        let runs = run(&mut cached, text, 14.0);
        let want = TextEngine::new().min_content_width(text, &runs, Some(18.0), None);
        assert_eq!(cached.min_content_width(text, &runs, Some(18.0), None), want);
    }
    assert_eq!(cached.shaped.len(), texts.len());
    cached.trim();
    assert_eq!(cached.shaped.len(), texts.len(), "all used since the start");
    let runs = run(&mut cached, "Short", 14.0);
    cached.layout("Short", &runs, &unwrapped());
    cached.trim();
    assert_eq!(
        cached.shaped.len(),
        1,
        "only the paragraph laid out since the last trim"
    );
}

/// A paragraph forgotten gives its wrapped layouts straight back, for the next text that wraps to lay out
/// into once nothing holds them, whichever entry is filled again first.
#[test]
fn forgotten_wrapped_layouts_are_laid_out_into_again() {
    let mut e = TextEngine::new();
    let wrapped = ParagraphParams {
        width: Some(20.0),
        wrap: true,
        break_words: BreakWords::Overflowing,
        align: TextAlign::Left,
        metrics: (None).into(),
        base_rtl: None,
        max_lines: None,
        fit: None,
        wrap_style: Default::default(),
    };
    // Entries with no wrapped layout, forgotten first, are the first filled again.
    for text in ["Plain", "Plainer"] {
        let runs = run(&mut e, text, 13.0);
        e.measure(text, &runs, &unwrapped());
    }
    for text in ["Plain", "Plainer"] {
        let runs = run(&mut e, text, 13.0);
        e.forget(text, &runs, None, None);
    }
    let runs = run(&mut e, "Two words", 13.0);
    let (p, _) = e.layout_unaligned("Two words", &runs, &wrapped);
    assert!(p.lines.len() > 1);
    let at = Arc::as_ptr(&p);
    e.forget("Two words", &runs, None, None);
    drop(p);
    let runs = run(&mut e, "Other words", 13.0);
    let (q, _) = e.layout_unaligned("Other words", &runs, &wrapped);
    assert_eq!(Arc::as_ptr(&q), at);
    assert_eq!(*q, TextEngine::new().layout_uncached("Other words", &runs, &wrapped).0);
}

#[test]
fn refilled_entries_match_fresh_ones() {
    // Live numbers: each pass lays out new text and trims the last pass's, whose entries are filled again,
    // with their paragraphs once nothing holds them.
    let mut e = TextEngine::new();
    let mut held = Vec::new();
    for pass in 0..6 {
        let mut now = Vec::new();
        for k in 0..4 {
            let text = format!("{}.{:02}", pass * 37 + k * 1000, (pass * 13 + k) % 100);
            let runs = run(&mut e, &text, 13.0);
            let (p, align) = e.layout_unaligned(&text, &runs, &unwrapped());
            assert_eq!(align, TextAlign::Left);
            assert_eq!(
                *p,
                TextEngine::new().layout_uncached(&text, &runs, &unwrapped()).0,
                "{text}"
            );
            now.push(p);
        }
        e.trim();
        // The last pass's paragraphs are let go only now, as a layout is replaced after the next one.
        held = now;
    }
    assert_eq!(held.len(), 4);
    assert!(e.spare.len() <= SPARE_KEPT);
}

#[test]
fn chooses_weights_and_italics() {
    let mut e = TextEngine::new();
    let regular = e.choose(&[Arc::from("Inter")], 400, FontStyle::Normal);
    let bold_italic = e.choose(
        &[Arc::from("nonexistent"), Arc::from("sans-serif")],
        700,
        FontStyle::Italic,
    );
    assert_ne!(regular.font, bold_italic.font);
    assert!(!bold_italic.synthetic_italic, "the built-in has a real italic");
    assert_eq!(e.choose(&[Arc::from("inter")], 400, FontStyle::Normal), regular);

    // A family without an italic face gets a synthetic one.
    e.add_face("upright", INTER.to_vec(), FaceInfo::default()).unwrap();
    let fake = e.choose(&[Arc::from("upright")], 400, FontStyle::Italic);
    assert!(fake.synthetic_italic);
    assert_ne!(fake.font, regular.font);
}

/// An engine that looks for installed fonts among the built-in fonts' files, copied to a directory, and the
/// name their files give their family.
fn with_inter_installed() -> (TextEngine, String) {
    static FONTS: OnceLock<(system::Fonts, String)> = OnceLock::new();
    let (fonts, name) = FONTS.get_or_init(|| {
        let dir = std::env::temp_dir().join(format!("ruin-installed-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("Inter.ttf"), INTER).unwrap();
        std::fs::write(dir.join("Inter-Italic.ttf"), INTER_ITALIC).unwrap();
        // Left for the engines to read the files from when they're used.
        let fonts = system::Fonts::scan(std::slice::from_ref(&dir));
        let name = system::describe(&mut &INTER[..])[0].1[0].clone();
        (fonts, name)
    });
    let mut e = TextEngine::new();
    e.installed = Some(fonts);
    (e, name.clone())
}

#[test]
fn finds_installed_families_only_when_asked() {
    let (mut e, name) = with_inter_installed();
    assert_ne!(
        name, "inter",
        "the file's family must differ from the built-in's for this test"
    );
    let builtin = e.choose(&[Arc::from("inter")], 400, FontStyle::Normal);
    let families = [Arc::from(name.to_uppercase().as_str()), Arc::from("serif")];
    // Off, the family isn't found and `serif` stands for the built-in.
    assert_eq!(e.choose(&families, 400, FontStyle::Normal), builtin);
    e.set_system_fonts(true);
    let upright = e.choose(&families, 400, FontStyle::Normal);
    let italic = e.choose(&families, 400, FontStyle::Italic);
    assert_ne!(upright.font, builtin.font, "the installed face, not the built-in");
    assert!(!italic.synthetic_italic, "the installed italic face");
    assert_ne!(italic.font, upright.font);
    // Text in it lays out with its glyphs.
    let text = "Installed";
    let runs = [TextRun {
        features: Default::default(),
        line_height: None,
        range: 0..text.len(),
        font: upright.font,
        size: 16.0,
        style: 0,
        language: Default::default(),
        letter_spacing: 0.0,
        inline_box: None,
        vertical_align: VerticalAlign::default(),
        edges: [0.0; 2],
        spaces: Default::default(),
        spacing: Default::default(),
    }];
    let p = e.layout(text, &runs, &unwrapped());
    assert!(p.glyphs.iter().all(|g| g.font == upright.font && g.glyph != 0));
    // A list with nothing installed falls back to the built-in, and a family added by the host comes first.
    assert_eq!(e.choose(&[Arc::from("no such font")], 400, FontStyle::Normal), builtin);
    e.add_face(&name, INTER.to_vec(), FaceInfo::default()).unwrap();
    let added = e.choose(&families, 400, FontStyle::Normal);
    assert_ne!(added.font, upright.font);
    // Off again, installed faces aren't chosen.
    e.set_system_fonts(false);
    let still = e.choose(&families, 400, FontStyle::Normal);
    assert_eq!(e.drawn_as(still.font), e.drawn_as(added.font));
    assert!(
        e.choose(&families, 400, FontStyle::Italic).synthetic_italic,
        "the installed italic isn't chosen"
    );
}

/// On the machine's own fonts: characters the built-in lacks come from an installed fallback font, when one
/// has them (CI's Windows and Linux runners have CJK fonts; a machine without any skips the check).
#[test]
fn draws_what_the_built_in_lacks_from_installed_fonts() {
    let mut e = TextEngine::new();
    let text = "Ruin \u{4e2d}\u{6587} \u{2603}";
    let runs = run(&mut e, text, 16.0);
    let off = e.layout(text, &runs, &unwrapped());
    assert!(off.glyphs.iter().any(|g| g.glyph == 0), "the built-in lacks CJK");
    e.set_system_fonts(true);
    let runs = run(&mut e, text, 16.0);
    let on = e.layout(text, &runs, &unwrapped());
    let latin = on.glyphs[0];
    assert_ne!(latin.glyph, 0);
    let han = on.glyphs.iter().find(|g| g.cluster == 5).unwrap();
    if han.glyph == 0 {
        eprintln!("no installed fallback font has U+4E2D; not checked");
        return;
    }
    assert_ne!(han.font, runs[0].font);
    assert_ne!(han.font, e.instance(e.builtin, 400));
    // The fallback's glyph outlines like any other.
    assert!(!e.outline(han.font, han.glyph).is_empty());
}

#[test]
fn outlines_glyphs() {
    let mut e = TextEngine::new();
    let text = "o";
    let runs = run(&mut e, text, 16.0);
    let p = e.layout(text, &runs, &unwrapped());
    let g = p.glyphs[0];
    let o = e.outline(g.font, g.glyph);
    assert_eq!(o.len(), 2, "an o has an outer and an inner contour");
}

/// Glyphs of the engine's fonts, on another thread, outline what the engine outlines: at every weight (a
/// variable font's instances), and for fonts added after they were made, once passed on.
#[test]
fn glyphs_outline_what_the_engine_does() {
    let mut e = TextEngine::new();
    let text = "Wave";
    let runs = run(&mut e, text, 16.0);
    let regular = e.layout(text, &runs, &unwrapped()).glyphs.clone();
    let mut glyphs = e.glyphs();
    let heavy_font = e.instance(e.builtin, 900);
    assert_eq!(
        glyphs.fonts().len(),
        e.glyph_fonts().len() - 1,
        "the new weight isn't among them yet"
    );
    glyphs.add_fonts(&e.glyph_fonts()[glyphs.fonts().len()..]);
    let want: Vec<Outline> = regular
        .iter()
        .flat_map(|g| [e.outline(g.font, g.glyph), e.outline(heavy_font, g.glyph)])
        .collect();
    let got: Vec<Outline> = std::thread::spawn(move || {
        regular
            .iter()
            .flat_map(|g| [glyphs.outline(g.font, g.glyph), glyphs.outline(heavy_font, g.glyph)])
            .collect()
    })
    .join()
    .unwrap();
    assert_eq!(got, want);
    assert_ne!(want[0], want[1], "the weights differ");
}

#[test]
fn paragraph_direction_controls_neutrals_without_reversing_numbers() {
    let mut e = TextEngine::new();
    let text = "123!";
    let runs = run(&mut e, text, 16.0);
    for base_rtl in [Some(false), Some(true), None, Some(false), Some(true)] {
        for align in [TextAlign::Left, TextAlign::Right, TextAlign::Center] {
            let params = ParagraphParams {
                width: Some(180.0),
                base_rtl,
                align,
                ..unwrapped()
            };
            let p = e.layout(text, &runs, &params);
            let mut visual: Vec<_> = p.glyphs.iter().collect();
            visual.sort_by(|a, b| a.x.total_cmp(&b.x));
            let clusters: Vec<_> = visual.iter().map(|g| g.cluster).collect();
            assert_eq!(
                clusters,
                if base_rtl == Some(true) {
                    vec![3, 0, 1, 2]
                } else {
                    vec![0, 1, 2, 3]
                }
            );
            let line = &p.lines[0];
            let expected = match align {
                TextAlign::Left => 0.0,
                TextAlign::Right => 180.0 - line.width,
                _ => (180.0 - line.width) / 2.0,
            };
            assert!((line.x - expected).abs() < 0.001, "{params:?}");
            assert_eq!(p, TextEngine::new().layout_uncached(text, &runs, &params).0);
        }
    }
    assert_eq!(e.shaped.len(), 3, "direction is part of the shaping cache identity");
    e.forget(text, &runs, None, Some(true));
    assert_eq!(e.shaped.len(), 2, "forget only the requested direction");
}

#[test]
fn directional_wrapping_and_workers_match_the_owning_engine() {
    let mut e = TextEngine::new();
    for text in ["123!", "abc 123! def 456?", "אבג 123! xyz", "abc\nאבג 123!"] {
        let runs = run(&mut e, text, 16.0);
        for base_rtl in [None, Some(false), Some(true)] {
            for width in [None, Some(35.0), Some(180.0)] {
                for align in [TextAlign::Left, TextAlign::Right, TextAlign::Center] {
                    let params = ParagraphParams {
                        width,
                        wrap: true,
                        base_rtl,
                        align,
                        ..unwrapped()
                    };
                    let p = e.layout(text, &runs, &params);
                    assert_eq!(
                        p,
                        TextEngine::new().layout_uncached(text, &runs, &params).0,
                        "{text:?} {params:?}"
                    );
                    let (w, h) = e.measure(text, &runs, &params);
                    assert_eq!((w, h), (p.content_width, p.height));
                }
            }
            let mut direct = Paragraph::default();
            let accepted = e.unwrapped_into(text, &runs, None, base_rtl, &mut direct);
            let (fonts, workers) = e.workers(1);
            let mut worker = Paragraph::default();
            let worker_accepted = fonts.unwrapped_into(&mut workers[0], text, &runs[0], None, base_rtl, &mut worker);
            assert_eq!(accepted, worker_accepted);
            if accepted {
                assert_eq!(direct, worker);
            }
        }
    }
}

#[test]
fn preserved_space_policies_have_distinct_cached_widths_and_min_content() {
    let mut e = TextEngine::new();
    let text = "a   b  ";
    let mut runs = run(&mut e, text, 16.0);
    let normal = e.layout(text, &runs, &unwrapped());
    for spaces in [SpaceHandling::Preserve, SpaceHandling::BreakSpaces, SpaceHandling::Hang] {
        runs[0].spaces = spaces;
        for rtl in [Some(false), Some(true)] {
            let params = ParagraphParams {
                base_rtl: rtl,
                ..unwrapped()
            };
            let p = e.layout(text, &runs, &params);
            let fresh = TextEngine::new().layout_uncached(text, &runs, &params).0;
            assert_eq!(p, fresh);
            if spaces != SpaceHandling::Hang {
                assert!(p.content_width > normal.content_width);
                let advance: f32 = p.glyphs.iter().map(|g| g.advance).sum();
                assert!((p.content_width - advance).abs() < 0.001);
            }
            let min = e.min_content_width(text, &runs, None, rtl);
            assert_eq!(min, TextEngine::new().min_content_width(text, &runs, None, rtl));
            if spaces == SpaceHandling::BreakSpaces {
                let first: f32 = p.glyphs.iter().filter(|g| g.cluster < 2).map(|g| g.advance).sum();
                let last: f32 = p
                    .glyphs
                    .iter()
                    .filter(|g| (4..6).contains(&g.cluster))
                    .map(|g| g.advance)
                    .sum();
                let expected = first.max(last);
                assert!((min - expected).abs() < 0.001, "{rtl:?}: {min} != {expected}");
            }
        }
    }
}

#[test]
fn preserved_space_wrapping_and_workers_match_fresh_layout() {
    let mut e = TextEngine::new();
    for text in ["123  ", "a     b   ", "    ", "a  \nb   "] {
        let mut runs = run(&mut e, text, 16.0);
        for spaces in [SpaceHandling::Preserve, SpaceHandling::BreakSpaces] {
            runs[0].spaces = spaces;
            for rtl in [Some(false), Some(true)] {
                for width in [None, Some(10.0), Some(25.0), Some(100.0)] {
                    let params = ParagraphParams {
                        width,
                        wrap: true,
                        base_rtl: rtl,
                        break_words: BreakWords::Never,
                        ..unwrapped()
                    };
                    assert_eq!(
                        e.layout(text, &runs, &params),
                        TextEngine::new().layout_uncached(text, &runs, &params).0
                    );
                }
                let mut direct = Paragraph::default();
                let accepted = e.unwrapped_into(text, &runs, None, rtl, &mut direct);
                let (fonts, workers) = e.workers(1);
                let mut worker = Paragraph::default();
                let worker_accepted = fonts.unwrapped_into(&mut workers[0], text, &runs[0], None, rtl, &mut worker);
                assert_eq!(accepted, worker_accepted);
                if accepted {
                    assert_eq!(direct, worker);
                }
            }
        }
    }
}

/// Characters the built-in lacks come from the host's fallback fonts, in the order added, with or without the
/// machine's fonts, and text laid out before a fallback was added is laid out again with it.
#[test]
fn draws_what_the_built_in_lacks_from_the_hosts_fallbacks() {
    let arabic = include_bytes!("../../../ruin/fonts/NotoSansArabic.woff2");
    let hebrew = include_bytes!("../../../ruin/fonts/NotoSansHebrew.woff2");
    let mut e = TextEngine::new();
    let text = "Ruin \u{0645}\u{0631}\u{062d}\u{0628}\u{0627} \u{05e9}\u{05dc}\u{05d5}\u{05dd}";
    let runs = run(&mut e, text, 16.0);
    let before = e.layout(text, &runs, &unwrapped());
    assert!(
        before.glyphs.iter().any(|g| g.glyph == 0),
        "the built-in lacks Arabic and Hebrew"
    );
    assert!(!e.add_fallback_face(&FallbackFont::new(b"not a font".to_vec())));
    let arabic = FallbackFont::new(arabic.to_vec());
    assert_eq!(arabic.info.variable_weight, Some((100, 900)), "read from the font");
    assert!(e.add_fallback_face(&arabic));
    assert!(!e.add_fallback_face(&arabic), "added once");
    assert!(e.add_fallback_face(&FallbackFont::new(hebrew.to_vec())));
    let runs = run(&mut e, text, 16.0);
    let after = e.layout(text, &runs, &unwrapped());
    assert!(after.glyphs.iter().all(|g| g.glyph != 0), "every character has a glyph");
    let font_at = |cluster: usize| {
        after
            .glyphs
            .iter()
            .find(|g| g.cluster as usize == cluster)
            .unwrap()
            .font
    };
    let (latin, arabic, hebrew) = (font_at(0), font_at(5), font_at(text.find('\u{05e9}').unwrap()));
    assert_eq!(latin, runs[0].font);
    assert!(latin != arabic && arabic != hebrew && hebrew != latin);
    // Bold text's fallback is bold too.
    let bold = e.choose(&[Arc::from("inter")], 700, FontStyle::Normal).font;
    let runs = [TextRun {
        font: bold,
        ..runs[0].clone()
    }];
    let heavy = e.layout(text, &runs, &unwrapped());
    let heavy_arabic = heavy.glyphs.iter().find(|g| g.cluster == 5).unwrap().font;
    assert_ne!(heavy_arabic, arabic);
    assert_eq!(e.instance_of[heavy_arabic.0 as usize].1, 700);
    // The fallbacks aren't a family a page can name.
    assert_eq!(
        e.choose(&[Arc::from("")], 400, FontStyle::Normal),
        e.choose(&[Arc::from("inter")], 400, FontStyle::Normal)
    );
}

#[test]
fn a_familys_faces_for_some_characters_each_draw_theirs_and_the_built_in_the_rest() {
    let mut e = TextEngine::new();
    let builtin = e.choose(&[Arc::from("sans-serif")], 400, FontStyle::Normal).font;
    // Capitals from one face, lowercase from a newer one that also claims `b` and `C`, nothing for digits.
    e.add_face_for("split", INTER.to_vec(), FaceInfo::default(), &[(0x41, 0x5A)])
        .unwrap();
    e.add_face_for(
        "split",
        INTER.to_vec(),
        FaceInfo::default(),
        &[(0x61, 0x7A), (0x43, 0x43)],
    )
    .unwrap();
    // A face of the family at another weight isn't part of the same font.
    let bold = FaceInfo {
        weight: 700,
        ..FaceInfo::default()
    };
    e.add_face_for("split", INTER.to_vec(), bold, &[(0x30, 0x39)]).unwrap();
    let font = e.choose(&[Arc::from("split")], 400, FontStyle::Normal).font;
    let mut runs = run(&mut e, "", 16.0);
    let text = "ABCab1";
    runs[0].range = 0..text.len();
    runs[0].font = font;
    let p = e.layout(text, &runs, &unwrapped());
    let fonts: Vec<FontId> = p.glyphs.iter().map(|g| g.font).collect();
    let (lower, upper) = (fonts[3], fonts[0]);
    assert_eq!(font, lower, "the newest face is the font's own");
    assert_ne!(lower, upper);
    assert_ne!(upper, builtin);
    assert_eq!(
        fonts,
        [upper, upper, lower, lower, lower, builtin],
        "C is the newer face's; 1 is no face's"
    );
    assert!(p.glyphs.iter().all(|g| g.glyph != 0));
}

#[test]
fn a_face_for_some_characters_alone_leaves_the_rest_to_the_built_in() {
    let mut e = TextEngine::new();
    let builtin = e.choose(&[Arc::from("sans-serif")], 400, FontStyle::Normal).font;
    e.add_face_for("digits", INTER.to_vec(), FaceInfo::default(), &[(0x30, 0x39)])
        .unwrap();
    let font = e.choose(&[Arc::from("digits")], 400, FontStyle::Normal).font;
    let mut runs = run(&mut e, "", 16.0);
    runs[0].range = 0..4;
    runs[0].font = font;
    let p = e.layout("12ab", &runs, &unwrapped());
    let fonts: Vec<FontId> = p.glyphs.iter().map(|g| g.font).collect();
    assert_eq!(fonts, [font, font, builtin, builtin]);
}

#[test]
fn the_engine_caches_where_its_glyphs_ink_crosses_a_band() {
    let mut e = TextEngine::new();
    let runs = run(&mut e, "gx", 20.0);
    let p = e.layout("gx", &runs, &unwrapped());
    let (font, g, x) = (p.glyphs[0].font, p.glyphs[0].glyph, p.glyphs[1].glyph);
    let under = e.ink_crossings(font, g, -0.15, -0.1);
    assert_eq!(under.len(), 1, "g's descender: {under:?}");
    assert!(
        under[0][0] > 0.0 && under[0][1] < p.glyphs[0].advance / 20.0,
        "{under:?}"
    );
    assert!(Arc::ptr_eq(&under, &e.ink_crossings(font, g, -0.15, -0.1)));
    assert!(e.ink_crossings(font, x, -0.15, -0.1).is_empty());
}

/// Lines of one inline box, alike, are one paragraph; one of another size, or with text beside it, is its own.
#[test]
fn lines_of_one_box_alike_share_their_layout() {
    let mut e = TextEngine::new();
    let boxed = |e: &mut TextEngine, text: &str, width: f32| {
        let mut runs = run(e, text, 16.0);
        runs[0].range = 0..'\u{fffc}'.len_utf8();
        runs[0].inline_box = Some(Box::new(InlineBox {
            width,
            ascent: 20.0,
            descent: 6.0,
        }));
        e.unwrapped_fresh(text, &runs, None, Some(false), None).expect("a line")
    };
    let first = boxed(&mut e, "\u{fffc}", 80.0);
    assert!(Arc::ptr_eq(&first, &boxed(&mut e, "\u{fffc}", 80.0)));
    let wider = boxed(&mut e, "\u{fffc}", 90.0);
    assert_eq!((first.content_width, wider.content_width), (80.0, 90.0));
    assert!(!Arc::ptr_eq(&first, &boxed(&mut e, "\u{fffc} ", 80.0)));
    // The first is still kept beside the second, until enough others come.
    assert!(Arc::ptr_eq(&first, &boxed(&mut e, "\u{fffc}", 80.0)));
    for k in 0..BOXED {
        boxed(&mut e, "\u{fffc}", 100.0 + k as f32);
    }
    let again = boxed(&mut e, "\u{fffc}", 80.0);
    assert!(!Arc::ptr_eq(&first, &again));
    assert_eq!(first.glyphs, again.glyphs);
}
