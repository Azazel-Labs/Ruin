//! The picked element's box as rings, its margin around its border around its padding around its content, each side with
//! its pixels. A ring the element can't have isn't there.

use super::px;
use super::sections::Row;
use crate::document::{Document, NodeId};
use crate::outline::{BoxSizes, Details};
use crate::widgets::{Ui, Var};

const RINGS: &str = concat!(
    r#"<div class="rf-rings">"#,
    r#"<div class="rf-ring margin"><span class="rf-ring-name">margin</span><span class="rf-side"></span><div class="rf-ring-row"><span class="rf-side"></span>"#,
    r#"<div class="rf-ring border"><span class="rf-ring-name">border</span><span class="rf-side"></span><div class="rf-ring-row"><span class="rf-side"></span>"#,
    r#"<div class="rf-ring padding"><span class="rf-ring-name">padding</span><span class="rf-side"></span><div class="rf-ring-row"><span class="rf-side"></span>"#,
    r#"<div class="rf-content"><span class="rf-length"></span><span>×</span><span class="rf-length"></span></div>"#,
    r#"<span class="rf-side"></span></div><span class="rf-side"></span></div>"#,
    r#"<span class="rf-side"></span></div><span class="rf-side"></span></div>"#,
    r#"<span class="rf-side"></span></div><span class="rf-side"></span></div>"#,
    r#"</div>"#
);

/// The elements in `root` with a class, in document order.
fn with_class(panel: &Document, root: NodeId, class: &str) -> Vec<NodeId> {
    let has = |n: &NodeId| {
        panel
            .attr(*n, "class")
            .is_some_and(|c| c.split(' ').any(|c| c == class))
    };
    panel.tree().descendants(root).filter(has).collect()
}

/// Builds the rings under the title of the details in `section`, showing the sizes of what's in `shown`.
pub(super) fn mount(ui: &mut Ui, panel: &mut Document, section: NodeId, shown: Var<Details>) {
    let root = ui.element(panel, section, RINGS);
    if let [title, ..] = with_class(panel, section, "rf-title")[..] {
        let title = panel.tree().node(title);
        if let (Some(details), next) = (title.parent(), title.next_sibling()) {
            _ = panel.move_node(root, details, next);
        }
    }
    let all = |class: &str| with_class(panel, root, class);
    let rings = all("rf-ring");
    let content = all("rf-content");
    let lengths = all("rf-length");
    // Of each ring, its own four in document order: top, left, right, bottom.
    let sides: Vec<Vec<NodeId>> = rings
        .iter()
        .map(|&ring| {
            let tree = panel.tree();
            let mut own = all("rf-side");
            own.retain(|&n| tree.ancestors(n).find(|a| rings.contains(a)) == Some(ring));
            own
        })
        .collect();
    ui.effect(panel, move |doc| {
        let sizes = shown.with(|d| d.sizes);
        doc.set_class(root, "none", sizes.is_none());
        let s = sizes.unwrap_or_default();
        for ((&ring, own), [top, right, bottom, left]) in rings.iter().zip(&sides).zip([s.margin, s.border, s.padding])
        {
            let there = [top, left, right, bottom];
            doc.set_class(ring, "bare", there.iter().all(Option::is_none));
            for (&n, side) in own.iter().zip(there) {
                doc.set_text(n, &side.map_or_else(|| "\u{2013}".to_owned(), px));
            }
        }
        for ((&n, length), set) in lengths.iter().zip(s.content).zip(s.set) {
            doc.set_text(n, &px(length));
            doc.set_class(n, "set", set);
        }
        for &n in &content {
            doc.set_attr(n, "title", Some(content_words(s.set)));
        }
    });
}

/// What the content's width and height come from.
fn content_words(set: [bool; 2]) -> &'static str {
    match set {
        [true, true] => "The content's width and height, both set by its style",
        [true, false] => "The content's width, set by its style, and its height, which isn't",
        [false, true] => "The content's width, which its style doesn't set, and its height, which it does",
        [false, false] => "The content's width and height, neither set by its style",
    }
}

/// The rows of what's computed for the element, without those that only say again what the rings do.
pub(super) fn style_rows(d: &Details) -> Vec<Row> {
    let said = |name: &str, value: &str| {
        let Some(BoxSizes {
            padding,
            border,
            margin,
            ..
        }) = d.sizes
        else {
            return false;
        };
        let ring = match name {
            "padding" => padding,
            "border-width" => border,
            "margin" => margin,
            _ => return false,
        };
        // A percentage or `auto` says why it's that wide, and a side that isn't there that it does nothing.
        value == "0" || ring.iter().all(Option::is_some) && value.split(' ').all(|v| v == "0" || v.ends_with("px"))
    };
    d.style
        .iter()
        .filter(|(name, value)| !said(name, value))
        .map(|(name, value)| Row {
            name: (*name).to_owned(),
            value: value.clone(),
        })
        .collect()
}
