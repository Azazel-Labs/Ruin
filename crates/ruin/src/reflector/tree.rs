//! The outline as a tree: rows closed and opened, a filter, and the arrow keys.

#[cfg(feature = "remote")]
use std::collections::HashMap;
use std::collections::HashSet;

use crate::document::{Document, Key, NodeId};
use crate::widgets::{TreeMove, TreeRow, tree_key};

use crate::reflector::Line;

/// The rows of `all` (the whole outline, in document order) to show. Rows under a closed row are hidden. With a
/// `filter`, the rows whose label or code site hold it (in any case) show, with the rows they're in, dimmed, open
/// or closed; the `selected` row always shows.
pub(crate) fn visible(all: &[Line], closed: &HashSet<NodeId>, filter: &str, selected: Option<NodeId>) -> Vec<Line> {
    let filter = filter.trim().to_lowercase();
    if filter.is_empty() {
        let mut out = Vec::with_capacity(all.len());
        let mut hidden_below: Option<u16> = None;
        for l in all {
            if let Some(d) = hidden_below {
                if l.depth > d {
                    continue;
                }
                hidden_below = None;
            }
            let open = l.kids && !closed.contains(&l.node);
            if l.kids && !open {
                hidden_below = Some(l.depth);
            }
            out.push(Line {
                open,
                dim: false,
                ..l.clone()
            });
        }
        return out;
    }
    let hit: Vec<bool> = all
        .iter()
        .map(|l| Some(l.node) == selected || matches(l, &filter))
        .collect();
    let mut keep = hit.clone();
    // The rows a row is in, innermost last.
    let mut within: Vec<usize> = Vec::new();
    for (i, l) in all.iter().enumerate() {
        while within.last().is_some_and(|&j| all[j].depth >= l.depth) {
            within.pop();
        }
        if hit[i] {
            // A row kept already has the rows it's in kept.
            for &j in within.iter().rev() {
                if std::mem::replace(&mut keep[j], true) {
                    break;
                }
            }
        }
        within.push(i);
    }
    let mut out: Vec<Line> = all
        .iter()
        .zip(&hit)
        .zip(&keep)
        .filter(|(_, keep)| **keep)
        .map(|((l, hit), _)| Line {
            open: false,
            dim: !hit,
            ..l.clone()
        })
        .collect();
    for i in 0..out.len() {
        out[i].open = out.get(i + 1).is_some_and(|next| next.depth > out[i].depth);
    }
    out
}

/// The rows of `all` (the whole outline) that are widgets the app's code built (they have a site of their own),
/// each as deep as the widgets it's in: the parts widgets are made of, and markup, are left out.
pub(crate) fn widgets_only(all: &[Line]) -> Vec<Line> {
    let mut out: Vec<Line> = Vec::new();
    // The outline depths of the widgets the row is in.
    let mut within: Vec<u16> = Vec::new();
    for l in all {
        while within.last().is_some_and(|&d| d >= l.depth) {
            within.pop();
        }
        if !l.site.is_empty() {
            out.push(Line {
                depth: within.len() as u16,
                ..l.clone()
            });
            within.push(l.depth);
        }
    }
    for i in 0..out.len() {
        let kids = out.get(i + 1).is_some_and(|next| next.depth > out[i].depth);
        out[i].kids = kids;
        out[i].open = kids;
    }
    out
}

/// The widget `node` is, or is part of, in `all` (the whole outline): itself when it has a site of its own, or the
/// nearest row it's in that does. `None` when it's in no widget.
pub(crate) fn widget_of(all: &[Line], node: NodeId) -> Option<NodeId> {
    let own = |n: NodeId| all.iter().any(|l| l.node == n && !l.site.is_empty());
    if own(node) {
        return Some(node);
    }
    containers(all, node).into_iter().find(|&n| own(n))
}

/// Whether row `l` holds `filter` (lowercase) in its label or its code site.
fn matches(l: &Line, filter: &str) -> bool {
    l.label.to_lowercase().contains(filter) || l.site.to_lowercase().contains(filter)
}

/// The rows `node` is in, in `all` (the whole outline), outermost last.
pub(crate) fn containers(all: &[Line], node: NodeId) -> Vec<NodeId> {
    let Some(at) = all.iter().position(|l| l.node == node) else {
        return Vec::new();
    };
    let mut depth = all[at].depth;
    let mut out = Vec::new();
    for l in all[..at].iter().rev() {
        if l.depth < depth {
            out.push(l.node);
            depth = l.depth;
            if depth == 0 {
                break;
            }
        }
    }
    out
}

/// Which element of `new` is which of `old`, the whole outlines of a page and of the same page loaded again: the one with
/// the same tag in the same place. `None` when they share an element, so that it's still the same page.
#[cfg(feature = "remote")]
pub(crate) fn same_places(old: &[Line], new: &[Line]) -> Option<HashMap<NodeId, NodeId>> {
    let before: HashSet<NodeId> = old.iter().map(|l| l.node).collect();
    if old.is_empty() || new.is_empty() || new.iter().any(|l| before.contains(&l.node)) {
        return None;
    }
    let now: HashMap<_, _> = places(new).into_iter().collect();
    let same = |(place, node)| Some((node, *now.get(&place)?));
    Some(places(old).into_iter().filter_map(same).collect())
}

/// Where each row of `all` (the whole outline) is: its tag, and its index among the rows beside it at each level.
#[cfg(feature = "remote")]
fn places(all: &[Line]) -> Vec<((&str, Vec<u32>), NodeId)> {
    let mut path: Vec<u32> = Vec::new();
    all.iter()
        .map(|l| {
            let depth = usize::from(l.depth);
            let i = path.get(depth).map_or(0, |i| i + 1);
            path.resize(depth, 0);
            path.push(i);
            let tag = l.label.split(['#', '.', ' ']).next().unwrap_or_default();
            ((tag, path.clone()), l.node)
        })
        .collect()
}

/// What `key` does in the outline's shown `rows`, from the `selected` row's place.
pub(crate) fn key(rows: &[Line], selected: Option<NodeId>, key: Key) -> TreeMove {
    let Some(at) = selected.and_then(|s| rows.iter().position(|l| l.node == s)) else {
        return match key {
            Key::Down | Key::Home if !rows.is_empty() => TreeMove::Focus(0),
            _ => TreeMove::Stay,
        };
    };
    let shown: Vec<TreeRow> = rows
        .iter()
        .map(|l| TreeRow {
            depth: l.depth,
            open: l.open,
            leaf: !l.kids,
        })
        .collect();
    tree_key(&shown, at, key)
}

/// The outline's element in panel document `panel`.
pub(crate) fn outline(panel: &Document) -> Option<NodeId> {
    let class = panel.atoms().get("rf-outline")?;
    let tree = panel.tree();
    tree.descendants(tree.root())
        .find(|&n| tree.element(n).is_some_and(|e| e.has_class(class)))
}

/// The element of row `i` of panel document `panel`'s outline, and the button in it that picks it.
pub(crate) fn row(panel: &Document, i: usize) -> Option<(NodeId, Option<NodeId>)> {
    let pick = panel.atoms().get("rf-pick");
    let tree = panel.tree();
    let row =
        outline(panel).and_then(|outline| tree.children(outline).filter(|&c| tree.element(c).is_some()).nth(i))?;
    let button = pick.and_then(|pick| {
        tree.children(row)
            .find(|&c| tree.element(c).is_some_and(|e| e.has_class(pick)))
    });
    Some((row, button))
}

#[cfg(test)]
mod tests {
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
}
