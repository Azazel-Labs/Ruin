use super::*;

fn wrapped(width: f32) -> ParagraphParams {
    ParagraphParams {
        width: Some(width),
        wrap: true,
        ..unwrapped()
    }
}

#[test]
#[cfg(feature = "word-breaks")]
fn automatic_and_explicit_thai_breaks_agree_on_the_widest_word() {
    let mut e = TextEngine::new();
    let width = |e: &mut TextEngine, text: &str, manual: bool| {
        let mut runs = run(e, text, 32.0);
        runs[0].spacing.breaking = Breaking::default().manual(manual);
        let p = e.layout_uncached(text, &runs, &unwrapped()).0;
        let widest = widest_word(text, &runs, &p).unwrap();
        let narrowest = e.min_content_width(text, &runs, None, None);
        assert!((widest - narrowest).abs() < 0.01, "{text}");
        widest
    };
    let normal = width(&mut e, "กรุงเทพคือสวยงาม", false);
    let marked = "กรุงเทพ\u{200b}คือ\u{200b}สวยงาม";
    let manual = width(&mut e, marked, true);
    assert!((normal - manual).abs() < 0.01);
    assert!((width(&mut e, marked, false) - manual).abs() < 0.01);
    for term in ["โรงเรียน", "มหาวิทยาลัย", "เชียงใหม่", "โทรศัพท์", "ดอกไม้"]
    {
        let automatic = width(&mut e, term, false);
        let kept = width(&mut e, term, true);
        assert!((automatic - kept).abs() < 0.01, "{term}: {automatic} {kept}");
    }
    assert!(width(&mut e, "กรุง\u{200b}เทพ", false) < width(&mut e, "กรุงเทพ", false));
}

#[test]
fn manual_words_have_the_same_minimum_width_as_their_wrapped_lines() {
    let mut e = TextEngine::new();
    for text in ["ภาษาไทย", "ภาษา\u{200b}ไทย", "ภาษาไทย abc", "ภาษา ไทย", "中文"]
    {
        let mut runs = run(&mut e, text, 20.0);
        runs[0].spacing.breaking = Breaking::default().manual(true);
        let p = e.layout_uncached(text, &runs, &unwrapped()).0;
        let widest = widest_word(text, &runs, &p).unwrap();
        let narrowest = e.min_content_width(text, &runs, None, None);
        assert!((widest - narrowest).abs() < 0.01, "{text}: {widest} {narrowest}");
        if text == "ภาษาไทย" {
            assert!((widest - p.content_width).abs() < 0.01);
        }
    }
}

#[test]
fn word_spacing_widens_each_word_separator() {
    let mut e = TextEngine::new();
    let text = "a b c";
    let plain = run(&mut e, text, 16.0);
    let plain = e.layout(text, &plain, &unwrapped());
    let mut runs = run(&mut e, text, 16.0);
    runs[0].spacing.word = 10.0;
    let spaced = e.layout(text, &runs, &unwrapped());
    assert!((spaced.content_width - plain.content_width - 20.0).abs() < 0.01);
    // The letters keep their advances; the last moved by both spaces' extra.
    let x = |p: &Paragraph| p.glyphs.last().unwrap().x;
    assert!((x(&spaced) - x(&plain) - 20.0).abs() < 0.01);
    assert_eq!(spaced, e.layout_uncached(text, &runs, &unwrapped()).0);
}

#[test]
fn tabs_reach_their_next_stop() {
    let mut e = TextEngine::new();
    let text = "a b";
    let mut runs = run(&mut e, text, 16.0);
    let font = runs[0].font;
    runs[0].range = 0..1;
    let mut tab = runs[0].clone();
    tab.range = 1..2;
    tab.spacing.tab = Some(TabSize::Px(40.0));
    let mut rest = runs[0].clone();
    rest.range = 2..3;
    runs.extend([tab, rest]);
    let p = e.layout(text, &runs, &unwrapped());
    let b = p.glyphs.iter().find(|g| g.cluster == 2).unwrap();
    assert!((b.x - 40.0).abs() < 0.01, "b at the first stop: {}", b.x);
    assert_eq!(p.glyphs[2].font, font);
    // A stop less than half a ch away is skipped.
    runs[2].spacing.tab = None;
    runs[1].spacing.tab = Some(TabSize::Px(p.glyphs[0].advance + 1.0));
    let p = e.layout(text, &runs, &unwrapped());
    let b = p.glyphs.iter().find(|g| g.cluster == 2).unwrap();
    assert!((b.x - 2.0 * (p.glyphs[0].advance + 1.0)).abs() < 0.01, "{}", b.x);
    assert!((p.content_width - b.x - b.advance).abs() < 0.01);
}

#[test]
fn a_line_broken_at_a_soft_hyphen_ends_with_a_hyphen() {
    let mut e = TextEngine::new();
    let text = "aaaa\u{ad}bbbb";
    let mut runs = run(&mut e, text, 16.0);
    let whole = e.layout(text, &runs, &unwrapped()).content_width;
    let width = 0.75 * whole;
    // Not shown with no hyphen to show.
    let p = e.layout(text, &runs, &wrapped(width));
    assert_eq!(p.lines.len(), 2);
    runs[0].spacing.hyphen = Some('\u{2010}');
    let p = e.layout(text, &runs, &wrapped(width));
    assert_eq!(p.lines.len(), 2);
    let shy = p
        .glyphs
        .iter()
        .find(|g| g.cluster == 4)
        .expect("the soft hyphen's glyph");
    assert!(shy.advance > 1.0, "shown as a hyphen: {shy:?}");
    assert!(p.lines[0].width <= width + 1e-3);
    assert!((p.lines[0].width - (shy.x + shy.advance)).abs() < 0.01);
    // Unbroken, it's nothing.
    let p = e.layout(text, &runs, &unwrapped());
    assert!(p.glyphs.iter().all(|g| g.cluster != 4 || g.advance == 0.0));
    // Its min-content width is the wider part with its hyphen.
    let min = e.min_content_width(text, &runs, None, None);
    assert!(min < whole && min > 0.5 * whole, "{min} of {whole}");
}

#[test]
fn justified_lines_fill_their_width_but_the_last() {
    let mut e = TextEngine::new();
    let text = "aa bb cc dd ee ff gg hh";
    let runs = run(&mut e, text, 16.0);
    let whole = e.layout(text, &runs, &unwrapped()).content_width;
    let width = 0.6 * whole;
    let justify = |last, by| {
        TextAlign::Justify(Justify {
            lines: LineAlign::Justify,
            last,
            start: LineAlign::Left,
            by,
        })
    };
    for (last, by) in [
        (LineAlign::Left, JustifyBy::Auto),
        (LineAlign::Right, JustifyBy::Words),
        (LineAlign::Justify, JustifyBy::Characters),
    ] {
        let params = ParagraphParams {
            align: justify(last, by),
            ..wrapped(width)
        };
        let p = e.layout(text, &runs, &params);
        assert_eq!(p, e.layout_uncached(text, &runs, &params).0);
        let (first, end) = (&p.lines[0], p.lines.last().unwrap());
        assert!(p.lines.len() == 2);
        assert!(first.x.abs() < 0.01 && (first.width - width).abs() < 0.01, "{first:?}");
        match last {
            LineAlign::Left => assert!(end.x.abs() < 0.01 && end.width < width - 1.0),
            LineAlign::Right => assert!((end.x + end.width - width).abs() < 0.01),
            _ => assert!((end.width - width).abs() < 0.01),
        }
        let (unaligned, still) = e.layout_unaligned(text, &runs, &params);
        assert_eq!(still, TextAlign::Left);
        assert_eq!(unaligned.lines, p.lines);
    }
}

#[test]
fn balanced_lines_are_near_the_same_width() {
    let mut e = TextEngine::new();
    let text = "aaaa bbbb cccc dddd eeee ffff gggg";
    let runs = run(&mut e, text, 16.0);
    let whole = e.layout(text, &runs, &unwrapped()).content_width;
    let width = 0.8 * whole;
    let auto = e.layout(text, &runs, &wrapped(width));
    assert_eq!(auto.lines.len(), 2);
    let params = ParagraphParams {
        wrap_style: WrapStyle::Balance,
        ..wrapped(width)
    };
    let p = e.layout(text, &runs, &params);
    assert_eq!(p, e.layout_uncached(text, &runs, &params).0);
    assert_eq!(p.lines.len(), 2);
    let gap = |p: &Paragraph| (p.lines[0].width - p.lines[1].width).abs();
    assert!(
        gap(&p) < gap(&auto) && gap(&p) < 0.2 * whole,
        "{} {}",
        gap(&p),
        gap(&auto)
    );
    // Sized as it was.
    assert_eq!(p.content_width, auto.content_width);
}

#[test]
fn a_pretty_last_line_has_two_words() {
    let mut e = TextEngine::new();
    let text = "aaaa bbbb cccc dddd eeee ffff gggg hh";
    let runs = run(&mut e, text, 16.0);
    let upto = e
        .layout("aaaa bbbb cccc dddd eeee ffff gggg", &runs, &unwrapped())
        .content_width;
    let width = upto + 1.0;
    let auto = e.layout(text, &runs, &wrapped(width));
    assert_eq!(auto.lines.len(), 2);
    assert_eq!(&text[auto.lines[1].range.clone()], "hh");
    let params = ParagraphParams {
        wrap_style: WrapStyle::Pretty,
        ..wrapped(width)
    };
    let p = e.layout(text, &runs, &params);
    assert_eq!(p.lines.len(), 2);
    assert_eq!(&text[p.lines[1].range.clone()], "gggg hh");
}

#[test]
fn an_indent_counts_toward_the_min_content_width() {
    let mut e = TextEngine::new();
    let text = "aa bb";
    let mut runs = run(&mut e, text, 16.0);
    let plain = e.min_content_width(text, &runs, None, None);
    runs[0].edges[0] = 30.0;
    let indented = e.min_content_width(text, &runs, None, None);
    assert!(
        indented > 30.0 + 0.5 * plain && indented <= 30.0 + plain + 0.01,
        "{indented} {plain}"
    );
}

/// Text said to break at its spaces alone does, by the line breaking rules, in every order its characters come in.
#[test]
fn text_that_breaks_at_spaces_breaks_nowhere_else() {
    let kinds = b"a1 .,:%";
    let mut quick = 0;
    for len in 1..=6u32 {
        for n in 0..kinds.len().pow(len) {
            let text: String = (0..len)
                .map(|i| kinds[n / kinds.len().pow(i) % kinds.len()] as char)
                .collect();
            let Some(inside) = words::breaks_at_spaces(text.as_bytes()) else {
                continue;
            };
            quick += 1;
            let bytes = text.as_bytes();
            let spaces = (1..bytes.len()).filter(|&at| bytes[at - 1] == b' ' && bytes[at] != b' ');
            assert_eq!(inside, spaces.clone().next().is_some(), "{text:?}");
            for (words, strictness) in [
                (WordBreaking::Normal, Strictness::Strict),
                (WordBreaking::Normal, Strictness::Loose),
                (WordBreaking::KeepAll, Strictness::Strict),
            ] {
                let breaking = LineBreaking {
                    strictness,
                    words,
                    chinese_or_japanese: strictness == Strictness::Loose,
                };
                let breaks = line_breaks(&text, breaking).map(|(at, _)| at);
                assert!(breaks.eq(spaces.clone().chain([text.len()])), "{text:?} {breaking:?}");
            }
        }
    }
    assert!(quick > 1000, "{quick}");
}

/// The widest word of plain text, whose breaks aren't looked for, is what its breaks say, as other text's is.
#[test]
fn the_widest_word_of_plain_text_is_as_wide_as_its_lines_get() {
    let mut e = TextEngine::new();
    let texts = [
        "one",
        "one two",
        "Item 12",
        " lead",
        "trail  ",
        "a  bb   ccc dd",
        "x1 y22 z333",
        "  ",
        "",
        "well-known fact",
        "a/b c.d",
        "1,234 apples",
        "no\u{a0}break here",
        // Their words, with the feature `word-breaks`, and all of it without.
        "ภาษาไทยเขียนติดกัน",
        "ພາສາລາວຂຽນຕິດກັນ",
        "ភាសាខ្មែរសរសេរជាប់គ្នា",
        "မြန်မာဘာသာစကား",
        "Ruin ทดสอบ, ok",
    ];
    for text in texts {
        let runs = run(&mut e, text, 20.0);
        let p = e.layout_uncached(text, &runs, &unwrapped()).0;
        let widest = widest_word(text, &runs, &p).expect("left to right");
        let narrowest = e.min_content_width(text, &runs, None, None);
        assert!((widest - narrowest).abs() < 0.01, "{text:?}: {widest} {narrowest}");
    }
}
