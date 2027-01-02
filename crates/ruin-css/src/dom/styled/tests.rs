use crate::dom::tree::{Element, NodeKind, Tree};
use crate::dom::{Atoms, Span};
use crate::{Change, SetError};

#[test]
fn what_styles_an_element_follows_copies_and_goes_with_it() {
    let mut atoms = Atoms::default();
    let (boat, harbour) = (atoms.intern("Boat"), atoms.intern("Harbour"));
    let mut tree = Tree::new();
    let root = tree.root();
    let element = |tree: &mut Tree, atoms: &mut Atoms| {
        let n = tree.create(NodeKind::Element(Element::new(atoms.intern("div"))), Span::default());
        tree.append(root, n);
        n
    };
    let div = element(&mut tree, &mut atoms);
    assert!(tree.styled_by(div).is_empty());
    assert_eq!(tree.set_styled_by(div, &[]), Change::Unchanged);
    assert_eq!(tree.set_styled_by(div, &[boat, harbour]), Change::Changed);
    assert_eq!(tree.set_styled_by(div, &[boat, harbour]), Change::Unchanged);
    assert_eq!(tree.styled_by(div), [boat, harbour]);
    let copy = tree.clone_subtree(div);
    assert_eq!(tree.styled_by(copy), [boat, harbour]);
    let mut other = Tree::new();
    let grafted = other.graft(&tree, div);
    assert_eq!(other.styled_by(grafted), [boat, harbour]);
    assert_eq!(tree.set_styled_by(copy, &[harbour]), Change::Changed);
    assert_eq!(tree.styled_by(div), [boat, harbour]);
    // A removed element's slot, used again, starts with none.
    tree.remove(div);
    assert!(tree.styled_by(div).is_empty());
    assert_eq!(tree.set_styled_by(div, &[boat]), Change::Failed(SetError::Gone));
    let next = element(&mut tree, &mut atoms);
    assert_eq!(next.index(), div.index());
    assert!(tree.styled_by(next).is_empty());
    let text = tree.create(NodeKind::Text("x".into()), Span::default());
    assert_eq!(tree.set_styled_by(text, &[boat]), Change::Failed(SetError::NotTaken));
}
