//! Boxes at the page's top level: an out-of-flow box whose containing block is the viewport is laid out there,
//! after the root.

use super::*;

/// Hovering from one slot to the next hides one viewport-positioned tip and shows another, which takes the first
/// one's place among the top-level boxes: the list is built again, not spliced as if the tip were the same.
#[test]
fn a_tip_swapped_for_another_at_the_top_level_is_drawn_again() {
    let slot = |id: &str| format!(r#"<div class="slot" id="{id}"><i></i><div class="tip"><b>{id}</b></div></div>"#);
    for css in [
        ".tip { display: none; position: absolute; width: 50px; background: blue }",
        ".tip { display: none; position: fixed; width: 50px; background: blue }",
        ".slot { display: flex } .tip { display: none; position: absolute; background: blue }",
    ] {
        let html = format!(
            r#"<style>{css} .slot:hover .tip {{ display: block }} i {{ display: block; width: 10px; height: 10px; background: red }}</style><div>{}{}</div>"#,
            slot("a"),
            slot("b")
        );
        let mut doc = Document::from_html("p.html", &html);
        let [a, b] = ["a", "b"].map(|id| doc.element_by_id(id).unwrap());
        step(&mut doc, |_| {});
        step(&mut doc, |d| d.set_hovered(User::FIRST, Some(a)));
        step(&mut doc, |d| d.set_hovered(User::FIRST, Some(b)));
        step(&mut doc, |d| d.set_hovered(User::FIRST, Some(a)));
        step(&mut doc, |d| d.set_hovered(User::FIRST, None));
    }
}
