
use crate::dom::tree::{Element, NodeKind, Tree};
use crate::dom::{Atoms, CodeSite, Span};

#[test]
fn sites_follow_copies_and_go_with_their_nodes() {
    let mut atoms = Atoms::default();
    let mut tree = Tree::new();
    let root = tree.root();
    let div = tree.create(NodeKind::Element(Element::new(atoms.intern("div"))), Span::default());
    tree.append(root, div);
    assert!(tree.site(div).is_none());
    let here = CodeSite::caller();
    tree.set_site(div, here.clone());
    assert_eq!(tree.site(div), Some(&here));
    assert!(here.file.ends_with("tests.rs") && here.line > 0 && here.column > 0);
    // One place in code is kept once, however many nodes it built.
    let copy = tree.clone_subtree(div);
    assert_eq!(tree.site(copy), Some(&here));
    assert_eq!(tree.site_id(copy), tree.site_id(div));
    // A removed node's slot, used again, starts with none.
    tree.remove(div);
    assert!(tree.site(div).is_none());
    let next = tree.create(NodeKind::Text("x".into()), Span::default());
    assert!(tree.site(next).is_none());
    tree.clear_site(copy);
    assert!(tree.site(copy).is_none());
    let c = CodeSite {
        file: "menu.c".into(),
        line: 7,
        column: 0,
        function: Some("draw".into()),
    };
    assert_eq!(c.to_string(), "menu.c:7 in draw");
}
