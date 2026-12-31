//! Inline elements with blocks in them: the text before each block, the block, and the text after it, one under another.

use super::*;

const CSS: &str = "body { margin: 0 } div { font-size: 16px; line-height: 20px } i { font-style: normal }";

/// The texts, each with the y of its first line.
fn texts(p: &Page) -> Vec<(&str, f32)> {
    p.result
        .texts
        .iter()
        .map(|t| (t.content.text.as_str().trim(), t.rect.y))
        .collect()
}

fn laid_out(html: &str, css: &str) -> Page {
    page(html, &format!("{CSS} {css}"), fixed(400.0, 300.0))
}

#[test]
fn text_around_the_element_is_on_lines_with_the_text_in_it() {
    let p = laid_out(
        r#"<div>one <span>two <b id="b">block</b> three</span> four</div>"#,
        "b { display: block }",
    );
    assert_eq!(texts(&p), [("one two", 0.0), ("block", 20.0), ("three four", 40.0)]);
    assert_eq!(p.by_id("b").rect, Rect::new(0.0, 20.0, 400.0, 20.0));
}

#[test]
fn blocks_deep_in_elements_split_them_all() {
    let p = laid_out(
        "<div>a<span>b<i>c<b>1</b>d</i>e<b>2</b>f</span>g</div>",
        "b { display: block }",
    );
    assert_eq!(
        texts(&p),
        [("abc", 0.0), ("1", 20.0), ("de", 40.0), ("2", 60.0), ("fg", 80.0)]
    );
}

#[test]
fn spaces_alone_around_the_block_make_no_line() {
    let p = laid_out("<div> <span> <b>x</b> </span> </div>", "b { display: block }");
    assert_eq!(texts(&p), [("x", 0.0)]);
}

#[test]
fn its_edges_are_on_its_first_and_last_lines() {
    let html = "<div>a<span>b<b>x</b>c</span>d</div>";
    let x = |p: &Page, text: &str, n: usize| {
        let t = p.result.texts.iter().find(|t| t.content.text.as_str() == text).unwrap();
        t.paragraph.glyphs[n].x
    };
    let plain = laid_out(html, "b { display: block }");
    let p = laid_out(html, "b { display: block } span { padding: 0 7px 0 5px }");
    assert_eq!(x(&p, "ab", 1), x(&plain, "ab", 1) + 5.0);
    assert_eq!(x(&p, "cd", 0), 0.0);
    assert_eq!(x(&p, "cd", 1), x(&plain, "cd", 1) + 7.0);
    // The block has the width it'd have in the div.
    let block = p.result.texts.iter().find(|t| t.content.text.as_str() == "x").unwrap();
    assert_eq!(block.rect.x, 0.0);
    // Its text says that the element goes on, and that it came from before.
    let cut = |text: &str| {
        let t = p.result.texts.iter().find(|t| t.content.text.as_str() == text).unwrap();
        t.content.cut(0)
    };
    assert_eq!((cut("ab"), cut("cd")), ([false, true], [true, false]));
}

#[test]
fn text_between_blocks_has_no_edges() {
    let p = laid_out(
        "<div><span>a<b>1</b>m<b>2</b>z</span></div>",
        "b { display: block } span { border: 3px solid red }",
    );
    let m = p.result.texts.iter().find(|t| t.content.text.as_str() == "m").unwrap();
    assert_eq!(m.paragraph.glyphs[0].x, 0.0);
    assert_eq!(m.content.cut(0), [true, true]);
}

/// A box placed against the element is against its blocks, which have a box.
#[test]
fn boxes_are_placed_against_its_blocks() {
    let p = laid_out(
        r#"<div>a<span>b<b>x<em id="e"></em></b>c</span></div>"#,
        "b { display: block } span { position: relative } em { position: absolute; bottom: 0; right: 0; width: 5px; height: 6px }",
    );
    assert_eq!(p.by_id("e").rect, Rect::new(395.0, 34.0, 5.0, 6.0));
}

#[test]
fn it_adds_no_room_around_the_blocks() {
    let p = laid_out(
        r#"<div>a<span>b<b id="b">x</b></span></div>"#,
        "b { display: block } span { margin: 30px 11px; padding: 13px; direction: rtl }",
    );
    assert_eq!(p.by_id("b").rect, Rect::new(0.0, 20.0, 400.0, 20.0));
}

/// CSS 2.2, 9.2.1.1: an anonymous box isn't what a share of a height is of.
#[test]
fn shares_of_a_height_are_of_the_block_containers() {
    let css = "div { height: 200px } b { display: block; height: 50% }";
    for html in [
        r#"<div><span><b id="b"></b></span></div>"#,
        r#"<div>a<span>b<i>c<b id="b"></b></i></span></div>"#,
    ] {
        assert_eq!(laid_out(html, css).by_id("b").rect.h, 100.0);
    }
    // No height to take a share of.
    let p = laid_out(
        r#"<div><span><b id="b">x</b></span></div>"#,
        "b { display: block; height: 50% }",
    );
    assert_eq!(p.by_id("b").rect.h, 20.0);
}
/// CSS 2.2, 9.2.1.1: the blocks in an element that `position: relative` moves are moved with it, by shares of the block
/// container's size.
#[test]
fn its_insets_move_its_blocks() {
    let p = laid_out(
        r#"<div>a<span>b<i>c<b id="b">x</b></i></span></div><p id="p">y</p>"#,
        "b { display: block } p { margin: 0 } span { position: relative; left: 10%; top: -100px } i { position: relative; right: 5px }",
    );
    assert_eq!(p.by_id("b").rect, Rect::new(35.0, -80.0, 400.0, 20.0));
    assert_eq!(p.by_id("p").rect.y, 40.0);
}
