
use super::*;

#[test]
fn replaces_only_empty_calls() {
    let at = || (3, 7);
    assert_eq!(
        replace("calc(10px * sibling-index())", at).as_deref(),
        Some("calc(10px * 3)")
    );
    assert_eq!(
        replace("calc(sibling-count( ) / 2)", at).as_deref(),
        Some("calc(7 / 2)")
    );
    assert_eq!(replace("SIBLING-INDEX()", at).as_deref(), Some("3"));
    assert_eq!(
        replace("calc(sibling-index()px)", at).as_deref(),
        Some("calc(3 px)"),
        "no new dimension"
    );
    assert_eq!(replace("sibling-index(1)", at).as_deref(), Some("sibling-index(1)"));
    assert_eq!(replace("calc(1px + 2px)", at), None);
    assert_eq!(replace("\"sibling-index()\"", at), None, "a string isn't a call");
    assert_eq!(in_value(&tokenize("calc(sibling-index() * 1px)")), Some(true));
    assert_eq!(in_value(&tokenize("sibling-count(2)")), None);
    assert_eq!(in_value(&tokenize("1px")), Some(false));
}

#[test]
fn counts_element_siblings() {
    let mut atoms = Atoms::default();
    let html = "<ul><li>a</li> text <li>b</li><!-- c --><li>c</li></ul>";
    let tree = crate::dom::parse(SourceId(0), html, &mut atoms).tree;
    let ul = tree
        .descendants(tree.root())
        .find(|&n| tree.element(n).is_some_and(|e| atoms.name(e.tag) == "ul"))
        .unwrap();
    let items: Vec<_> = tree.children(ul).filter(|&n| tree.element(n).is_some()).collect();
    let mut memo = Memo::default();
    assert_eq!(memo.of(&tree, items[0]), (1, 3));
    assert_eq!(memo.of(&tree, items[1]), (2, 3));
    assert_eq!(memo.of(&tree, items[2]), (3, 3));
    // Out of order too.
    assert_eq!(memo.of(&tree, items[1]), (2, 3));
    memo.clear();
    assert_eq!(memo.of(&tree, items[2]), (3, 3));
}
