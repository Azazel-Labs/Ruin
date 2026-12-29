use super::*;

#[test]
fn containing_block_direction_and_physical_alignment_are_independent() {
    for direction in ["ltr", "rtl"] {
        for align in ["left", "right", "start", "end", "center"] {
            for source in [format!("dir='{direction}'"), format!("style='direction:{direction}'")] {
                // An inline direction declaration alone must not change the block's embedding level.
                let html = format!("<div {source}><p id='text'><span style='direction:ltr'>123!</span></p></div>");
                let css = format!("body {{ margin:0 }} p {{ margin:0; width:180px; text-align:{align} }}");
                let p = page(&html, &css, fixed(300.0, 100.0));
                let t = p.result.texts.iter().find(|t| t.owner == p.by_id("text").node).unwrap();
                let mut visual: Vec<_> = t.paragraph.glyphs.iter().collect();
                visual.sort_by(|a, b| a.x.total_cmp(&b.x));
                assert_eq!(
                    visual.iter().map(|g| g.cluster).collect::<Vec<_>>(),
                    if direction == "rtl" {
                        vec![3, 0, 1, 2]
                    } else {
                        vec![0, 1, 2, 3]
                    }
                );
                let line = &t.paragraph.lines[0];
                let x = line.x + line.shift(t.align_width, t.align);
                let right =
                    align == "right" || align == "start" && direction == "rtl" || align == "end" && direction == "ltr";
                let expected = if align == "center" {
                    (180.0 - line.width) / 2.0
                } else if right {
                    180.0 - line.width
                } else {
                    0.0
                };
                assert!((x - expected).abs() < 0.01, "{source} {align}: {x} vs {expected}");
            }
        }
    }
}

#[test]
fn mixed_direction_updates_on_workers_match_fresh_layouts() {
    let html: String = (0..700)
        .map(|i| format!("<span dir='{}'>123!</span>", if i % 2 == 0 { "rtl" } else { "ltr" }))
        .collect();
    let html = format!("<div class='grid'>{html}</div>");
    let css = ".grid { display:grid; grid-template-columns:repeat(7,1fr) } span { text-align:start }";
    let vp = fixed(700.0, 3000.0);
    let (mut tree, atoms, styles) = styled(&html, css, vp);
    let nodes: Vec<_> = tree
        .descendants(tree.root())
        .filter(|&n| matches!(tree.node(n).kind, NodeKind::Text(_)))
        .collect();
    let mut engine = TextEngine::new();
    let mut live = Layouter::default();
    live.set_jobs(Pool::new(crate::jobs::Scoped(4)));
    let mut last = live.layout(&tree, &atoms, &styles, &mut engine, vp, None);
    let (mut moved, mut texts) = (Vec::new(), Vec::new());
    for text in ["456?", "789!", "123?", "אבג 123!", "456!"] {
        for &n in &nodes {
            let NodeKind::Text(s) = &mut tree.get_mut(n).unwrap().kind else {
                unreachable!()
            };
            s.set(text);
        }
        if let Some(next) = live.update(
            &tree,
            &atoms,
            &styles,
            &mut engine,
            vp,
            &nodes,
            &mut last,
            &mut moved,
            &mut texts,
        ) {
            live.recycle(std::mem::replace(&mut last, next));
        }
        let fresh = layout(&tree, &atoms, &styles, &mut TextEngine::new(), vp);
        assert_same_layout(&last, &fresh, text);
        for (a, b) in last.texts.iter().zip(&fresh.texts) {
            assert_eq!(a.paragraph.glyphs, b.paragraph.glyphs, "{text}");
        }
        moved.clear();
        texts.clear();
    }
}

/// The letters of each line of the text of `#t` as they're seen, from left to right.
fn seen(style: &str, html: &str) -> Vec<String> {
    let p = page(
        &format!("<p id='t'>{html}</p>"),
        &format!("p {{ margin: 0; width: 600px }} {style}"),
        fixed(700.0, 200.0),
    );
    let t = p.result.texts.iter().find(|t| t.owner == p.by_id("t").node).unwrap();
    let line = |l: &Line| {
        let mut glyphs: Vec<_> = t.paragraph.glyphs[l.glyphs.clone()].iter().collect();
        glyphs.sort_by(|a, b| a.x.total_cmp(&b.x));
        let letters = glyphs
            .iter()
            .map(|g| t.content.text[g.cluster as usize..].chars().next().unwrap());
        letters.filter(|&c| !is_control(c) && c != '\n').collect()
    };
    t.paragraph.lines.iter().map(line).collect()
}

#[test]
fn unicode_bidi_puts_an_elements_text_in_an_order_of_its_own() {
    let span = |how: &str, direction: &str| format!("span {{ unicode-bidi: {how}; direction: {direction} }}");
    // A number after a word that reads from the right goes with it, unless the word is apart.
    let named = "<span>אב</span>: 3";
    assert_eq!(seen("", named), ["3 :בא"]);
    assert_eq!(seen(&span("isolate", "rtl"), named), ["בא: 3"]);
    assert_eq!(seen(&span("plaintext", "ltr"), named), ["בא: 3"]);
    let numbers = "ab <span>1 2</span>!";
    assert_eq!(seen(&span("normal", "rtl"), numbers), ["ab 1 2!"]);
    assert_eq!(seen(&span("embed", "rtl"), numbers), ["ab 2 1!"]);
    assert_eq!(seen(&span("isolate", "rtl"), numbers), ["ab 2 1!"]);
    let words = "ab <span>cd ef</span>!";
    assert_eq!(seen(&span("embed", "rtl"), words), ["ab cd ef!"]);
    assert_eq!(seen(&span("bidi-override", "rtl"), words), ["ab fe dc!"]);
    assert_eq!(seen(&span("isolate-override", "rtl"), words), ["ab fe dc!"]);
    assert_eq!(seen(&span("bidi-override", "ltr"), named), ["אב: 3"]);
    // One in another, and one that goes on after a line break.
    let nested = "<span>ab<b>cd</b>ef</span>";
    let b = "b { unicode-bidi: bidi-override; direction: ltr }";
    assert_eq!(
        seen(&format!("{} {b}", span("bidi-override", "rtl")), nested),
        ["fecdba"]
    );
    assert_eq!(
        seen(&span("bidi-override", "rtl"), "<span>ab<br>cd</span>"),
        ["ba", "dc"]
    );
}

#[test]
fn unicode_bidi_on_a_block_orders_its_lines() {
    assert_eq!(
        seen("p { unicode-bidi: bidi-override; direction: rtl }", "ab cd"),
        ["dc ba"]
    );
    // The way the first letter reads is the paragraph's.
    assert_eq!(seen("p { unicode-bidi: plaintext }", "אב!"), ["!בא"]);
    assert_eq!(seen("p { unicode-bidi: plaintext; direction: rtl }", "ab!"), ["ab!"]);
}

/// The controls it's done with are no text: spaces collapse across them, and an element with none has no line.
#[test]
fn spaces_collapse_across_unicode_bidi() {
    for how in ["embed", "isolate", "bidi-override", "isolate-override", "plaintext"] {
        let css = format!("span {{ unicode-bidi: {how} }} .e {{ padding: 0 2px }}");
        assert_eq!(seen(&css, " <span> ab </span> <span> cd </span> "), ["ab cd"], "{how}");
        assert_eq!(
            seen(&css, "<span class='e'> ab </span> <span class='e'> cd </span>"),
            ["ab cd"],
            "{how}"
        );
        assert_eq!(
            seen(&css, "<span>ab </span><br><span> cd</span>"),
            ["ab", "cd"],
            "{how}"
        );
        let p = page("<p id='t'><span> </span></p>", &css, fixed(700.0, 200.0));
        assert_eq!(p.by_id("t").rect.h, 0.0, "{how}");
    }
}
