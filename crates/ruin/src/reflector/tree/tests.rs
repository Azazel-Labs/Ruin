
use super::*;
use crate::document::Document;

fn lines() -> (Vec<Line>, Vec<NodeId>) {
    // body > (main > (p, p "Save"), aside)
    let doc = Document::from_html("t.html", "<main><p>a</p><p>Save</p></main><aside></aside>");
    let all = crate::reflector::outline(&doc);
    let ids = all.iter().map(|l| l.node).collect();
    (all, ids)
}

fn labels(rows: &[Line]) -> Vec<(u16, bool, bool)> {
    rows.iter().map(|l| (l.depth, l.open, l.dim)).collect()
}

#[test]
fn closed_rows_hide_what_is_in_them_and_filters_show_matches_with_their_containers() {
    let (all, ids) = lines();
    let depth = |n: NodeId| all.iter().find(|l| l.node == n).unwrap().depth;
    let main = *ids
        .iter()
        .find(|&&n| all.iter().any(|l| l.node == n && l.label == "main"))
        .unwrap();
    let open = visible(&all, &HashSet::new(), "", None);
    assert_eq!(open.len(), all.len(), "all open at first");
    let shut = visible(&all, &HashSet::from([main]), "", None);
    assert_eq!(
        shut.len(),
        all.len() - 2,
        "main's two paragraphs are hidden: {:?}",
        labels(&shut)
    );
    assert!(shut.iter().any(|l| l.node == main && !l.open && l.kids));
    assert!(shut.iter().any(|l| l.label == "aside"), "rows after it still show");

    let found = visible(&all, &HashSet::from([main]), "SAVE", None);
    let save = found
        .iter()
        .find(|l| l.label.contains("Save"))
        .expect("the match shows, closed or not");
    assert!(!save.dim);
    assert!(
        found.iter().filter(|l| l.node != save.node).all(|l| l.dim),
        "only containers besides"
    );
    assert!(found.iter().all(|l| l.depth < depth(save.node) || l.node == save.node));
    assert_eq!(containers(&all, save.node).first(), Some(&main));
    assert!(!found.iter().any(|l| l.label == "aside"));
    let picked = all.iter().find(|l| l.label == "aside").unwrap().node;
    assert!(
        visible(&all, &HashSet::new(), "save", Some(picked))
            .iter()
            .any(|l| l.node == picked)
    );
}

#[test]
fn widgets_only_keeps_the_rows_code_built_as_deep_as_the_widgets_they_are_in() {
    let (mut all, ids) = lines();
    // main and its second paragraph are widgets; the first paragraph is a part of main.
    let built = |all: &mut Vec<Line>, i: usize| all[i].site = format!("app.rs:{i}");
    let main = all.iter().position(|l| l.label == "main").unwrap();
    built(&mut all, main);
    built(&mut all, main + 2);
    let rows = widgets_only(&all);
    assert_eq!(
        rows.iter().map(|l| (l.depth, l.kids)).collect::<Vec<_>>(),
        [(0, true), (1, false)]
    );
    assert_eq!(
        widget_of(&all, ids[main + 1]),
        Some(ids[main]),
        "a part picks its widget"
    );
    assert_eq!(widget_of(&all, ids[main + 2]), Some(ids[main + 2]));
    let aside = all.iter().find(|l| l.label == "aside").unwrap().node;
    assert_eq!(
        widget_of(&all, aside),
        None,
        "{:?}",
        all.iter().map(|l| &l.label).collect::<Vec<_>>()
    );
}

#[test]
fn arrow_keys_walk_open_and_close_rows() {
    let (all, _) = lines();
    let rows = visible(&all, &HashSet::new(), "", None);
    let main = rows.iter().position(|l| l.label == "main").unwrap();
    assert!(matches!(key(&rows, None, Key::Down), TreeMove::Focus(0)));
    assert!(matches!(key(&rows, Some(rows[main].node), Key::Left), TreeMove::Close(i) if i == main));
    assert!(matches!(key(&rows, Some(rows[main].node), Key::Down), TreeMove::Focus(i) if i == main + 1));
    assert!(matches!(key(&rows, Some(rows[main + 1].node), Key::Left), TreeMove::Focus(i) if i == main));
}
