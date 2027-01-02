use super::*;
use crate::document::FocusFrom;
use crate::paint::Paint;
use crate::style::values::Color;

/// The rects the page fills in `color`.
fn fills(doc: &Document, color: u32) -> Vec<Rect> {
    doc.current()
        .unwrap()
        .display_list
        .flattened()
        .cmds
        .iter()
        .filter_map(|cmd| match cmd {
            Cmd::Fill {
                shape,
                paint: Paint::Solid(c),
                ..
            } if *c == Color::from_hex(color) => Some(shape.rect),
            _ => None,
        })
        .collect()
}

/// The glyphs drawn in `color`, at their place on the page, and their size.
fn glyphs(doc: &Document, color: u32) -> Vec<(f32, f32, f32)> {
    let list = doc.current().unwrap().display_list.flattened();
    list.cmds
        .iter()
        .filter_map(|cmd| match cmd {
            Cmd::Glyphs {
                size,
                color: c,
                origin,
                glyphs,
                ..
            } if *c == Color::from_hex(color) => Some(
                list.run(*glyphs)
                    .iter()
                    .map(|g| (origin[0] + g.x, origin[1] + g.y, *size))
                    .collect::<Vec<_>>(),
            ),
            _ => None,
        })
        .flatten()
        .collect()
}

fn page(body: &str) -> Document {
    let html = format!(
        "<html><head><style>body {{ margin: 0; font: 20px sans-serif }}</style></head><body>{body}</body></html>"
    );
    let mut doc = Document::from_html("text-decor.html", &html);
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc
}

fn underline_top(css: &str) -> f32 {
    let doc = page(&format!(
        "<div style='text-decoration: underline #ff0000; text-decoration-skip-ink: none; {css}'>Hx</div>"
    ));
    let lines = fills(&doc, 0xff0000);
    assert_eq!(lines.len(), 1, "{css}: {lines:?}");
    lines[0].y
}

#[test]
fn underlines_are_placed_by_their_offset_and_position() {
    let auto = underline_top("");
    let zero = underline_top("text-underline-offset: 0");
    let five = underline_top("text-underline-offset: 5px");
    // From the baseline, down.
    assert_eq!(five - zero, 5.0);
    assert!(zero < auto, "the font puts it under the baseline: {zero} {auto}");
    assert_eq!(underline_top("text-underline-offset: 25%"), five);
    assert_eq!(underline_top("text-underline-offset: 0.25em"), five);
    // Under the descenders.
    let under = underline_top("text-underline-position: under");
    assert!(under > auto, "{under} {auto}");
    assert_eq!(
        underline_top("text-underline-position: under; text-underline-offset: 2px"),
        under + 2.0
    );
    // Left and right alone are auto across the page.
    assert_eq!(underline_top("text-underline-position: right"), auto);
    let from_font = underline_top("text-underline-position: from-font");
    assert!((from_font - auto).abs() <= 1.0, "{from_font} {auto}");
}

#[test]
fn an_underline_on_the_right_of_vertical_text_is_on_its_over_side() {
    let at = |position: &str| {
        let doc = page(&format!(
            "<div style='writing-mode: vertical-rl; height: 200px; text-decoration: underline #ff0000; \
             text-decoration-skip-ink: none; text-underline-position: {position}'>Hx</div>"
        ));
        let lines = fills(&doc, 0xff0000);
        assert_eq!(lines.len(), 1, "{lines:?}");
        lines[0]
    };
    // Drawn across and turned onto the page: the over side, turned to the right, is up in the paragraph.
    let (left, right) = (at("left"), at("right"));
    assert!(right.y + 10.0 < left.y, "{left:?} {right:?}");
    assert_eq!(at("auto"), left);
}

#[test]
fn underlines_skip_the_ink_of_descenders() {
    let lines = |skip: &str| {
        let doc = page(&format!(
            "<div style='text-decoration: underline #ff0000 2px; text-decoration-skip-ink: {skip}'>gyp xx</div>"
        ));
        fills(&doc, 0xff0000)
    };
    let whole = lines("none");
    assert_eq!(whole.len(), 1);
    let skipped = lines("auto");
    assert!(skipped.len() >= 2, "{skipped:?}");
    assert_eq!(lines("all"), skipped);
    // The pieces are along the line, in order, with gaps, and end where it does past the last descender.
    assert!(skipped.windows(2).all(|w| w[0].x + w[0].w < w[1].x));
    let drawn: f32 = skipped.iter().map(|r| r.w).sum();
    assert!(drawn < whole[0].w - 10.0, "{skipped:?} {whole:?}");
    let last = skipped.last().unwrap();
    assert!((last.x + last.w - (whole[0].x + whole[0].w)).abs() < 0.01);
    // A line through the text, and a wavy line, don't skip.
    let doc = page("<div style='text-decoration: line-through #ff0000 2px'>gyp</div>");
    assert_eq!(fills(&doc, 0xff0000).len(), 1);
}

#[test]
fn emphasis_marks_go_over_each_character_but_spaces_and_punctuation() {
    let doc = page("<div style='text-emphasis: filled #0000ff'>ab c.</div>");
    let text = glyphs(&doc, 0x000000);
    let marks = glyphs(&doc, 0x0000ff);
    assert_eq!(marks.len(), 3, "{marks:?}");
    assert!(
        marks.iter().all(|m| m.2 == 10.0 && m.1 < text[0].1 - 10.0),
        "{marks:?} {text:?}"
    );
    // Each centered on its character: in order, the third past the space.
    assert!(marks[0].0 < marks[1].0 && marks[1].0 < marks[2].0);
    assert!(marks[0].0 > text[0].0 && marks[2].0 > text[3].0);
    // Under, below the text.
    let doc = page("<div style='text-emphasis: open triangle #0000ff; text-emphasis-position: under'>ab</div>");
    let marks = glyphs(&doc, 0x0000ff);
    assert_eq!(marks.len(), 2);
    assert!(marks.iter().all(|m| m.1 > text[0].1 + 5.0), "{marks:?}");
    // In the text's color unless one is given; a string's first character.
    let doc = page("<div style='color: #00ff00; text-emphasis-style: \"*x\"'>ab</div>");
    assert_eq!(glyphs(&doc, 0x00ff00).len(), 4);
}

/// CSS Text Decoration 3 positions a mark like a centered ruby annotation. Use a font
/// whose ascent and descent together differ from the nominal font size.
#[test]
fn upright_emphasis_marks_share_the_ruby_annotation_position() {
    for mode in ["vertical-rl", "vertical-lr"] {
        for (side, ruby) in [("right", "over"), ("left", "under")] {
            let style = format!("writing-mode:{mode};height:150px;line-height:5;text-orientation:upright");
            let marks = page(&format!(
                "<div style='{style};text-emphasis:circle #0000ff;text-emphasis-position:over {side}'>&#x5b57;</div>"
            ));
            let reference = page(&format!(
                "<div style='{style};ruby-position:{ruby}'><ruby>&#x5b57;<rt style='color:#0000ff'>&#x25cf;</rt></ruby></div>"
            ));
            let (a, b) = (glyphs(&marks, 0x0000ff), glyphs(&reference, 0x0000ff));
            assert_eq!((a.len(), b.len()), (1, 1));
            assert!((a[0].0 - b[0].0).abs() < 0.001, "{mode} {side}: {a:?} {b:?}");
        }
    }
}

#[test]
fn vertical_text_has_its_marks_upright_on_the_right() {
    let at = |position: &str| {
        let doc = page(&format!(
            "<div style='writing-mode: vertical-rl; height: 200px; text-emphasis: dot #0000ff; \
             text-emphasis-position: {position}'>ab</div>"
        ));
        let text = glyphs(&doc, 0x000000);
        let marks = glyphs(&doc, 0x0000ff);
        assert_eq!(marks.len(), 2, "{marks:?}");
        // Down the line, one under the other.
        assert!(marks[1].1 > marks[0].1);
        (marks[0].0, text)
    };
    let (right, _) = at("over right");
    let (left, _) = at("over left");
    assert!(right > left + 15.0, "{right} {left}");
}

#[test]
fn the_caret_is_in_its_fields_caret_color() {
    let html = "<html><head><style>body { margin: 0 } input { caret-color: #00ff00; color: #ff0000 } \
                #b { caret-color: auto; color: #0000ff }</style></head>\
                <body><input id='a' value='hi'><input id='b' value='hi'></body></html>";
    let mut doc = Document::from_html("caret.html", html);
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let a = doc.element_by_id("a").unwrap();
    step(&mut doc, |d| _ = d.focus(User::FIRST, Some(a), FocusFrom::Keyboard));
    let caret = fills(&doc, 0x00ff00);
    assert_eq!(caret.len(), 1, "{caret:?}");
    assert_eq!(caret[0].w, 1.0);
    // Changed while it's shown.
    step(&mut doc, |d| _ = d.set_attr(a, "style", Some("caret-color: #ffff00")));
    assert_eq!(fills(&doc, 0xffff00).len(), 1);
    // Auto is the text's color.
    let b = doc.element_by_id("b").unwrap();
    step(&mut doc, |d| _ = d.focus(User::FIRST, Some(b), FocusFrom::Keyboard));
    assert!(fills(&doc, 0x0000ff).iter().any(|r| r.w == 1.0));
    assert!(fills(&doc, 0x00ff00).is_empty());
}

#[test]
fn changing_decoration_placement_and_marks_draws_what_a_fresh_frame_does() {
    let html = "<html><head><style>body { margin: 0; font: 20px sans-serif } \
                #t { text-decoration: underline overline dotted #ff0000 2px }</style></head>\
                <body><p id='t'>gyp <b id='b'>jumpy</b></p><p id='v' style='writing-mode: vertical-rl; height: 100px'>gy字</p></body></html>";
    let mut doc = Document::from_html("text-decor-live.html", html);
    doc.update(viewport());
    let t = doc.element_by_id("t").unwrap();
    let b = doc.element_by_id("b").unwrap();
    let v = doc.element_by_id("v").unwrap();
    for (node, style) in [
        (t, "text-underline-offset: 4px"),
        (t, "text-underline-position: under"),
        (t, "text-decoration-skip-ink: none"),
        (t, "text-decoration-skip-ink: all"),
        (b, "text-emphasis: sesame #0000ff"),
        (t, "text-emphasis: open circle; color: #00ff00"),
        (b, "text-emphasis-position: under"),
        (
            v,
            "text-emphasis: triangle; text-decoration: underline; text-underline-position: right",
        ),
        (v, "text-emphasis: '*'; text-emphasis-position: over left"),
        (t, ""),
        (b, ""),
        (v, ""),
    ] {
        step(&mut doc, |d| _ = d.set_attr(node, "style", Some(style)));
    }
}

/// The background and underline of an element are on its own baseline: raised with it, and by what it's in, but not by
/// what's in it.
#[test]
fn a_raised_element_takes_its_background_and_lines_along() {
    let at = |css: &str, inner: &str| {
        let doc = page(&format!(
            "<style>#a {{ background: #00ff00; text-decoration: underline #0000ff; {css} }} #p {{ line-height: 60px }}</style>\
             <div id='p'>MM <span id='o'><span id='a'>{inner}</span></span></div>"
        ));
        let glyph = glyphs(&doc, 0x000000).last().unwrap().1;
        (fills(&doc, 0x00ff00)[0].y - glyph, fills(&doc, 0x0000ff)[0].y - glyph)
    };
    let near = |(a, b): (f32, f32), (c, d): (f32, f32)| (a - c).abs() <= 1.0 && (b - d).abs() <= 1.0;
    let flat = at("", "MM");
    for css in [
        "vertical-align: 12px",
        "vertical-align: sub",
        "vertical-align: top",
        "vertical-align: bottom",
    ] {
        assert!(near(at(css, "MM"), flat), "{css}: {:?} {flat:?}", at(css, "MM"));
        assert!(near(at(css, "<b>MM</b>"), flat), "{css}: in another");
    }
    // Raised by what it's in.
    assert!(near(at("} #o { vertical-align: 12px", "MM"), flat));
    assert!(near(at("} #o { vertical-align: top", "MM"), flat));
    // What's in it goes up alone.
    let inner = at("", "<b style='vertical-align: 12px'>MM</b>");
    assert!(near(inner, (flat.0 + 12.0, flat.1 + 12.0)), "{inner:?} {flat:?}");
}

/// An underline is placed by the font of the element that has it, as one line with no seam over all that's in it.
#[test]
fn an_underline_is_one_line_through_the_elements_in_it() {
    let doc = page(
        "<style>p { margin: 0; text-decoration: underline #0000ff }</style>\
         <p>MM<small>MiM</small><b style='font-size: 40px'>M</b><sup>M</sup></p>",
    );
    let lines = fills(&doc, 0x0000ff);
    let plain = fills(
        &page(
            "<p style='margin: 0; text-decoration: underline #0000ff'>MM<b style='font-size: 40px; text-decoration: none'></b></p>",
        ),
        0x0000ff,
    );
    assert_eq!(lines.len(), 4, "{lines:?}");
    for pair in lines.windows(2) {
        assert_eq!((pair[0].y, pair[0].h), (pair[1].y, pair[1].h));
        assert!((pair[0].x + pair[0].w - pair[1].x).abs() < 0.001, "{pair:?}");
        assert_eq!(pair[1].x.fract(), 0.0, "{pair:?}");
    }
    assert_eq!(lines[0].h, plain[0].h);
}

/// An item of a flexbox or a grid is a block, whatever its `display`: the line from around it goes by its own font there.
/// An element with no box is still among the text it's in.
#[test]
fn an_underline_from_around_an_item_goes_by_the_items_font() {
    let line = |display: &str, tag: &str| {
        let doc = page(&format!(
            "<style>main {{ display: {display}; text-decoration: underline #0000ff }}
             {tag} {{ font-size: 80px }}</style><main><{tag}>MM</{tag}></main>"
        ));
        let lines = fills(&doc, 0x0000ff);
        assert_eq!(lines.len(), 1, "{display} {tag}: {lines:?}");
        (lines[0].y, lines[0].h)
    };
    let block = line("block", "div").1;
    assert!(block > 3.0, "{block}");
    for display in ["flex", "grid"] {
        assert_eq!(line(display, "span"), line(display, "div"), "{display}");
        assert_eq!(line(display, "span").1, block, "{display}");
    }
    assert!(line("block", "span").1 < block);

    let raised = |inner: &str| {
        let doc = page(&format!(
            "<style>u {{ text-decoration: underline #0000ff }} i {{ display: contents }}</style><p>MM<sup>{inner}</sup></p>"
        ));
        fills(&doc, 0x0000ff)
    };
    assert_eq!(raised("<i><u>M</u></i>"), raised("<u>M</u>"));
}

/// A negative margin that puts letters past the line's end leaves the line under them; the spaces that hang there have none.
#[test]
fn an_underline_goes_on_under_letters_past_the_lines_end() {
    let width = |inner: &str| {
        let doc = page(&format!(
            "<p style='margin: 0; text-align: right'><u style='text-decoration: underline #0000ff'>{inner}</u></p>"
        ));
        fills(&doc, 0x0000ff).iter().map(|r| r.w).sum::<f32>()
    };
    let word = width("MMMM");
    assert!(word > 10.0);
    assert_eq!(width("<span style='margin-right: -20px'>MMMM</span>"), word);
    assert_eq!(width("<span style='margin-left: -20px'>MMMM</span>"), word);
    assert_eq!(width("MMMM "), word);
}

#[test]
fn lines_go_beside_pictures_and_inline_blocks_and_not_under_them() {
    let block = "<i style='display: inline-block; width: 30px; height: 10px'></i>";
    for line in ["underline", "overline", "line-through"] {
        let lines = |inner: &str| {
            fills(
                &page(&format!(
                    "<div><u style='text-decoration: {line} #ff0000'>{inner}</u></div>"
                )),
                0xff0000,
            )
        };
        assert_eq!(lines(block), [], "{line}");
        let one = lines("xx")[0].w;
        let both = lines(&format!("xx{block}xx"));
        assert_eq!(both.len(), 2, "{line}: {both:?}");
        assert!(
            (both[0].w - one).abs() < 0.01 && (both[1].w - one).abs() < 0.01,
            "{both:?}"
        );
        assert!((both[1].x - both[0].x - both[0].w - 30.0).abs() < 0.01, "{both:?}");
    }
}

#[test]
fn an_underline_a_raised_element_gives_itself_is_raised_with_it() {
    let last = |css: &str| {
        let doc = page(&format!(
            "<style>p {{ text-decoration: underline #0000ff }}</style><p>MM<sup style='{css}'>M</sup></p>"
        ));
        let lines = fills(&doc, 0x0000ff);
        (lines[0].y, lines[lines.len() - 1].y)
    };
    let (text, raised) = last("");
    assert_eq!(text, raised);
    let (text, raised) = last("text-decoration: underline #0000ff");
    assert!(raised < text - 2.0, "{raised} {text}");
    // Another line of its own leaves the paragraph's where it is.
    let (text, raised) = last("text-decoration: overline #ff0000");
    assert_eq!(text, raised);
}
