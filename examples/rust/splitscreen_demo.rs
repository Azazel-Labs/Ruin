//! Four players on one screen, each searching their own stash (examples/splitscreen.html). Every player types
//! on their own on-screen keyboard, in a layout of their own, driven by their own pad: their focus moves over
//! their keys alone while the others go on playing, where a system keyboard would take every player's input
//! until it closed. Each frame, each list shows the items whose names hold what its player has typed.

use ruin::{Document, FocusFrom, KeyboardLayout, KeyboardMode, NodeId, User};

/// Each player's layout: a region's, then the grids made for a d-pad.
const LAYOUTS: [KeyboardLayout; 4] = [
    KeyboardLayout::Qwerty,
    KeyboardLayout::Azerty,
    KeyboardLayout::Alphabetical,
    KeyboardLayout::Dpad,
];

/// One player's search: their field, the list's items with their names in lower case, and what's showing.
struct Search {
    field: NodeId,
    items: Vec<(NodeId, String)>,
    count: NodeId,
    none: NodeId,
    query: String,
}

pub struct SplitscreenDemo {
    searches: Vec<Search>,
}

impl SplitscreenDemo {
    pub fn new(doc: &mut Document) -> SplitscreenDemo {
        let mut searches = Vec::new();
        for (i, layout) in LAYOUTS.into_iter().enumerate() {
            let n = i + 1;
            let (Some(user), Some(field), Some(list), Some(count), Some(none), Some(keys)) = (
                User::new(n as u8),
                doc.element_by_id(&format!("find{n}")),
                doc.element_by_id(&format!("items{n}")),
                doc.element_by_id(&format!("count{n}")),
                doc.element_by_id(&format!("none{n}")),
                doc.element_by_id(&format!("keys{n}")),
            ) else {
                continue;
            };
            doc.set_keyboard_mode(user, KeyboardMode::OnScreen);
            doc.set_keyboard_layout(user, layout);
            doc.focus(user, Some(field), FocusFrom::Script);
            let label = format!("Keys: {}", layout.title());
            doc.set_text(keys, &label);
            let items = doc
                .tree()
                .children(list)
                .filter(|&row| row != none && doc.tree().element(row).is_some())
                .map(|row| (row, item_name(doc, row).to_lowercase()))
                .collect();
            searches.push(Search {
                field,
                items,
                count,
                none,
                query: String::new(),
            });
        }
        SplitscreenDemo { searches }
    }
}

/// A row's name: its first text, as its icon has none.
fn item_name(doc: &Document, row: NodeId) -> String {
    let tree = doc.tree();
    tree.descendants(row)
        .filter_map(|n| tree.get(n)?.text())
        .next()
        .unwrap_or_default()
        .to_owned()
}

impl super::App for SplitscreenDemo {
    fn frame(&mut self, doc: &mut Document, _time: f64) {
        for s in &mut self.searches {
            let query = doc.value(s.field).unwrap_or_default().trim().to_lowercase();
            if query == s.query {
                continue;
            }
            let mut shown = 0;
            for (row, name) in &s.items {
                let hit = name.contains(&query);
                shown += usize::from(hit);
                doc.set_attr(*row, "hidden", (!hit).then_some(""));
            }
            doc.set_attr(s.none, "hidden", (shown > 0).then_some(""));
            let count = if query.is_empty() {
                format!("{} items", s.items.len())
            } else {
                format!("{shown} of {}", s.items.len())
            };
            doc.set_text(s.count, &count);
            s.query = query;
        }
    }
}
