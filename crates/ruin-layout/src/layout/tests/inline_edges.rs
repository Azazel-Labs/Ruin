//! Inline elements' margins, borders and padding: room in the line before and after their text.

use super::*;

const CSS: &str = "body { margin: 0 } #p { font-size: 16px; line-height: 20px; width: 300px }";

/// The x of the glyph of byte `n` of the text leaf holding `s`, not counting what stands for empty elements.
fn x_at(p: &Page, s: &str, n: usize) -> f32 {
    let said = |t: &&TextLayout| t.content.text.chars().filter(|&c| c != EMPTY).eq(s.chars());
    let t = p.result.texts.iter().find(said).expect("the text");
    let mut said = t.content.text.char_indices().filter(|c| c.1 != EMPTY);
    let n = said.nth(n).expect("the letter").0;
    t.paragraph
        .glyphs
        .iter()
        .find(|g| g.cluster as usize == n)
        .expect("the glyph")
        .x
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

#[test]
fn padding_borders_and_margins_move_the_text_after_them() {
    let html = r#"<div id="p">ab<span id="s">cd</span>ef</div>"#;
    let vp = fixed(400.0, 300.0);
    let plain = page(html, CSS, vp);
    let p = page(
        html,
        &format!("{CSS} #s {{ padding: 0 3px 0 4px; border: 2px solid red; margin: 0 5px 0 1px }}"),
        vp,
    );
    let x = |p: &Page, n| x_at(p, "abcdef", n);
    assert!(close(x(&p, 1), x(&plain, 1)));
    // Margin, border and padding at its start: 1 + 2 + 4.
    assert!(close(x(&p, 2), x(&plain, 2) + 7.0), "{} vs {}", x(&p, 2), x(&plain, 2));
    // And at its end: 3 + 2 + 5.
    assert!(close(x(&p, 4), x(&plain, 4) + 17.0), "{} vs {}", x(&p, 4), x(&plain, 4));
}

#[test]
fn nested_and_empty_elements_add_their_edges() {
    let vp = fixed(400.0, 300.0);
    let html = r#"<div id="p">a<span id="o"><b>bc</b></span><i></i>d</div>"#;
    let plain = page(html, CSS, vp);
    let p = page(
        html,
        &format!("{CSS} #o {{ padding: 0 2px }} b {{ margin: 0 3px }} i {{ padding-left: 4px }}"),
        vp,
    );
    let x = |p: &Page, n| x_at(p, "abcd", n);
    assert!(close(x(&p, 1), x(&plain, 1) + 5.0), "both start edges before b");
    assert!(
        close(x(&p, 3), x(&plain, 3) + 14.0),
        "{} vs {}: both end edges and the empty one's before d",
        x(&p, 3),
        x(&plain, 3)
    );
}

#[test]
fn edges_take_room_when_lines_wrap() {
    let html = r#"<div id="p">aaaa <span id="s">bbbb</span></div>"#;
    let vp = fixed(400.0, 300.0);
    let plain = page(html, CSS, vp);
    let w = plain.result.texts[0].paragraph.lines[0].width;
    let css = format!("{CSS} #p {{ width: {}px }}", w + 4.0);
    assert_eq!(page(html, &css, vp).result.texts[0].paragraph.lines.len(), 1);
    let p = page(html, &format!("{css} #s {{ padding-right: 10px }}"), vp);
    assert_eq!(p.result.texts[0].paragraph.lines.len(), 2);
}

#[test]
fn restyled_edges_lay_out_as_fresh() {
    let html = r#"<div id="p">ab <span id="s">cd</span> <span id="t">ef</span><br>gh</div>"#;
    let vp = fixed(400.0, 300.0);
    let (tree, atoms, base) = styled(html, CSS, vp);
    let (_, _, padded) = styled(
        html,
        &format!("{CSS} #s {{ padding: 0 6px }} #t {{ margin-right: 3em }}"),
        vp,
    );
    let (_, _, bordered) = styled(
        html,
        &format!("{CSS} #s {{ border-left: 4px solid red }} #t {{ padding-left: 1em }}"),
        vp,
    );
    let find = |id: &str| {
        let a = atoms.get(id).unwrap();
        tree.descendants(tree.root())
            .find(|&n| tree.element(n).is_some_and(|e| e.id == Some(a)))
            .unwrap()
    };
    let changed = [find("s"), find("t")];
    let mut engine = TextEngine::new();
    let mut live = Layouter::default();
    let mut last = live.layout(&tree, &atoms, &base, &mut engine, vp, None);
    let (mut texts, mut moved) = (Vec::new(), Vec::new());
    for (f, styles) in [&padded, &bordered, &base, &bordered, &padded].into_iter().enumerate() {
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
fn an_empty_element_with_edges_has_a_line() {
    let vp = fixed(400.0, 300.0);
    let tall = |inner: &str, css: &str| {
        let p = page(&format!(r#"<div id="p">{inner}</div>"#), &format!("{CSS} {css}"), vp);
        p.by_id("p").rect.h
    };
    assert_eq!(tall("<i></i>", ""), 0.0, "nothing to see");
    assert_eq!(tall(" <i> </i> ", "i { padding-left: 4px }"), 20.0);
    assert_eq!(tall("<i></i>", "i { margin-right: 4px }"), 20.0);
    assert_eq!(tall("<b><i></i></b>", "i { border-left: 1px solid }"), 20.0);
    // A line height of its own is only for a line that's there.
    assert_eq!(tall("<i></i>", "i { line-height: 50px }"), 0.0);
    assert_eq!(tall("a<br><i></i>", "i { line-height: 50px }"), 20.0);
    assert_eq!(tall("a<i></i>", "i { line-height: 50px }"), 50.0);
    assert_eq!(tall("<i></i>a", "i { line-height: 50px }"), 50.0);
    assert_eq!(tall("a <i></i> <br>b", "i { line-height: 50px }"), 70.0);
    // White space around it collapses as if it wasn't there.
    let p = page(
        r#"<div id="p">a <i></i> b </div>"#,
        &format!("{CSS} i {{ line-height: 50px }}"),
        vp,
    );
    assert_eq!(p.result.texts[0].content.text.replace(EMPTY, ""), "a b");
}

#[test]
fn a_box_beside_an_empty_element_stays_in_the_text() {
    // The space goes, as nothing's after it on the line, and the box after it moves back with the rest.
    let html = r#"<div id="p">one <i><u id="u"></u></i></div>"#;
    let css = format!("{CSS} i {{ line-height: 50px }} u {{ position: absolute; width: 5px; height: 5px }}");
    let p = page(html, &css, fixed(400.0, 300.0));
    assert_eq!(p.by_id("u").rect.y, 0.0);
    let i = r#"<div id="p">one <u id="u"></u><i></i></div>"#;
    assert_eq!(page(i, &css, fixed(400.0, 300.0)).by_id("p").rect.h, 50.0);
}

/// An element whose margin takes back what its border is wide has edges all the same: it's on a line (CSS 2.2 9.4.2).
#[test]
fn edges_that_add_up_to_nothing_make_a_line() {
    let css = format!(
        "{CSS} i {{ border-left: 30px solid; margin-left: -30px }} s {{ position: absolute; width: 5px; height: 5px }}"
    );
    let tall = |html: &str| page(html, &css, fixed(400.0, 300.0)).by_id("p").rect.h;
    let line = tall(r#"<div id="p">x</div>"#);
    assert_eq!(tall(r#"<div id="p"><i></i></div>"#), line);
    assert_eq!(tall(r#"<div id="p"><b></b></div>"#), 0.0);
    // A block that's positioned after such an edge is under the line that it's on.
    let under = |html: &str| page(html, &css, fixed(400.0, 300.0)).by_id("s").rect.y;
    assert_eq!(
        under(r#"<div id="p"><i><s id="s" style="display: block"></s>x</i></div>"#),
        line
    );
    assert_eq!(
        under(r#"<div id="p"><b><s id="s" style="display: block"></s>x</b></div>"#),
        0.0
    );
}
