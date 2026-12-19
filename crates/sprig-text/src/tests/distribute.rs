use super::*;

/// Where each glyph of `p`'s first line starts, after its line's shift in `width` as `align` has it.
fn starts(p: &Paragraph, width: f32, align: TextAlign) -> Vec<f32> {
    let line = &p.lines[0];
    let shift = line.shift(width, align);
    p.glyphs[line.glyphs.clone()].iter().map(|g| shift + g.x).collect()
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

#[test]
fn distributed_text_spreads_at_its_spaces() {
    let mut engine = TextEngine::new();
    let text = "a b c";
    let runs = run(&mut engine, text, 16.0);
    let laid = |engine: &mut TextEngine, align| {
        let params = ParagraphParams {
            width: Some(200.0),
            align,
            ..unwrapped()
        };
        let (p, still) = engine.layout_unaligned(text, &runs, &params);
        let fresh = engine.layout_uncached(text, &runs, &params).0;
        assert_eq!(still, TextAlign::Left, "{align:?} comes back spread");
        assert_eq!(
            starts(&p, 200.0, still),
            starts(&fresh, 200.0, TextAlign::Left),
            "{align:?}"
        );
        p
    };
    let left = laid(&mut engine, TextAlign::Left);
    let natural = starts(&left, 200.0, TextAlign::Left);
    let last = |p: &Paragraph| p.glyphs.last().unwrap().advance;
    let extra = 200.0 - left.lines[0].width;
    // The glyphs after each of the two spaces move by a share of the room left: all of it between them, or half
    // a share at each end too.
    let between = starts(&laid(&mut engine, TextAlign::SpaceBetween), 200.0, TextAlign::Left);
    assert!(close(between[0], 0.0));
    assert!(close(between[4] + last(&left), 200.0), "{between:?}");
    assert!(close(between[2] - natural[2], extra / 2.0), "{between:?}");
    let around = starts(&laid(&mut engine, TextAlign::SpaceAround), 200.0, TextAlign::Left);
    let share = extra / 3.0;
    assert!(close(around[0], share / 2.0), "{around:?}");
    assert!(close(around[2] - natural[2], 1.5 * share), "{around:?}");
    assert!(close(200.0 - around[4] - last(&left), share / 2.0), "{around:?}");
}

#[test]
fn distributed_text_with_no_opportunities_is_centered() {
    let mut engine = TextEngine::new();
    let text = "abc";
    let runs = run(&mut engine, text, 16.0);
    for align in [TextAlign::SpaceBetween, TextAlign::SpaceAround] {
        let params = ParagraphParams {
            width: Some(100.0),
            align,
            ..unwrapped()
        };
        let (p, still) = engine.layout_unaligned(text, &runs, &params);
        let line = &p.lines[0];
        let centered = (100.0 - line.width) / 2.0;
        assert!(close(starts(&p, 100.0, still)[0], centered), "{align:?}");
    }
}

#[test]
fn cjk_characters_each_take_a_share() {
    let mut engine = TextEngine::new();
    let text = "漢字か";
    let runs = run(&mut engine, text, 16.0);
    let params = ParagraphParams {
        width: Some(200.0),
        align: TextAlign::SpaceBetween,
        ..unwrapped()
    };
    let (p, still) = engine.layout_unaligned(text, &runs, &params);
    let at = starts(&p, 200.0, still);
    assert_eq!(at.len(), 3);
    assert!(close(at[0], 0.0));
    let advance = p.glyphs.last().unwrap().advance;
    assert!(close(at[2] + advance, 200.0), "{at:?}");
}
