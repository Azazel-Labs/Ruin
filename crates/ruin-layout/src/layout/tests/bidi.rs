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
