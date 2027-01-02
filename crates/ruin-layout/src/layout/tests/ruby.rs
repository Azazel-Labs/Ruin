//! Ruby: bases with their annotations over or under them, set in their line as one inline box.

use super::*;

const CSS: &str = "body { margin: 0 } #p { font-size: 16px; line-height: 20px; width: 400px }";

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

impl Page {
    fn text(&self, s: &str) -> &TextLayout {
        self.result
            .texts
            .iter()
            .find(|t| t.content.text.as_str() == s)
            .unwrap_or_else(|| panic!("no text {s:?}"))
    }

    /// Where text `s`'s first glyph and its last glyph's right edge are across the page.
    fn ink(&self, s: &str) -> (f32, f32) {
        let t = self.text(s);
        let p = &t.paragraph;
        let line = &p.lines[0];
        let glyphs = &p.glyphs[line.glyphs.clone()];
        let x = t.rect.x + t.shift(line);
        let last = glyphs.last().unwrap();
        (x + glyphs[0].x, x + last.x + last.advance)
    }

    fn font_edges(&self, s: &str) -> (f32, f32) {
        let g = self.text(s).paragraph.glyphs[0];
        let mut engine = TextEngine::new();
        let face = engine.choose(&[], 400, crate::style::computed::FontStyle::Normal);
        let (ascent, descent, _) = engine.metrics(face.font);
        let baseline = self.baseline(s);
        (baseline - ascent * g.size, baseline + descent * g.size)
    }

    /// Text `s`'s first baseline in the page.
    fn baseline(&self, s: &str) -> f32 {
        let t = self.text(s);
        t.rect.y + t.paragraph.lines[0].baseline
    }
}

#[test]
fn an_annotation_sits_over_its_base_and_shares_its_width() {
    let p = page(
        r#"<div id="p"><ruby id="r">ab<rt id="t">annotation</rt></ruby></div>"#,
        CSS,
        fixed(500.0, 300.0),
    );
    let (r, t, base) = (p.by_id("r").rect, p.by_id("t").rect, p.text("ab").rect);
    // The annotation, wider than its base, makes the column's width; the base is laid out that wide.
    assert!(close(r.w, t.w), "{r:?} {t:?}");
    assert!(close(base.w, t.w), "{base:?} {t:?}");
    assert!(close(t.x, r.x) && close(t.y, r.y), "{t:?} in {r:?}");
    assert!(close(p.font_edges("ab").0, t.bottom()), "{base:?} under {t:?}");
    assert!(close(r.bottom(), base.bottom()), "{r:?}");
    // At half the size.
    let (b0, b1) = p.ink("ab");
    let (t0, t1) = p.ink("annotation");
    assert!(t1 - t0 > b1 - b0);
    // `space-around`, the default: a base of one word is centered in its column.
    assert!(close(b0 - t.x, t.right() - b1), "{b0}..{b1} in {t:?}");
}

#[test]
fn rp_is_not_shown() {
    let p = page(
        r#"<div id="p"><ruby>ab<rp>(</rp><rt>cd</rt><rp>)</rp></ruby></div>"#,
        CSS,
        fixed(500.0, 300.0),
    );
    assert!(p.result.texts.iter().all(|t| !t.content.text.contains('(')));
    let texts: Vec<&str> = p.result.texts.iter().map(|t| t.content.text.as_str()).collect();
    // The div's line, holding the ruby, then its base and its annotation.
    assert_eq!(texts, ["\u{fffc}", "ab", "cd"]);
}

#[test]
fn over_stays_on_the_right_when_columns_advance_to_the_right() {
    for mode in ["vertical-rl", "vertical-lr"] {
        for position in ["over", "under"] {
            let p = page(
                "<div id='p'><ruby id='r'>ab<rt id='t'>x</rt></ruby></div>",
                &format!("{CSS} #p {{ writing-mode:{mode};line-height:5 }} ruby {{ ruby-position:{position} }}"),
                fixed(500.0, 300.0),
            );
            let r = p.by_id("r").rect;
            let t = p.by_id("t").rect;
            let middle = r.x + r.w * 0.5;
            if position == "over" {
                assert!(t.x > middle, "{mode}: {t:?} in {r:?}");
            } else {
                assert!(t.right() < middle, "{mode}: {t:?} in {r:?}");
            }
        }
    }
}

#[test]
fn under_puts_the_annotation_below() {
    let p = page(
        r#"<div id="p"><ruby id="r">ab<rt id="t">cd</rt></ruby></div>"#,
        &format!("{CSS} ruby {{ ruby-position: under }}"),
        fixed(500.0, 300.0),
    );
    let (r, t, base) = (p.by_id("r").rect, p.by_id("t").rect, p.text("ab").rect);
    assert!(close(base.y, r.y), "{base:?} in {r:?}");
    assert!(close(t.y, p.font_edges("ab").1), "{t:?} under {base:?}");
    assert!(close(r.bottom(), t.bottom()), "{t:?} in {r:?}");
}

#[test]
fn annotations_fit_in_the_lines_leading_on_either_side() {
    for side in ["over", "under"] {
        let p = page(
            "<div id='p'><ruby id='r'>ab<rt id='t'>x</rt></ruby></div>",
            &format!("{CSS} #p {{ line-height: 5 }} ruby {{ ruby-position: {side} }}"),
            fixed(500.0, 300.0),
        );
        let (r, t) = (p.by_id("r").rect, p.by_id("t").rect);
        assert!(close(r.h, 80.0) && close(p.by_id("p").rect.h, 80.0));
        let (top, bottom) = p.font_edges("ab");
        if side == "over" {
            assert!(close(t.bottom(), top) && t.y > r.y);
        } else {
            assert!(close(t.y, bottom) && t.bottom() < r.bottom());
        }
    }
}

#[test]
fn inline_boxes_use_the_whole_base_height() {
    let p = page(
        "<div id='p'><ruby id='r'><span></span><rt id='t'><i></i></rt></ruby></div>",
        &format!(
            "{CSS} span,i {{ display: inline-block; vertical-align: top; width: 25px }}
            span {{ height: 75px }} i {{ height: 25px }} ruby {{ ruby-position: under }}"
        ),
        fixed(500.0, 300.0),
    );
    let (r, t) = (p.by_id("r").rect, p.by_id("t").rect);
    assert!(close(r.h, 100.0) && close(t.y, r.y + 75.0), "{r:?} {t:?}");
}

#[test]
fn annotations_go_with_the_base_before_them() {
    let p = page(
        r#"<div id="p"><ruby id="r">a<rt id="t1">wide annotation</rt>b<rt id="t2">x</rt></ruby></div>"#,
        CSS,
        fixed(500.0, 300.0),
    );
    let (r, t1, t2) = (p.by_id("r").rect, p.by_id("t1").rect, p.by_id("t2").rect);
    let (a, b) = (p.text("a").rect, p.text("b").rect);
    // Two columns, side by side: the first as wide as its annotation.
    assert!(close(a.x, r.x) && close(a.w, t1.w), "{a:?} {t1:?}");
    assert!(close(b.x, t1.right()) && close(t2.x, b.x), "{b:?} {t2:?} after {t1:?}");
    assert!(close(b.w, t2.w.max(b.w)));
    assert!(close(r.w, t1.w + b.w), "{r:?}");
    assert!(close(t1.y, t2.y) && close(a.y, b.y));
}

#[test]
fn merged_annotations_span_their_bases() {
    let html = r#"<div id="p"><ruby id="r">a<rt id="t1">wide annotation</rt>b<rt id="t2">x</rt></ruby></div>"#;
    let p = page(
        html,
        &format!("{CSS} ruby {{ ruby-merge: merge }}"),
        fixed(500.0, 300.0),
    );
    let (r, t1, t2) = (p.by_id("r").rect, p.by_id("t1").rect, p.by_id("t2").rect);
    let (a, b) = (p.text("a").rect, p.text("b").rect);
    // The annotations side by side, their own widths, as wide as the ruby; the bases spread under them.
    assert!(
        close(t2.x, t1.right()) && close(r.w, t1.w + t2.w),
        "{t1:?} {t2:?} {r:?}"
    );
    assert!(close(b.x - a.right(), 2.0 * (a.x - r.x)), "{a:?} {b:?} in {r:?}");
    assert!(close(r.right() - b.right(), a.x - r.x), "{a:?} {b:?} in {r:?}");
    // `auto` merges them too, as one annotation is wider than its base.
    let auto = page(html, &format!("{CSS} ruby {{ ruby-merge: auto }}"), fixed(500.0, 300.0));
    assert!(close(auto.by_id("r").rect.w, r.w));
    // But separate columns where every annotation fits its base.
    let html = r#"<div id="p"><ruby id="r">wide<rt>a</rt>base<rt>b</rt></ruby></div>"#;
    let auto = page(html, &format!("{CSS} ruby {{ ruby-merge: auto }}"), fixed(500.0, 300.0));
    let (wide, base) = (auto.text("wide").rect, auto.text("base").rect);
    assert!(close(base.x, wide.right()));
}

#[test]
fn a_ruby_sits_on_its_bases_baseline() {
    let p = page(
        r#"<div id="p">before <ruby id="r">base<rt>over</rt></ruby> after</div>"#,
        CSS,
        fixed(500.0, 300.0),
    );
    let line = p.baseline("before \u{fffc} after");
    assert!(close(p.baseline("base"), line), "{} on {line}", p.baseline("base"));
    // The annotation is above the line's text.
    assert!(p.by_id("r").rect.y < p.text("base").rect.y);
}

#[test]
fn ruby_align_places_text_in_its_column() {
    let html = r#"<div id="p"><ruby id="r">x y<rt id="t">a much wider annotation</rt></ruby></div>"#;
    let at = |align: &str| {
        let p = page(
            html,
            &format!("{CSS} ruby {{ ruby-align: {align} }}"),
            fixed(500.0, 300.0),
        );
        let t = p.by_id("t").rect;
        let (x0, x1) = p.ink("x y");
        (x0 - t.x, t.right() - x1)
    };
    let (start, center, between, around) = (at("start"), at("center"), at("space-between"), at("space-around"));
    assert!(close(start.0, 0.0) && start.1 > 0.0, "{start:?}");
    assert!(close(center.0, center.1) && center.0 > 0.0, "{center:?}");
    assert!(close(between.0, 0.0) && close(between.1, 0.0), "{between:?}");
    // Half a share at each end, the gap between a whole one.
    assert!(
        around.0 > 0.0 && close(around.0, around.1) && around.0 < center.0,
        "{around:?}"
    );
}

#[test]
fn a_ruby_changes_as_a_fresh_layout_does() {
    let html = r#"<p id="p">Before <ruby id="r">a b<rt id="t">a wide annotation</rt>cd<rt>x</rt></ruby> after</p>"#;
    let vp = fixed(500.0, 300.0);
    let (mut tree, atoms, styles) = styled(html, CSS, vp);
    let t = {
        let a = atoms.get("t").unwrap();
        let el = tree
            .descendants(tree.root())
            .find(|&n| tree.element(n).is_some_and(|e| e.id == Some(a)))
            .unwrap();
        tree.children(el).next().unwrap()
    };
    let mut engine = TextEngine::new();
    let mut live = Layouter::default();
    let mut last = live.layout(&tree, &atoms, &styles, &mut engine, vp, None);
    let (mut moved, mut texts) = (Vec::new(), Vec::new());
    for now in ["y", "a far wider annotation", "c", "cd"] {
        let NodeKind::Text(s) = &mut tree.get_mut(t).unwrap().kind else {
            panic!("text")
        };
        s.set(now);
        texts.clear();
        if let Some(new) = live.update(
            &tree,
            &atoms,
            &styles,
            &mut engine,
            vp,
            &[t],
            &mut last,
            &mut moved,
            &mut texts,
        ) {
            live.recycle(std::mem::replace(&mut last, new));
        }
        moved.clear();
        assert_same_layout(&last, &layout(&tree, &atoms, &styles, &mut TextEngine::new(), vp), now);
    }
}
