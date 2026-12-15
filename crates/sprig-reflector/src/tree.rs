//! The outline as a tree: rows closed and opened, a filter, and the arrow keys.

use std::collections::HashSet;

use sprig_document::{Document, Key, NodeId};
use sprig_widgets::{TreeMove, TreeRow, tree_key};

use crate::Line;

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
    use sprig_document::Document;

    fn lines() -> (Vec<Line>, Vec<NodeId>) {
        // body > (main > (p, p "Save"), aside)
        let doc = Document::from_html("t.html", "<main><p>a</p><p>Save</p></main><aside></aside>");
        let all = crate::outline(&doc);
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
