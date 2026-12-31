//! Inline boxes: `inline-block`, `inline-flex` and `inline-grid` set in their line's text.

use super::*;

const CSS: &str = "body { margin: 0 } #p { font-size: 16px; line-height: 20px; width: 300px }";

impl Page {
    /// The text holding inline boxes, and each box glyph's place in the page: `(x, baseline)`.
    fn box_places(&self) -> (&TextLayout, Vec<(f32, f32)>) {
        let t = self
            .result
            .texts
            .iter()
            .find(|t| t.content.has_boxes())
            .expect("a text with inline boxes");
        let p = &t.paragraph;
        let mut places = Vec::new();
        for line in &p.lines {
            for g in &p.glyphs[line.glyphs.clone()] {
                if g.glyph == crate::text::INLINE_BOX {
                    places.push((t.rect.x + t.shift(line) + g.x, t.rect.y + g.y));
                }
            }
        }
        (t, places)
    }

    fn text_of(&self, s: &str) -> &TextLayout {
        self.result.texts.iter().find(|t| t.content.text.as_str() == s).unwrap()
    }
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

#[test]
fn an_inline_block_sits_on_its_lines_baseline() {
    let p = page(
        r#"<div id="p">ab <span id="b"></span> cd</div>"#,
        &format!("{CSS} #b {{ display: inline-block; width: 40px; height: 30px; margin-left: 3px }}"),
        fixed(400.0, 300.0),
    );
    let b = p.by_id("b").rect;
    let (t, places) = p.box_places();
    assert_eq!(places.len(), 1);
    let (x, baseline) = places[0];
    assert_eq!((b.w, b.h), (40.0, 30.0));
    assert!(close(b.x, x + 3.0), "{b:?} at {x}");
    // With no lines in it, its bottom margin edge is its baseline.
    assert!(close(b.bottom(), baseline), "{b:?} on {baseline}");
    // Its line is as tall as it is, at least, and the text after it starts past it.
    assert!(p.by_id("p").rect.h >= 30.0);
    let cd = t.content.text.find("cd").unwrap() as u32;
    let line = &t.paragraph.lines[0];
    let after = t.paragraph.glyphs.iter().find(|g| g.cluster == cd).unwrap();
    assert!(t.rect.x + t.shift(line) + after.x >= b.right(), "{b:?}");
}

#[test]
fn an_inline_block_shrinks_to_fit_and_sits_on_its_last_line() {
    let css = format!("{CSS} #b {{ display: inline-block; padding: 5px; border: 2px solid }}");
    let p = page(
        r#"<div id="p">ab <span id="b">hello world</span> cd</div>"#,
        &css,
        fixed(400.0, 300.0),
    );
    let b = p.by_id("b");
    let inner = p.text_of("hello world");
    assert!(inner.paragraph.lines.len() == 1);
    // As wide as its text, with its padding and border.
    let width = inner.paragraph.lines[0].width;
    assert!(close(b.rect.w, width + 14.0), "{:?} for {width}", b.rect);
    let (_, places) = p.box_places();
    let last = inner.paragraph.lines.last().unwrap();
    assert!(
        close(inner.rect.y + last.baseline, places[0].1),
        "{} vs {}",
        inner.rect.y + last.baseline,
        places[0].1
    );

    // In a narrow line, it wraps its text to fit, and its last line is on the line it's in.
    let p = page(
        r#"<div id="p">ab <span id="b">hello world</span> cd</div>"#,
        &format!("{css} #p {{ width: 60px }}"),
        fixed(400.0, 300.0),
    );
    let b = p.by_id("b");
    let inner = p.text_of("hello world");
    assert_eq!(inner.paragraph.lines.len(), 2);
    assert!(b.rect.w <= 60.0, "{:?}", b.rect);
    let (_, places) = p.box_places();
    let last = inner.paragraph.lines.last().unwrap();
    assert!(close(inner.rect.y + last.baseline, places[0].1));
}

/// `min-content` and `max-content` are as wide in a line as they are out of one.
#[test]
fn an_inline_block_as_narrow_or_wide_as_its_content_is_so_whatever_the_room() {
    let html = r#"<div id="p"><span id="b">hello big <i>world</i></span></div>"#;
    let width = |how: &str, own: &str, room: &str| {
        let css = format!("{CSS} #p {{ width: {room} }} #b {{ display: {how}; width: {own}; margin: 0 5px }}");
        let p = page(html, &css, fixed(400.0, 300.0));
        p.by_id("b").rect.w
    };
    for own in ["min-content", "max-content"] {
        for room in ["300px", "30px", "max-content"] {
            assert_eq!(
                width("inline-block", own, room),
                width("block", own, room),
                "{own} in {room}"
            );
        }
    }
    assert!(width("inline-block", "min-content", "300px") < width("inline-block", "max-content", "300px"));
}

#[test]
fn lines_break_between_inline_boxes() {
    let p = page(
        r#"<div id="p"><span id="a"></span> <span id="b"></span> <span id="c"></span> <span id="d"></span></div>"#,
        &format!("{CSS} #p {{ width: 100px }} #p span {{ display: inline-block; width: 40px; height: 10px }}"),
        fixed(400.0, 300.0),
    );
    let r = |id| p.by_id(id).rect;
    assert!(close(r("a").y, r("b").y));
    assert!(r("c").y > r("b").y);
    assert!(close(r("c").x, r("a").x));
    assert!(close(r("c").y, r("d").y));
    assert!(r("b").x >= r("a").right());
}

/// Unicode keeps a bracket that opens on the line of what's after it, spaces and all. CSS lets a line break at a box.
#[test]
fn a_line_breaks_between_a_bracket_and_a_box_after_its_space() {
    let p = page(
        r#"<div id="p"><i id="a"></i>( <i id="b"></i></div>"#,
        &format!("{CSS} #p {{ width: 60px }} i {{ display: inline-block; width: 45px; height: 10px }}"),
        fixed(400.0, 300.0),
    );
    let r = |id| p.by_id(id).rect;
    assert!(r("b").y > r("a").y);
    assert_eq!(r("b").x, r("a").x);
}

#[test]
fn a_tall_inline_box_makes_its_line_tall() {
    let p = page(
        r#"<div id="p">ab <span id="b"></span><br>cd</div>"#,
        &format!("{CSS} #b {{ display: inline-block; width: 10px; height: 50px }}"),
        fixed(400.0, 300.0),
    );
    let (t, _) = p.box_places();
    let lines = &t.paragraph.lines;
    assert_eq!(lines.len(), 2);
    assert!(lines[0].height >= 50.0, "{lines:?}");
    assert!(p.by_id("b").rect.y >= t.rect.y - 0.01);
}

#[test]
fn inline_flex_and_grid_lay_out_their_items() {
    let p = page(
        r#"<div id="p">ab <span id="f"><i id="f1">x</i><i id="f2">y</i></span>
           <span id="g"><i id="g1">x</i><i id="g2">y</i></span></div>"#,
        &format!(
            "{CSS} #f {{ display: inline-flex; gap: 4px }} #g {{ display: inline-grid; grid-template-columns: 20px 20px }}"
        ),
        fixed(400.0, 300.0),
    );
    let r = |id| p.by_id(id).rect;
    assert!(close(r("f1").y, r("f2").y));
    assert!(close(r("f2").x, r("f1").right() + 4.0), "{:?} {:?}", r("f1"), r("f2"));
    assert!(close(r("g2").x, r("g1").x + 20.0));
    assert!(close(r("g").w, 40.0));
    assert!(r("g").x > r("f").right());
}

#[test]
fn boxes_sit_on_the_text_inside_their_items() {
    let p = page(
        r#"<div id="p">ab <span id="f">flex<i></i></span> <span id="b"><div>one</div><div>last</div></span>
           <span id="e"><div></div></span></div>"#,
        &format!(
            "{CSS} #f {{ display: inline-flex; align-items: center; gap: 4px; padding: 3px }}
             #f i {{ width: 6px; height: 6px }} #b {{ display: inline-block; padding: 4px }}
             #e {{ display: inline-block }} #e div {{ width: 8px; height: 12px }}"
        ),
        fixed(400.0, 300.0),
    );
    let (_, places) = p.box_places();
    let on = |text: &str| {
        let t = p.text_of(text);
        t.rect.y + t.paragraph.lines.last().unwrap().baseline
    };
    // An inline-flex on its first item with text, an inline-block on its last line.
    assert!(close(on("flex"), places[0].1), "{} vs {}", on("flex"), places[0].1);
    assert!(close(on("last"), places[1].1), "{} vs {}", on("last"), places[1].1);
    // One with no text sits on its bottom edge.
    assert!(close(p.by_id("e").rect.bottom(), places[2].1));

    // An inline-flex whose first item has no text sits on that item's bottom edge.
    let p = page(
        r#"<div id="p">ab <span id="f"><i id="i"></i>flex</span></div>"#,
        &format!("{CSS} #f {{ display: inline-flex; align-items: center }} #f i {{ width: 6px; height: 6px }}"),
        fixed(400.0, 300.0),
    );
    let (_, places) = p.box_places();
    assert!(close(p.by_id("i").rect.bottom(), places[0].1));
}

#[test]
fn an_inline_block_in_a_flex_row_is_a_flex_item() {
    let p = page(
        r#"<div id="p" style="display: flex"><span id="a">a</span><span id="b"></span></div>"#,
        &format!("{CSS} #b {{ display: inline-block; width: 20px; height: 10px }}"),
        fixed(400.0, 300.0),
    );
    assert!(p.result.texts.iter().all(|t| !t.content.has_boxes()));
    let b = p.by_id("b").rect;
    assert_eq!((b.w, b.h, b.y), (20.0, 10.0, 0.0));
    assert!(close(b.x, p.by_id("a").rect.right()));
}

/// Inline boxes restyled, and the text around them and in them changed, lay out as a fresh layout does.
#[test]
fn restyled_inline_boxes_lay_out_as_fresh() {
    let html = r#"<div id="p">ab <span id="b">in it</span> cd <span id="c"></span> ef</div>"#;
    let css = format!(
        "{CSS} #p {{ width: 120px }} #b {{ display: inline-block; padding: 2px }} #c {{ display: inline-block; width: 10px; height: 10px }}"
    );
    let vp = fixed(400.0, 300.0);
    let (mut tree, atoms, narrow) = styled(html, &css, vp);
    let (_, _, wide) = styled(html, &format!("{css} #c {{ width: 70px; height: 40px }}"), vp);
    let (_, _, flex) = styled(
        html,
        &format!("{css} #b {{ display: inline-flex; font-size: 30px }}"),
        vp,
    );
    let find = |tree: &Tree, id: &str| {
        let a = atoms.get(id).unwrap();
        tree.descendants(tree.root())
            .find(|&n| tree.element(n).is_some_and(|e| e.id == Some(a)))
            .unwrap()
    };
    let (b, c) = (find(&tree, "b"), find(&tree, "c"));
    let inner = tree.children(b).next().unwrap();
    let around = tree.children(find(&tree, "p")).next().unwrap();
    let mut engine = TextEngine::new();
    let mut live = Layouter::default();
    let mut last = live.layout(&tree, &atoms, &narrow, &mut engine, vp, None);
    let (mut texts, mut moved) = (Vec::new(), Vec::new());
    let steps: [(&Styles, Option<(NodeId, &str)>); 7] = [
        (&wide, None),
        (&wide, Some((inner, "a longer text in it"))),
        (&narrow, None),
        (&narrow, Some((around, "ab ab ab ab ab "))),
        (&flex, None),
        (&flex, Some((inner, "x"))),
        (&narrow, None),
    ];
    for (f, (styles, new_text)) in steps.into_iter().enumerate() {
        let changed = match new_text {
            Some((n, s)) => {
                let NodeKind::Text(t) = &mut tree.get_mut(n).unwrap().kind else {
                    panic!("text")
                };
                t.set(s);
                vec![n]
            }
            None => vec![b, c],
        };
        texts.clear();
        if let Some(new) = live.update(
            &tree,
            &atoms,
            styles,
            &mut engine,
            vp,
            &changed,
            &mut last,
            &mut moved,
            &mut texts,
        ) {
            live.recycle(std::mem::replace(&mut last, new));
        }
        moved.clear();
        let fresh = layout(&tree, &atoms, styles, &mut TextEngine::new(), vp);
        assert_same_layout(&last, &fresh, &format!("step {f}"));
    }
}

#[test]
fn replaced_elements_can_be_inline_boxes() {
    let p = page(
        r#"<div id="p">ab <svg id="s" width="20" height="10"></svg> <img id="i" width="12" height="14"> cd</div>"#,
        &format!("{CSS} #s {{ display: inline-block }} #i {{ display: inline }}"),
        fixed(400.0, 300.0),
    );
    let (_, places) = p.box_places();
    let (s, i) = (p.by_id("s").rect, p.by_id("i").rect);
    assert_eq!((s.w, s.h, i.w, i.h), (20.0, 10.0, 12.0, 14.0));
    assert!(close(s.bottom(), places[0].1) && close(i.bottom(), places[1].1));
    assert!(close(s.x, places[0].0) && close(i.x, places[1].0));
}

/// Buttons and fields are part of the line they're written in, as in Chrome: side by side, their text on its
/// baseline, whatever their height, empty or not; what has no text sits on its bottom edge.
#[test]
fn form_controls_share_a_line_of_text() {
    let p = page(
        r#"<div id="d">Text <button id="b">Yes</button> <button id="tall" style="height: 40px; align-items: center">No</button>
            <input id="i" value="abc"><input id="e"><input id="big" style="height: 40px" value="x"></div>
        <div id="o">Text <input id="r" type="range"><input id="c" type="checkbox"><textarea id="t"></textarea></div>
        <div id="w" style="width: 120px"><button id="long">A long label that wraps in it</button></div>
        <button id="own" style="display: block">Mine</button>"#,
        "body { margin: 0; font-size: 16px }",
        fixed(1200.0, 800.0),
    );
    let rect = |id: &str| p.by_id(id).rect;
    let line = ["b", "tall", "i", "e", "big"];
    for pair in line.windows(2) {
        let (a, b) = (rect(pair[0]), rect(pair[1]));
        assert!(b.x >= a.x + a.w, "{} is right of {}: {b:?} {a:?}", pair[1], pair[0]);
    }
    let near = |a: f32, b: f32| (a - b).abs() < 0.6;
    // All the same font, and each one's text is in its middle: so are their middles on one line.
    let middle = |id: &str| rect(id).y + rect(id).h / 2.0;
    for id in line {
        assert!(near(middle(id), middle("b")), "{id}: {} {}", middle(id), middle("b"));
    }
    assert_eq!(rect("d").h, 46.0);
    // The slider's and the checkbox's border edges, and the textarea's margin edge, are on the baseline.
    let bottom = |id: &str| rect(id).y + rect(id).h;
    assert!(near(bottom("r"), bottom("c")) && near(bottom("r"), bottom("t")));
    // A label that wraps leaves its button as wide as the room it had.
    assert_eq!(rect("long").w, 120.0);
    assert_eq!(rect("own").x, 0.0);
}

/// What's positioned in an inline box, against a box further out, is placed there: it used to be left out.
#[test]
fn positioned_boxes_in_an_inline_box_are_placed() {
    let css =
        "body { margin: 0 } i, u, s { width: 9px; height: 9px } i, s { position: absolute; left: 20px; top: 30px }
        u { position: fixed; left: 5px; top: 6px } span { display: inline-block }";
    let html = r#"<p style="margin: 50px 0 0">before</p>
        <div style="position: relative; border: 2px solid; height: 90px">text <span><span>x<i id="i"></i></span><u id="u"></u></span></div>
        <div style="border: 2px solid">text <span>y<s id="s"></s></span><span>z<i id="here" style="left: auto; top: auto"></i></span></div>"#;
    let p = page(html, css, fixed(400.0, 300.0));
    let at = |id: &str| {
        let r = p.by_id(id).rect;
        (r.x, r.y)
    };
    let top = p.by_id("i").rect.y - 32.0;
    assert!(top > 50.0, "{top}");
    assert_eq!(at("i").0, 22.0);
    assert_eq!(at("u"), (5.0, 6.0));
    // No box around it is positioned: the page is.
    assert_eq!(at("s"), (20.0, 30.0));
    // With no insets it stays where it's written, under the inline box's text.
    assert!(at("here").0 > 30.0 && at("here").1 > top + 90.0, "{:?}", at("here"));
}

#[test]
fn a_taller_button_sits_on_its_centered_label() {
    let css = format!(
        "{CSS} button {{ min-height: 32px; padding: 3px 11px 5px; border: 1px solid; font-size: 14px; line-height: 20px }}
         input {{ height: 24px }}"
    );
    let html = r#"<div id="p">ab <input id="i"> <button id="b">Press</button> cd</div>"#;
    let p = page(html, &css, fixed(400.0, 300.0));
    let b = p.by_id("b").rect;
    let label = p.text_of("Press");
    let line = &label.paragraph.lines[0];
    let (_, places) = p.box_places();
    assert!(close(label.rect.y, b.y + 5.0), "{:?} in {b:?}", label.rect);
    assert!(
        close(label.rect.y + line.baseline, places[1].1),
        "{label:?} on {places:?}"
    );
    let [fast, plain] = fast_and_plain(html, &css, fixed(400.0, 300.0), &mut TextEngine::new());
    assert_same_layout(&fast, &plain, "a button");
}

#[test]
fn a_field_with_uneven_padding_sits_on_its_text() {
    let p = page(
        r#"<div id="p">ab <input id="even"> <input id="uneven"></div>"#,
        &format!("{CSS} input {{ width: 60px; padding: 2px 4px }} #uneven {{ padding-bottom: 12px }}"),
        fixed(400.0, 300.0),
    );
    let (even, uneven) = (p.by_id("even").rect, p.by_id("uneven").rect);
    assert!(
        close(uneven.h, even.h + 10.0) && close(uneven.y, even.y),
        "{even:?} {uneven:?}"
    );
}

/// A line of nothing but an inline box is made from the last one alike: among others, each is as it is on a page of
/// its own, and its block's.
#[test]
fn a_line_of_one_box_after_others_is_as_it_is_alone() {
    let css = "body { margin: 0; width: 300px; font-size: 16px } p { margin: 0 }
        button, b { font-size: 12px } b { display: inline-block; width: 30px; height: 9px }
        .big { font-size: 30px } .far { text-indent: 40px } .lh { line-height: 3 } .mid b { vertical-align: middle }
        .low b { vertical-align: -5px } .end { text-align: right } .rtl { direction: rtl } .pre { white-space: pre }
        .trim { text-box: trim-both cap alphabetic }";
    let mut cards = Vec::new();
    for class in ["", "big", "far", "lh", "mid", "low", "end", "rtl", "pre", "trim"] {
        for inside in ["<p>a</p><b></b>", "<b></b>", "<p>a</p><button>Go</button>"] {
            cards.push(format!(r#"<div class="{class}">{inside}</div>"#));
        }
    }
    let lines = |p: &Page| -> Vec<(TextLayout, NodeId)> {
        let boxed = p.result.texts.iter().filter(|t| t.content.has_boxes());
        boxed.map(|t| (t.clone(), t.node_of(0).unwrap())).collect()
    };
    // Each twice running, then all once more, in the other order.
    let twice = cards.iter().flat_map(|c| [c, c]).chain(cards.iter().rev());
    let order: Vec<&String> = twice.collect();
    let html: String = order.iter().map(|c| c.as_str()).collect();
    let all = page(&html, css, fixed(400.0, 9000.0));
    let found = lines(&all);
    assert_eq!(found.len(), order.len());
    for ((t, node), card) in found.iter().zip(order) {
        let alone = page(card, css, fixed(400.0, 9000.0));
        let (one, own) = lines(&alone).remove(0);
        assert_eq!((*node, own), (t.owner, one.owner), "{card}");
        assert_eq!(
            (t.rect.x, t.rect.w, t.rect.h),
            (one.rect.x, one.rect.w, one.rect.h),
            "{card}"
        );
        assert_eq!(t.align, one.align, "{card}");
        assert_eq!(t.content.runs, one.content.runs, "{card}");
        let places = |t: &TextLayout| -> Vec<[f32; 2]> { t.paragraph.glyphs.iter().map(|g| [g.x, g.y]).collect() };
        assert_eq!(places(t), places(&one), "{card}");
        assert_eq!(t.content.run_styles, one.content.run_styles, "{card}");
    }
}

/// Boxes of one size that are alone on their lines share what's kept of their lines, each with an element of its own;
/// restyling some, or changing what's in them, leaves the others as they were.
#[test]
fn boxes_alone_on_their_lines_share_their_text() {
    let card = |i: usize| {
        format!(
            r#"<div class="card"><p>a</p><b id="b{i}">{}</b></div>"#,
            if i == 5 { "wide one" } else { "x" }
        )
    };
    let html: String = (0..12).map(card).collect();
    let css = "body { margin: 0; width: 300px } p { margin: 0 } b { display: inline-block; padding: 2px }";
    let vp = fixed(400.0, 3000.0);
    let (mut tree, atoms, plain) = styled(&html, css, vp);
    let (_, _, two) = styled(&html, &format!("{css} #b2, #b9 {{ padding: 9px }}"), vp);
    let find = |tree: &Tree, id: &str| {
        let a = atoms.get(id).unwrap();
        let mut all = tree.descendants(tree.root());
        all.find(|&n| tree.element(n).is_some_and(|e| e.id == Some(a))).unwrap()
    };
    let (b2, b9) = (find(&tree, "b2"), find(&tree, "b9"));
    let inner = tree.children(find(&tree, "b7")).next().unwrap();
    // How many records its lone boxes have between them.
    let records = |l: &LayoutResult| {
        let of_boxes = l.texts.iter().filter(|t| t.content.has_boxes());
        let at: Vec<_> = of_boxes
            .inspect(|t| assert_eq!(t.node_of(0), Some(t.owner)))
            .map(|t| t.content.as_ptr())
            .collect();
        assert_eq!(at.len(), 12);
        at.iter().collect::<std::collections::HashSet<_>>().len()
    };
    let mut engine = TextEngine::new();
    let mut live = Layouter::default();
    let mut last = live.layout(&tree, &atoms, &plain, &mut engine, vp, None);
    assert_eq!(records(&last), 2);
    let (mut texts, mut moved) = (Vec::new(), Vec::new());
    for (f, (styles, text)) in [
        (&two, None),
        (&two, Some("longer")),
        (&plain, None),
        (&plain, Some("x")),
    ]
    .into_iter()
    .enumerate()
    {
        let changed = match text {
            Some(s) => {
                let NodeKind::Text(t) = &mut tree.get_mut(inner).unwrap().kind else {
                    panic!("text")
                };
                t.set(s);
                vec![inner]
            }
            None => vec![b2, b9],
        };
        texts.clear();
        let new = live.update(
            &tree,
            &atoms,
            styles,
            &mut engine,
            vp,
            &changed,
            &mut last,
            &mut moved,
            &mut texts,
        );
        if let Some(new) = new {
            live.recycle(std::mem::replace(&mut last, new));
        }
        moved.clear();
        let fresh = layout(&tree, &atoms, styles, &mut TextEngine::new(), vp);
        assert_same_layout(&last, &fresh, &format!("step {f}"));
        assert!(records(&last) <= 5, "step {f}");
        assert_eq!(
            records(&fresh),
            if f == 1 {
                4
            } else if f == 3 {
                2
            } else {
                3
            },
            "step {f}"
        );
    }
}

/// A leaf of one text is made from one alike before it: among others, each is as it is on a page of its own.
#[test]
fn a_text_after_others_alike_is_as_it_is_alone() {
    let css = "body { margin: 0; width: 200px; font-size: 16px } p { margin: 0 }
        .big { font-size: 30px } .far { text-indent: 40px } .lh { line-height: 3 } .end { text-align: right }
        .rtl { direction: rtl } .pre { white-space: pre } .thin { white-space: nowrap; letter-spacing: 3px }
        .cut { white-space-collapse: discard } .upper { text-transform: uppercase }
        .num { font-variant-numeric: tabular-nums } .trim { text-box: trim-both cap alphabetic }
        .one { -webkit-line-clamp: 1; line-clamp: 1 } .fit { text-wrap: balance }";
    let mut cards = Vec::new();
    for class in [
        "", "big", "far", "lh", "end", "rtl", "pre", "thin", "cut", "upper", "num", "trim", "one", "fit",
    ] {
        for text in [
            "One",
            "Two and some more words that wrap",
            " a  b ",
            "sm\u{f8}rrebr\u{f8}d \u{5d0}",
            "a\nb",
        ] {
            cards.push(format!(r#"<p class="{class}">{text}</p>"#));
            // Not the first in its block, and beside a text that isn't alone in its leaf.
            cards.push(format!(r#"<div class="{class}"><p>x</p>{text}</div>"#));
            cards.push(format!(r#"<p class="{class}">{text}<i>{text}</i></p>"#));
        }
    }
    let twice = cards.iter().flat_map(|c| [c, c]).chain(cards.iter().rev());
    let order: Vec<&String> = twice.collect();
    let html: String = order.iter().map(|c| c.as_str()).collect();
    let all = page(&html, css, fixed(400.0, 90000.0));
    let mut found = all.result.texts.iter();
    for card in order {
        for one in &page(card, css, fixed(400.0, 9000.0)).result.texts {
            let t = found.next().expect("as many texts");
            assert_eq!(t.content.text, one.content.text, "{card}");
            assert_eq!(t.content.runs, one.content.runs, "{card}");
            assert_eq!(
                (t.rect.x, t.rect.w, t.rect.h),
                (one.rect.x, one.rect.w, one.rect.h),
                "{card}"
            );
            assert_eq!((t.align, t.align_width), (one.align, one.align_width), "{card}");
            let places = |t: &TextLayout| -> Vec<[f32; 2]> { t.paragraph.glyphs.iter().map(|g| [g.x, g.y]).collect() };
            assert_eq!(places(t), places(one), "{card}");
            assert_eq!(t.content.run_styles.len(), one.content.run_styles.len(), "{card}");
            let plain = t.content.spans.is_empty();
            assert!(!plain || t.nodes().all(|n| n == t.owner), "{card}");
            for (a, b) in t.content.run_styles.iter().zip(one.content.run_styles.iter()) {
                let a = RunStyle { node: b.node, ..*a };
                assert!(a == *b, "{card}");
            }
        }
    }
    assert!(found.next().is_none());
}

/// `z-index` is for positioned boxes, and flex and grid items: an inline box that's neither is drawn in its place.
#[test]
fn a_z_index_does_not_lift_an_inline_box_that_is_not_positioned() {
    let order = |css: &str| -> Vec<String> {
        let html = r#"<div id="d">a <b id="x"></b> b <b id="y"></b><p id="p">c</p></div>"#;
        let css = format!("{CSS} b {{ display: inline-block; width: 9px; height: 9px }} {css}");
        let p = page(html, &css, fixed(400.0, 300.0));
        let ids = p.ids(p.result.children(p.by_id("d")));
        ids.into_iter().map(String::from).collect()
    };
    assert_eq!(order("#x { z-index: 2 }"), ["x", "y", "p"]);
    assert_eq!(order("#x { position: relative }"), ["y", "p", "x"]);
}

/// `min-content` and `max-content` are the box's narrowest and widest, whatever room its line has.
#[test]
fn an_inline_block_can_be_as_narrow_as_its_longest_word() {
    let width = |css: &str| {
        let p = page(
            r#"<div id="p">x <span id="b">some words of text</span></div>"#,
            &format!("{CSS} #b {{ display: inline-block; {css} }}"),
            fixed(400.0, 300.0),
        );
        p.by_id("b").rect.w
    };
    let (least, most) = (width("width: min-content"), width("width: max-content"));
    assert!(least < most / 2.0, "{least} of {most}");
    assert!(close(width("width: auto"), most));
    assert!(close(width("width: max-content; margin-right: 280px"), most));
}

/// Lines that run down the page have no baseline along a line that runs across it: the box stands on its margin's end.
#[test]
fn a_box_of_vertical_text_stands_on_the_line() {
    let p = page(
        r#"<div id="p">ab <span id="b">word</span> cd</div>"#,
        &format!("{CSS} #b {{ display: inline-block; writing-mode: vertical-rl; margin-bottom: 4px }}"),
        fixed(400.0, 300.0),
    );
    let (_, places) = p.box_places();
    assert!(close(p.by_id("b").rect.bottom() + 4.0, places[0].1));
}
