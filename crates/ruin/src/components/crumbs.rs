//! Breadcrumbs: the path to where someone is, each part a button that goes back there but the last, which is here.

use crate::document::{Document, FocusFrom, NodeId, User};
use crate::dom::Tree;

/// Shows `path` in `list`, a [`BREADCRUMBS`](super::BREADCRUMBS)' body: a part whose place in it stays keeps its
/// element. When the part with the focus goes, or becomes the last, the focus goes to where they are now, as it would
/// otherwise be lost.
#[track_caller]
pub(crate) fn show_crumbs<S: AsRef<str>>(doc: &mut Document, list: NodeId, path: &[S]) {
    let inside = User::ALL.map(|u| doc.focused(u).is_some_and(|f| doc.tree().is_inside(f, list)));
    let items: Vec<NodeId> = doc.tree().children(list).collect();
    for &gone in items.iter().skip(path.len()) {
        _ = doc.remove(gone);
    }
    let mut here = None;
    for (i, part) in path.iter().enumerate() {
        let last = i + 1 == path.len();
        let old = items.get(i).copied();
        let kept = old.and_then(|li| doc.tree().children(li).next());
        let kept = kept.filter(|&n| doc.attr(n, "aria-current").is_some() == last);
        let node = kept.unwrap_or_else(|| {
            let li = old.unwrap_or_else(|| {
                doc.create_element(list, None, "li", &[])
                    .expect("the list is an element of the page")
            });
            if let Some(other) = doc.tree().children(li).next() {
                _ = doc.remove(other);
            }
            let (tag, attrs): (_, &[_]) = if last {
                let attrs = &[("class", "ru-crumb here"), ("aria-current", "page"), ("tabindex", "-1")];
                ("span", attrs)
            } else {
                ("button", &[("type", "button"), ("class", "ru-crumb")])
            };
            doc.create_element(li, None, tag, attrs)
                .expect("the list's item is an element of the page")
        });
        doc.set_text(node, part.as_ref());
        here = Some(node);
    }
    for (user, was) in User::ALL.into_iter().zip(inside) {
        if was && doc.focused(user).is_none() {
            doc.focus(user, here, FocusFrom::Script);
        }
    }
}

/// Which part of the path in `list` was clicked, when `clicked` is in one.
pub(crate) fn crumb_of(tree: &Tree, list: NodeId, clicked: NodeId) -> Option<usize> {
    tree.children(list).position(|li| tree.is_inside(clicked, li))
}
