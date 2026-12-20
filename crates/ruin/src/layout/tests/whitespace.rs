use super::*;

#[test]
fn pre_line_collapses_spaces_but_keeps_segment_breaks_across_inline_runs() {
    for (html, expected) in [
        ("  a \t b  \n  c  ", "a b\nc"),
        ("<b> a </b> \n <i> b </i>", "a\nb"),
        ("a\r\n b\rc&#13;d", "a\nb\nc d"),
        (" a\n \t \n b ", "a\n\nb"),
        ("a <span> </span> b", "a b"),
    ] {
        let p = page(
            &format!("<div>{html}</div>"),
            "div { white-space:pre-line }",
            fixed(400.0, 300.0),
        );
        assert_eq!(p.result.texts[0].content.text, expected, "{html:?}");
        assert_eq!(p.result.texts[0].paragraph.lines.len(), expected.lines().count());
        for span in &p.result.texts[0].content.spans {
            assert!(span.range.end <= expected.len());
        }
    }
}

#[test]
fn preserved_trailing_spaces_and_blank_runs_survive_collection() {
    for css in ["pre", "pre-wrap", "break-spaces"] {
        let p = page(
            "<div>a  <span>  </span><br> b  </div><div>   </div>",
            &format!("div {{ white-space:{css} }}"),
            fixed(400.0, 300.0),
        );
        assert_eq!(p.result.texts.len(), 2);
        assert_eq!(p.result.texts[0].content.text, "a    \n b  ");
        assert_eq!(p.result.texts[1].content.text, "   ");
    }
    let p = page(
        "<div>a<span style='white-space:pre'>  </span> </div>",
        "",
        fixed(400.0, 300.0),
    );
    assert_eq!(p.result.texts[0].content.text, "a  ");
    let p = page(
        "<div>a<span style='white-space:pre'>  </span> b</div>",
        "",
        fixed(400.0, 300.0),
    );
    assert_eq!(p.result.texts[0].content.text, "a   b");
}

#[test]
fn pre_line_wraps_and_nbsp_is_not_collapsed() {
    let p = page(
        "<div>a   b   c   d</div>",
        "div { white-space:pre-line; width:16px }",
        fixed(400.0, 300.0),
    );
    assert_eq!(p.result.texts[0].content.text, "a b c d");
    assert!(p.result.texts[0].paragraph.lines.len() > 1);
    let p = page(
        "<div>a&nbsp;&nbsp;b</div>",
        "div { white-space:pre-line }",
        fixed(400.0, 300.0),
    );
    assert_eq!(p.result.texts[0].content.text, "a\u{a0}\u{a0}b");
}

#[test]
fn a_preserved_newline_trims_only_collapsible_spaces_in_preceding_inlines() {
    let p = page(
        "<div>a <span style='white-space:pre'>\nb  </span> </div>",
        "",
        fixed(400.0, 300.0),
    );
    assert_eq!(p.result.texts[0].content.text, "a\nb  ");
}

#[test]
fn whitespace_layout_with_worker_jobs_matches_serial_layout_after_text_edits() {
    for css in ["pre-line", "pre", "break-spaces"] {
        let html: String = (0..700)
            .map(|i| format!("<div> {i} \t first \n second </div>"))
            .collect();
        let vp = fixed(700.0, 3000.0);
        let (mut tree, atoms, styles) = styled(&html, &format!("div{{white-space:{css};width:60px}}"), vp);
        let mut parallel = Layouter::default();
        parallel.set_jobs(Pool::new(crate::jobs::Scoped(4)));
        let mut engine = TextEngine::new();
        let mut last = parallel.layout(&tree, &atoms, &styles, &mut engine, vp, None);
        let nodes: Vec<_> = tree
            .descendants(tree.root())
            .filter(|&n| tree.node(n).text().is_some())
            .collect();
        let (mut moved, mut texts) = (Vec::new(), Vec::new());
        for value in [" plain \t words \n more ", "  \n \n ", "plain text", "new\rtext"] {
            for &n in &nodes {
                let NodeKind::Text(text) = &mut tree.get_mut(n).unwrap().kind else {
                    unreachable!()
                };
                text.set(value);
            }
            if let Some(new) = parallel.update(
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
                parallel.recycle(std::mem::replace(&mut last, new));
            }
            let fresh = layout(&tree, &atoms, &styles, &mut TextEngine::new(), vp);
            assert_same_layout(&last, &fresh, value);
            for (a, b) in last.texts.iter().zip(&fresh.texts) {
                assert_eq!(a.content.text, b.content.text);
                assert_eq!(a.paragraph.glyphs, b.paragraph.glyphs);
            }
            moved.clear();
            texts.clear();
        }
    }
}

#[test]
fn break_spaces_counts_blank_lines_and_min_content_spaces() {
    for direction in ["ltr", "rtl"] {
        let p = page(
            "<div>        </div>",
            &format!("div{{white-space:break-spaces;width:10px;direction:{direction}}}"),
            fixed(400.0, 300.0),
        );
        let paragraph = &p.result.texts[0].paragraph;
        assert!(paragraph.lines.len() > 1);
        for line in &paragraph.lines {
            let advance: f32 = paragraph.glyphs[line.glyphs.clone()].iter().map(|g| g.advance).sum();
            assert!(line.width > 0.0);
            assert!((line.width - advance).abs() < 0.001);
        }
        let p = page(
            "<div>a   b</div>",
            &format!("div{{white-space:break-spaces;width:min-content;direction:{direction}}}"),
            fixed(400.0, 300.0),
        );
        let paragraph = &p.result.texts[0].paragraph;
        assert_eq!(
            paragraph.lines[0].range,
            0..2,
            "the first space participates in min-content width"
        );
    }
}
