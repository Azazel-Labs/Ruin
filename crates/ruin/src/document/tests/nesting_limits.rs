//! Elements inside each other as deep as they go, and past it.

use super::*;
use crate::style::cascade::MAX_DEPTH;

/// A page whose `#deep` has `deep` elements around it, the page's own two among them, and a branch beside it.
fn page(deep: usize) -> String {
    let n = deep - 2;
    format!(
        "<style>body {{ margin: 0 }} i {{ display: block; height: 3px; background: red }}</style><body>{}<div id=deep></div>{}\
         <div id=branch><div><i></i><div id=in><i></i></div></div></div></body>",
        "<div>".repeat(n),
        "</div>".repeat(n)
    )
}

#[test]
fn elements_moved_past_the_deepest_there_can_be_match_a_fresh_frame() {
    // The branch's own three levels fit, or only some of them do.
    for deep in [
        MAX_DEPTH - 6,
        MAX_DEPTH - 4,
        MAX_DEPTH - 3,
        MAX_DEPTH - 2,
        MAX_DEPTH - 1,
    ] {
        let mut doc = Document::from_html("a.html", &page(deep));
        doc.update(viewport());
        let [branch, to, body] = ["branch", "deep", "in"].map(|id| doc.element_by_id(id).unwrap());
        let home = doc.tree().node(branch).parent().unwrap();
        step(&mut doc, |d| d.move_node(branch, to, None).unwrap());
        step(&mut doc, |d| d.set_style(body, "background", Some("blue")));
        step(&mut doc, |d| d.insert_html(body, None, "<div><i></i></div>").unwrap());
        step(&mut doc, |d| d.move_node(branch, home, None).unwrap());
        step(&mut doc, |d| d.set_style(body, "background", None));
    }
}

#[test]
fn a_page_far_too_deep_opens_and_changes() {
    let mut doc = Document::from_html("a.html", &page(5000));
    doc.update(viewport());
    assert_eq!(
        doc.current()
            .unwrap()
            .diagnostics
            .iter()
            .filter(|d| d.code == "too-deep")
            .count(),
        1
    );
    let branch = doc.element_by_id("branch").unwrap();
    step(&mut doc, |d| d.set_style(branch, "padding", Some("4px")));
    step(&mut doc, |d| d.remove(branch).unwrap());
}
