//! Text spacing: indents, tabs, word spacing, justification, balanced lines, soft hyphens and white space kept.

use super::*;

const CSS: &str = "body { margin: 0 } div { font-size: 16px; line-height: 20px }";

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.05
}

fn text<'a>(p: &'a Page, s: &str) -> &'a TextLayout {
    p.result
        .texts
        .iter()
        .find(|t| t.content.text.as_str() == s)
        .unwrap_or_else(|| panic!("no text {s:?}"))
}

/// Where each line's first glyph is from its text's left, aligned.
fn starts(t: &TextLayout) -> Vec<f32> {
    let p = &t.paragraph;
    p.lines
        .iter()
        .map(|l| t.shift(l) + p.glyphs[l.glyphs.start].x)
        .collect()
}

#[test]
fn an_indent_moves_the_first_line_and_with_each_line_those_after_breaks() {
    let p = page(
        "<div>aa bb</div>",
        &format!("{CSS} div {{ text-indent: 30px }}"),
        fixed(400.0, 300.0),
    );
    assert!(close(starts(text(&p, "aa bb"))[0], 30.0));
    // Only a block's first line: not the text after a block in it.
    let p = page(
        "<div>aa<p>x</p>bb</div>",
        &format!("{CSS} div {{ text-indent: 30px }} p {{ margin: 0; text-indent: 0 }}"),
        fixed(400.0, 300.0),
    );
    assert!(close(starts(text(&p, "aa"))[0], 30.0));
    assert!(close(starts(text(&p, "bb"))[0], 0.0));
    let css = format!("{CSS} div {{ white-space: pre-line; text-indent: 2em each-line }}");
    let p = page("<div>aa\nbb</div>", &css, fixed(400.0, 300.0));
    let s = starts(text(&p, "aa\nbb"));
    assert!(close(s[0], 32.0) && close(s[1], 32.0), "{s:?}");
    // Wrapped lines aren't.
    let p = page(
        "<div>aaaa bbbb cccc dddd</div>",
        &format!("{CSS} div {{ width: 80px; text-indent: 10px }}"),
        fixed(400.0, 300.0),
    );
    let s = starts(text(&p, "aaaa bbbb cccc dddd"));
    assert!(s.len() > 1 && close(s[0], 10.0) && close(s[1], 0.0), "{s:?}");
}

#[test]
fn an_indent_counts_toward_the_min_and_max_content_width() {
    let plain = page("<span>aa bb</span>", CSS, fixed(400.0, 300.0));
    let w = text(&plain, "aa bb").paragraph.content_width;
    for (css, wider) in [("float: left", w + 40.0), ("float: left; width: min-content", 40.0)] {
        let p = page(
            "<div>aa bb</div>",
            &format!("{CSS} div {{ text-indent: 40px; {css} }}"),
            fixed(400.0, 300.0),
        );
        let t = text(&p, "aa bb");
        assert!(t.rect.w >= wider - 0.05, "{css}: {} vs {wider}", t.rect.w);
    }
}

/// A percentage is of the block's own width, beside a length or not, and nothing where the text decides that width.
#[test]
fn a_percentage_indents_by_the_blocks_width() {
    let first = |css: &str, html: &str| {
        let p = page(
            html,
            &format!("{CSS} div {{ width: 200px; {css} }}"),
            fixed(400.0, 300.0),
        );
        let t = p.result.texts.last().unwrap();
        (starts(t), t.rect.w)
    };
    let one = "<div>aa bb</div>";
    assert!(close(first("text-indent: 25%", one).0[0], 50.0));
    assert!(close(first("text-indent: calc(25% + 10px)", one).0[0], 60.0));
    assert!(close(first("text-indent: -10%", one).0[0], -20.0));
    let lines = first("text-indent: 25% each-line; white-space: pre-line", "<div>aa\nbb</div>").0;
    assert!(close(lines[0], 50.0) && close(lines[1], 50.0), "{lines:?}");
    let wrapped = first("text-indent: 50%", "<div>aaaaaaaa bbbbbbbb cccccccc dddddddd</div>").0;
    assert!(
        wrapped.len() > 1 && close(wrapped[0], 100.0) && close(wrapped[1], 0.0),
        "{wrapped:?}"
    );
    // From the right in a right-to-left paragraph.
    let plain = first("direction: rtl", one).0[0];
    assert!(close(first("direction: rtl; text-indent: 25%", one).0[0], plain - 50.0));
    // With the first line in a style of its own.
    let css = "text-indent: 25% } div::first-line { font-size: 20px";
    assert!(close(first(css, one).0[0], 50.0));
    // The width comes from the text without it.
    let plain = first("width: auto; float: left", one).1;
    assert!(close(first("width: auto; float: left; text-indent: 25%", one).1, plain));
}

/// A line pulled out of its box leaves it as wide as the others need: in all the room there is, in none and in some.
#[test]
fn a_box_is_no_narrower_than_the_lines_after_one_pulled_out() {
    let word = page("<span>bbbb</span>", CSS, fixed(400.0, 300.0));
    let w = text(&word, "bbbb").paragraph.content_width;
    for width in ["auto", "min-content", "max-content", "fit-content"] {
        for room in [400.0, 1.0] {
            let p = page(
                "<div>aa bbbb</div>",
                &format!("{CSS} div {{ text-indent: -400px; float: left; width: {width} }}"),
                fixed(room, 300.0),
            );
            let t = text(&p, "aa bbbb");
            assert!(close(t.rect.w, w), "{width} in {room}: {} vs {w}", t.rect.w);
        }
    }
}

#[test]
fn tabs_reach_their_stops() {
    let p = page(
        "<div>a\tb</div>",
        &format!("{CSS} div {{ white-space: pre; tab-size: 50px }}"),
        fixed(400.0, 300.0),
    );
    let t = text(&p, "a b");
    let b = t.paragraph.glyphs.iter().find(|g| g.cluster == 2).unwrap();
    assert!(close(b.x, 50.0), "{}", b.x);
    let eight = page(
        "<div>\tb</div>",
        &format!("{CSS} div {{ white-space: pre }}"),
        fixed(400.0, 300.0),
    );
    let four = page(
        "<div>\tb</div>",
        &format!("{CSS} div {{ white-space: pre; tab-size: 4 }}"),
        fixed(400.0, 300.0),
    );
    let x = |p: &Page| text(p, " b").paragraph.glyphs[1].x;
    assert!(close(x(&eight), 2.0 * x(&four)) && x(&four) > 10.0);
}

#[test]
fn word_spacing_widens_spaces() {
    let plain = page("<div>a b c</div>", CSS, fixed(400.0, 300.0));
    let spaced = page(
        "<div>a b c</div>",
        &format!("{CSS} div {{ word-spacing: 0.5em }}"),
        fixed(400.0, 300.0),
    );
    let w = |p: &Page| text(p, "a b c").paragraph.content_width;
    assert!(close(w(&spaced), w(&plain) + 16.0));
}

#[test]
fn justified_lines_fill_the_block_but_the_last() {
    let css = format!("{CSS} div {{ width: 100px; text-align: justify }}");
    let p = page("<div>aa bb cc dd ee ff gg hh ii</div>", &css, fixed(400.0, 300.0));
    let t = text(&p, "aa bb cc dd ee ff gg hh ii");
    let lines = &t.paragraph.lines;
    assert!(lines.len() > 1);
    let end = |l: &Line| t.shift(l) + l.x + l.width;
    assert!(close(end(&lines[0]), 100.0), "{}", end(&lines[0]));
    assert!(end(lines.last().unwrap()) < 99.0);
    let p = page(
        "<div>aa bb cc dd ee ff gg hh ii</div>",
        &format!("{css} div {{ text-align-last: right }}"),
        fixed(400.0, 300.0),
    );
    let t = text(&p, "aa bb cc dd ee ff gg hh ii");
    let last = t.paragraph.lines.last().unwrap();
    assert!(close(t.shift(last) + last.x + last.width, 100.0));
}

#[test]
fn balanced_lines_are_near_the_same_width() {
    let html = "<div>aaaa bbbb cccc dddd eeee ffff gggg</div>";
    let auto = page(html, &format!("{CSS} div {{ width: 200px }}"), fixed(400.0, 300.0));
    let balanced = page(
        html,
        &format!("{CSS} div {{ width: 200px; text-wrap: balance }}"),
        fixed(400.0, 300.0),
    );
    let gap = |p: &Page| {
        let l = &text(p, "aaaa bbbb cccc dddd eeee ffff gggg").paragraph.lines;
        assert_eq!(l.len(), 2);
        (l[0].width - l[1].width).abs()
    };
    assert!(gap(&balanced) < gap(&auto) && gap(&balanced) < 40.0);
}

/// Text whose long words may be broken is balanced between words: one that fits its box stays whole.
#[test]
fn balancing_breaks_no_word_that_fits() {
    for wrap in [
        "overflow-wrap: anywhere",
        "overflow-wrap: break-word",
        "word-break: break-word",
    ] {
        for (words, style) in [
            ("aa bbbbbbbbbb cc", "balance"),
            ("bbbbbbbbbb cc", "balance"),
            ("aaaa bbbbbbbbbb cc", "pretty"),
        ] {
            let css = format!("{CSS} div {{ width: 100px; text-wrap: {style}; {wrap} }}");
            let p = page(&format!("<div>{words}</div>"), &css, fixed(400.0, 300.0));
            let lines = &text(&p, words).paragraph.lines;
            assert!(lines.len() > 1, "{words}");
            for l in lines {
                let end = l.range.end;
                assert!(
                    end == words.len() || words[..end].ends_with(' ') || words[end..].starts_with(' '),
                    "{style}, {wrap}: {:?}",
                    &words[l.range.clone()]
                );
            }
        }
    }
    // One too wide for it is broken where it fills its line.
    let css = |style| format!("{CSS} div {{ width: 60px; text-wrap: {style}; overflow-wrap: anywhere }}");
    let lines = |style| {
        let p = page("<div>aa bbbbbbbbbbbbbbbb</div>", &css(style), fixed(400.0, 300.0));
        let lines = &text(&p, "aa bbbbbbbbbbbbbbbb").paragraph.lines;
        lines.iter().map(|l| l.range.clone()).collect::<Vec<_>>()
    };
    assert_eq!(lines("balance"), lines("wrap"));
}

#[test]
fn a_line_broken_at_a_soft_hyphen_shows_one_unless_hyphens_are_none() {
    let css = format!("{CSS} div {{ width: 60px }}");
    let p = page("<div>aaaa&shy;bbbb</div>", &css, fixed(400.0, 300.0));
    let t = text(&p, "aaaa\u{ad}bbbb");
    assert_eq!(t.paragraph.lines.len(), 2);
    let shy = t.paragraph.glyphs.iter().find(|g| g.cluster == 4).unwrap();
    assert!(shy.advance > 1.0);
    let p = page(
        "<div>aaaa&shy;bbbb</div>",
        &format!("{css} div {{ hyphens: none }}"),
        fixed(400.0, 300.0),
    );
    assert_eq!(text(&p, "aaaa\u{34f}bbbb").paragraph.lines.len(), 1);
}

#[test]
fn white_space_longhands_keep_and_wrap_as_they_say() {
    for (css, expected, lines) in [
        ("white-space-collapse: discard", "abc", 1),
        ("white-space-collapse: preserve-spaces", "a  b c", 1),
        ("white-space: preserve nowrap", "a  b\nc", 2),
        ("white-space: pre; text-wrap-mode: wrap", "a  b\nc", 2),
        ("text-wrap: nowrap", "a b c", 1),
    ] {
        let p = page(
            "<div>a  b\nc</div>",
            &format!("{CSS} div {{ {css} }}"),
            fixed(400.0, 300.0),
        );
        let t = &p.result.texts[0];
        assert_eq!(t.content.text, expected, "{css}");
        assert_eq!(t.paragraph.lines.len(), lines, "{css}");
    }
    // `nowrap` keeps text on one line however narrow.
    let p = page(
        "<div>aa bb cc</div>",
        &format!("{CSS} div {{ width: 10px; text-wrap-mode: nowrap }}"),
        fixed(400.0, 300.0),
    );
    assert_eq!(p.result.texts[0].paragraph.lines.len(), 1);
}

#[test]
fn vertical_text_is_indented_along_its_lines() {
    let p = page(
        "<div>aa bb</div>",
        &format!("{CSS} div {{ writing-mode: vertical-rl; text-indent: 30px; height: 300px }}"),
        fixed(400.0, 300.0),
    );
    let t = text(&p, "aa bb");
    assert!(close(t.paragraph.glyphs[0].x, 30.0), "{}", t.paragraph.glyphs[0].x);
}
