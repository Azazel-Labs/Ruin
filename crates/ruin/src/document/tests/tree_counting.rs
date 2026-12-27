//! `sibling-index()` and `sibling-count()` follow the tree as it changes.
use super::*;

const HTML: &str = r#"<style>
li { display: block; height: 10px; width: calc(sibling-index() * 20px); background: hsl(200 50% 50%) }
li.tint { opacity: calc(1 / sibling-count()) }
ol { --n: sibling-count() }
ol > li > b { display: block; height: 4px; width: calc(var(--n) * 3px); background: black }
</style><ol id='list'><li id='a'><b></b></li><li id='b'></li>text<li id='c' class='tint'><b></b></li></ol><ul id='other'><li id='x'></li></ul>"#;

#[test]
fn places_among_siblings_restyle_as_the_tree_changes() {
    let mut d = Document::from_html("siblings.html", HTML);
    let list = d.element_by_id("list").unwrap();
    let other = d.element_by_id("other").unwrap();
    let a = d.element_by_id("a").unwrap();
    let b = d.element_by_id("b").unwrap();
    let c = d.element_by_id("c").unwrap();
    let x = d.element_by_id("x").unwrap();
    let mut extra = None;
    for action in 0..12 {
        step(&mut d, |d| match action {
            1 => {
                extra = Some(d.create_element(list, Some(a), "li", &[("class", "tint")]).unwrap());
            }
            2 => {
                d.remove(extra.take().unwrap()).unwrap();
            }
            3 => {
                d.move_node(c, list, Some(a)).unwrap();
            }
            4 => {
                d.move_node(x, list, None).unwrap();
            }
            5 => {
                d.move_node(a, other, None).unwrap();
            }
            6 => {
                d.set_class(b, "tint", true);
            }
            7 => {
                d.set_attr(b, "style", Some("height: calc(sibling-count() * 5px)"));
            }
            8 => {
                d.remove(c).unwrap();
            }
            9 => {
                d.create_element(other, None, "li", &[("style", "height: calc(sibling-index() * 7px)")])
                    .unwrap();
            }
            10 => {
                d.move_node(b, other, Some(a)).unwrap();
            }
            11 => {
                d.set_attr(list, "hidden", Some(""));
            }
            _ => {}
        });
        assert!(d.diagnostics().is_empty(), "action {action}: {:?}", d.diagnostics());
    }
}
