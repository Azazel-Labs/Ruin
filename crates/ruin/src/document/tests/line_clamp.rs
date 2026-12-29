//! `line-clamp`: a block keeps its first lines, as tall as they are, and the last ends in `…` when more were
//! cut; changes to the clamp, the text or the width draw as a fresh frame does.

use super::*;

const PAGE: &str = r#"<html><head><style>
    body { margin: 0; font-size: 20px; line-height: 25px; color: #000 }
    p { width: 120px; margin: 0 }
    #a { line-clamp: 2 }
    #a.all { line-clamp: none }
    #a.wide { width: 2000px }
    #b { -webkit-line-clamp: 2 }
    #c { line-clamp: 2; white-space: pre }
    #d { line-clamp: 1; overflow: hidden }
    #d.all { line-clamp: none }
    #i { display: inline-block; width: 10px; height: 10px; background: #f00 }
</style></head><body>
    <p id="a">A long paragraph of words wrapping over several lines here</p>
    <p id="b">Fits in one</p>
    <p id="c">one
two
three</p>
    <p id="d">A first line, then <span id="i"></span></p>
</body></html>"#;

/// The glyph runs drawn in the box of `n`: each run's glyphs' x and y on the page.
fn glyphs_in(doc: &Document, n: NodeId) -> Vec<(f32, f32)> {
    let frame = doc.current().unwrap();
    let b = frame.layout.box_of(n).unwrap().rect;
    let list = &frame.display_list;
    list.cmds
        .iter()
        .filter_map(|c| match c {
            Cmd::Glyphs { origin, glyphs, .. } => {
                Some(list.run(*glyphs).iter().map(|g| (origin[0] + g.x, origin[1] + g.y)))
            }
            _ => None,
        })
        .flatten()
        .filter(|&(_, y)| y > b.y && y <= b.y + b.h)
        .collect()
}

fn height(doc: &Document, n: NodeId) -> f32 {
    doc.current().unwrap().layout.box_of(n).unwrap().rect.h
}

/// How many distinct baselines the glyphs are on.
fn lines(glyphs: &[(f32, f32)]) -> usize {
    let mut ys: Vec<i32> = glyphs.iter().map(|g| g.1.round() as i32).collect();
    ys.sort_unstable();
    ys.dedup();
    ys.len()
}

#[test]
fn a_clamped_block_keeps_its_first_lines_and_ends_in_an_ellipsis() {
    let mut doc = Document::from_html("clamp.html", PAGE);
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let [a, b, c] = ["a", "b", "c"].map(|id| doc.element_by_id(id).unwrap());
    // Two lines tall, with glyphs on two lines only, the last a lone `…` at the end of the second.
    assert_eq!(height(&doc, a), 50.0);
    let kept = glyphs_in(&doc, a);
    assert_eq!(lines(&kept), 2, "{kept:?}");
    let (ex, ey) = *kept.last().unwrap();
    assert!(kept[..kept.len() - 1].iter().all(|g| g.0 < ex || g.1 < ey), "{kept:?}");
    let edge = doc.current().unwrap().layout.box_of(a).unwrap().rect.right();
    assert!(ex < edge, "{ex} inside {edge}");
    // Text that fits isn't cut, and the prefixed name means the same.
    assert_eq!(height(&doc, b), 25.0);
    assert_eq!(glyphs_in(&doc, b).len(), "Fits in one".len());
    // Lines the text breaks itself are clamped too: "one", "two…".
    assert_eq!(height(&doc, c), 50.0);
    assert_eq!(glyphs_in(&doc, c).len(), 3 + 3 + 1);

    let class = |doc: &mut Document, n, name: &str, on| step(doc, |d| assert!(d.set_class(n, name, on).changed()));
    class(&mut doc, a, "all", true);
    assert!(height(&doc, a) > 50.0);
    assert!(lines(&glyphs_in(&doc, a)) > 2);
    class(&mut doc, a, "all", false);
    assert_eq!(height(&doc, a), 50.0);
    // Wide enough for one line, nothing is cut.
    class(&mut doc, a, "wide", true);
    assert_eq!(height(&doc, a), 25.0);
    let all = "A long paragraph of words wrapping over several lines here";
    assert_eq!(glyphs_in(&doc, a).len(), all.len());
    class(&mut doc, a, "wide", false);
    // New text, longer then shorter.
    let text = doc.tree().children(b).next().unwrap();
    step(&mut doc, |d| {
        _ = d.set_text(text, "Now it runs on for more lines than two")
    });
    assert_eq!(height(&doc, b), 50.0);
    assert_eq!(lines(&glyphs_in(&doc, b)), 2);
    step(&mut doc, |d| _ = d.set_text(text, "Short"));
    assert_eq!(height(&doc, b), 25.0);
    assert_eq!(glyphs_in(&doc, b).len(), 5);

    // A box on a cut line isn't there.
    let (d, i) = (doc.element_by_id("d").unwrap(), doc.element_by_id("i").unwrap());
    let there = |doc: &Document| doc.current().unwrap().layout.box_of(i).is_some();
    assert_eq!(height(&doc, d), 25.0);
    assert!(!there(&doc));
    class(&mut doc, d, "all", true);
    assert!(there(&doc));
    class(&mut doc, d, "all", false);
    assert!(!there(&doc));
}

const BLOCKS: &str = r#"<html><head><style>
    body { margin: 0; font: 20px/25px sans-serif; color: #000 }
    #c { width: 300px; line-clamp: 3 }
    #c.two { line-clamp: 2 }
    #c.none { line-clamp: none }
    #c.tall { line-clamp: auto; max-height: 85px }
    #c.short { line-clamp: auto; height: 40px }
    #a, #b { margin: 0 0 10px }
    #x { height: 40px; background: #f00 }
    #f { float: left; width: 10px; height: 10px }
    #r { overflow: hidden }
</style></head><body>
    <div id="c">
        <p id="a">one<br>two</p>
        <div id="d"><p id="b">three<br>four</p></div>
        <div id="f"></div>
        <div id="x"></div>
        <div id="r">five</div>
    </div>
    <p id="after">After</p>
</body></html>"#;

/// How many glyphs are drawn in the box of `n`.
fn drawn(doc: &Document, n: NodeId) -> usize {
    glyphs_in(doc, n).len()
}

#[test]
fn a_clamp_counts_lines_through_the_blocks_inside() {
    let mut doc = Document::from_html("clamp.html", BLOCKS);
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let [c, a, b, x, f, r, after] = ["c", "a", "b", "x", "f", "r", "after"].map(|id| doc.element_by_id(id).unwrap());
    let there = |doc: &Document, n| doc.current().unwrap().layout.box_of(n).is_some();
    // Three lines and the margins around them: what's after the third isn't there.
    assert_eq!(height(&doc, c), 50.0 + 10.0 + 25.0 + 10.0);
    assert_eq!(height(&doc, b), 25.0);
    assert_eq!(drawn(&doc, b), "three\u{2026}".chars().count());
    assert!(![x, f, r].iter().any(|&n| there(&doc, n)));
    assert!(there(&doc, after));

    let class = |doc: &mut Document, name: &str, on| step(doc, |d| assert!(d.set_class(c, name, on).changed()));
    // After the last line of a block, that ends in the ellipsis.
    class(&mut doc, "two", true);
    assert_eq!(height(&doc, c), 60.0);
    assert_eq!(drawn(&doc, a), "onetwo\u{2026}".chars().count());
    assert!(!there(&doc, b));
    class(&mut doc, "two", false);
    assert_eq!(drawn(&doc, a), "onetwo".len());
    // Without it, all are there again.
    class(&mut doc, "none", true);
    assert!([x, f, r].iter().all(|&n| there(&doc, n)));
    assert_eq!(drawn(&doc, b), "threefour".len());
    class(&mut doc, "none", false);
    assert!(![x, f, r].iter().any(|&n| there(&doc, n)));

    // Other text has other lines come after the clamp.
    let text = doc.tree().children(a).next().unwrap();
    step(&mut doc, |d| {
        _ = d.set_text(text, "one word after another, so that it takes two lines")
    });
    assert!(!there(&doc, b));
    assert_eq!(height(&doc, c), 75.0 + 10.0);
    step(&mut doc, |d| _ = d.set_text(text, "one"));
    assert!(there(&doc, b));
    // Lines that go away leave room for a box after them, and it's there while nothing is left to cut.
    let four = doc.tree().children(b).last().unwrap();
    step(&mut doc, |d| _ = d.set_text(four, ""));
    assert_eq!(drawn(&doc, b), "three\u{2026}".chars().count());
}

#[test]
fn a_clamp_keeps_what_fits_in_its_height() {
    let mut doc = Document::from_html("clamp.html", BLOCKS);
    doc.update(viewport());
    let [c, a, b, x] = ["c", "a", "b", "x"].map(|id| doc.element_by_id(id).unwrap());
    let there = |doc: &Document, n| doc.current().unwrap().layout.box_of(n).is_some();
    let class = |doc: &mut Document, name: &str, on| step(doc, |d| assert!(d.set_class(c, name, on).changed()));
    // A third line would leave its margin past 85px.
    class(&mut doc, "tall", true);
    assert_eq!(height(&doc, c), 60.0);
    assert_eq!(drawn(&doc, a), "onetwo\u{2026}".chars().count());
    assert!(!there(&doc, b));
    // More room takes it, and enough of it takes all.
    step(&mut doc, |d| _ = d.set_style(c, "max-height", Some("95px")).unwrap());
    assert_eq!(height(&doc, c), 95.0);
    assert_eq!(drawn(&doc, b), "three\u{2026}".chars().count());
    assert!(!there(&doc, x));
    step(&mut doc, |d| _ = d.set_style(c, "max-height", Some("500px")).unwrap());
    assert!(there(&doc, x));
    assert_eq!(drawn(&doc, b), "threefour".len());
    class(&mut doc, "tall", false);
    // A height it's given is as tall as it is, whatever fits.
    class(&mut doc, "short", true);
    step(&mut doc, |d| _ = d.set_style(c, "max-height", Some("none")).unwrap());
    assert_eq!(height(&doc, c), 40.0);
    assert!(there(&doc, a) && !there(&doc, b));
}

#[test]
fn an_ellipsis_sits_where_a_written_one_does() {
    let html = r#"<html><head><style>
        div { font: 16px/32px serif; white-space: pre; padding: 0 4px }
        #a { line-clamp: 2 }
    </style></head><body><div id="a">Line 1
Line 4
Line 5</div><div id="b">Line 1
Line 4…</div></body></html>"#;
    let mut doc = Document::from_html("dots.html", html);
    doc.update(viewport());
    let at = |id| {
        let n = doc.element_by_id(id).unwrap();
        let r = &doc.current().unwrap().layout;
        let t = r.texts.iter().find(|t| t.owner == n).unwrap();
        let g = &t.paragraph.glyphs;
        g[g.len() - 3..]
            .iter()
            .map(|g| (g.glyph, g.font, g.x))
            .collect::<Vec<_>>()
    };
    assert_eq!(at("a"), at("b"));
}

/// How wide the last line kept is of `n`'s own, with the ellipsis.
fn width_of_last(doc: &Document, id: &str) -> f32 {
    let n = doc.element_by_id(id).unwrap();
    let r = &doc.current().unwrap().layout;
    let t = r.texts.iter().find(|t| t.owner == n).unwrap();
    t.paragraph.lines.last().unwrap().width
}

#[test]
fn spaces_that_are_kept_stay_before_an_ellipsis() {
    let html = r#"<html><head><style>
        div { font: 16px/20px monospace; width: 400px }
        .clamp { line-clamp: 1 }
        .pre { white-space: pre }
        .wrap { white-space: pre-wrap }
    </style></head><body>
        <div id="a" class="clamp pre">one  &#10;two</div>
        <div id="b" class="pre">one  &#8230;</div>
        <div id="c" class="clamp wrap">one  &#10;two</div>
        <div id="d" class="pre">one&#8230;</div>
    </body></html>"#;
    let mut doc = Document::from_html("spaces.html", html);
    doc.update(viewport());
    assert_eq!(width_of_last(&doc, "a"), width_of_last(&doc, "b"));
    // Spaces that hang at a line's end go.
    assert_eq!(width_of_last(&doc, "c"), width_of_last(&doc, "d"));
    assert!(width_of_last(&doc, "b") > width_of_last(&doc, "d"));
}

#[test]
fn an_empty_line_with_an_ellipsis_is_as_tall_as_the_blocks_own() {
    let html = r#"<html><head><style>
        body { margin: 0 }
        div { font: 16px/20px sans-serif; width: 200px }
        #a { line-clamp: 2 }
        b { font-size: 40px; line-height: 60px }
    </style></head><body><div id="a">one<br><b><br></b>three</div></body></html>"#;
    let mut doc = Document::from_html("empty.html", html);
    doc.update(viewport());
    assert_eq!(height(&doc, doc.element_by_id("a").unwrap()), 40.0);
}

#[test]
fn what_cut_text_holds_goes_with_it() {
    let html = r#"<html><head><style>
        body { margin: 0; font: 20px/25px sans-serif }
        #a { width: 200px; line-clamp: 2; position: relative }
        #a.all { line-clamp: none }
        .f { float: right; width: 20px; height: 20px }
        .p { position: absolute; width: 10px; height: 10px; top: 0; right: 0 }
    </style></head><body><div id="a">one<span id="f1" class="f"></span><span id="p1" class="p"></span><br>two<br>three<span
        id="f2" class="f"></span><span id="p2" class="p"></span></div></body></html>"#;
    let mut doc = Document::from_html("held.html", html);
    doc.update(viewport());
    let a = doc.element_by_id("a").unwrap();
    let floats = ["f1", "f2"].map(|id| doc.element_by_id(id).unwrap());
    let there = |doc: &Document, n| doc.current().unwrap().layout.box_of(n).is_some_and(|b| b.rect.w > 0.0);
    assert_eq!(floats.map(|n| there(&doc, n)), [true, false]);
    step(&mut doc, |d| assert!(d.set_class(a, "all", true).changed()));
    assert_eq!(floats.map(|n| there(&doc, n)), [true, true]);
    step(&mut doc, |d| assert!(d.set_class(a, "all", false).changed()));
    assert_eq!(floats.map(|n| there(&doc, n)), [true, false]);
    // Its containing block is the clamp itself, so a positioned box stays.
    assert!(there(&doc, doc.element_by_id("p1").unwrap()));
    assert!(there(&doc, doc.element_by_id("p2").unwrap()));
}

#[test]
fn the_lines_a_clamp_keeps_are_balanced() {
    let html = r#"<html><head><style>
        body { margin: 0; font: 20px/25px sans-serif }
        div { width: 300px; line-clamp: 2 }
        #b { text-wrap: balance }
    </style></head><body>
        <div id="a">Some words that go on for a good while, and then for a while longer than anyone asked</div>
        <div id="b">Some words that go on for a good while, and then for a while longer than anyone asked</div>
        <div id="c" style="text-wrap: balance">Just enough words for two of its lines, no more</div>
    </body></html>"#;
    let mut doc = Document::from_html("balance.html", html);
    doc.update(viewport());
    let widths = |doc: &Document, id: &str| {
        let n = doc.element_by_id(id).unwrap();
        let r = &doc.current().unwrap().layout;
        let t = r.texts.iter().find(|t| t.owner == n).unwrap();
        assert_eq!(t.paragraph.lines.len(), 2);
        let [a, b] = [0, 1].map(|i| t.paragraph.lines[i].width);
        (a - b).abs()
    };
    assert!(widths(&doc, "b") <= widths(&doc, "a") + 0.01);
    assert!(widths(&doc, "c") < 60.0);
    let b = doc.element_by_id("b").unwrap();
    for width in ["260px", "340px", "300px"] {
        step(&mut doc, |d| _ = d.set_style(b, "width", Some(width)).unwrap());
    }
}

#[test]
fn a_field_or_a_fieldset_isnt_clamped() {
    let html = r#"<html><head><style>
        body { margin: 0; font: 16px/20px sans-serif }
        .clamp { line-clamp: 2 }
        fieldset, textarea { font: inherit; padding: 0; border: 0; margin: 0 }
        textarea { height: 100px }
    </style></head><body>
        <fieldset id="a" class="clamp">1<br>2<br>3<br>4</fieldset>
        <div id="b" class="clamp"><fieldset><legend>1</legend>2<br>3</fieldset>4<br>5<br>6</div>
        <textarea id="c" class="clamp">1&#10;2&#10;3&#10;4</textarea>
    </body></html>"#;
    let mut doc = Document::from_html("fields.html", html);
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let [a, b, c] = ["a", "b", "c"].map(|id| doc.element_by_id(id).unwrap());
    // A fieldset's lines are its own, so two more are kept after it.
    assert_eq!([a, b].map(|n| height(&doc, n)), [80.0, 100.0]);
    let layout = &doc.current().unwrap().layout;
    let kept = layout
        .texts
        .iter()
        .filter(|t| doc.tree().node(t.owner).parent() == Some(c) || t.owner == c);
    assert_eq!(kept.map(|t| t.paragraph.lines.len()).sum::<usize>(), 4);
}
