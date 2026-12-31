
use super::*;

#[test]
fn marks_skip_spaces_and_punctuation() {
    for c in ['a', '字', 'あ', '1', '$', '★'] {
        assert!(takes_mark(c), "{c}");
    }
    for c in [' ', '\u{3000}', '、', '。', '「', '!', '.', '\u{200b}', '\n', '—'] {
        assert!(!takes_mark(c), "{c:?}");
    }
}

#[test]
fn underlines_go_where_their_position_and_offset_say() {
    let m = Placing {
        under: -2.0,
        thickness: 1.0,
        ascent: 14.0,
        descent: 4.0,
    };
    let mut d = Decoration {
        style: DecorationStyle::Solid,
        color: Color::BLACK,
        thickness: None,
        font: None,
        offset: None,
        position: Default::default(),
        skip_ink: SkipInk::Auto,
    };
    assert_eq!(line_top(0, &d, 2.0, &m, false), 1.5);
    assert_eq!(line_top(0, &d, 6.0, &m, false), 1.5);
    d.offset = Some(3.0);
    assert_eq!(line_top(0, &d, 2.0, &m, false), 3.0);
    d.position.metric = UnderlineMetric::Under;
    assert_eq!(line_top(0, &d, 2.0, &m, false), 7.0);
    d.position.metric = UnderlineMetric::FromFont;
    assert_eq!(line_top(0, &d, 2.0, &m, false), 4.5);
    // Right of vertical text: on the over side, its offset outward.
    d.position.side = UnderlineSide::Right;
    assert_eq!(line_top(0, &d, 2.0, &m, true), -19.0);
    assert_eq!(line_top(1, &d, 2.0, &m, true), 2.0);
    assert_eq!(line_top(1, &d, 2.0, &m, false), -14.0);
}
