//! Property grids, done the same way by every front end: the divider all of a grid's rows follow, which rows a
//! search leaves, and the stripes of the rows shown.

use std::fmt::Write as _;

use crate::document::{Document, NodeId};

use crate::components::{contains_folded, split_fraction};

/// How a property grid is shown, for the app to keep (and save, and share between grids): where its divider is and
/// what it's filtered by. The default is the theme's divider and every row.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PropsView {
    /// The names' share of the grid's width, 0 to 1: the divider every row follows. `None` until it's dragged: the
    /// theme's `--ru-key-width`.
    pub split: Option<f32>,
    /// Shows only the rows with this in their name, in any case, with the groups they're in opened. A group whose
    /// own name has it keeps all its rows.
    pub filter: String,
    /// Shows only the rows changed from their default.
    pub modified_only: bool,
}

impl PropsView {
    /// Whether some rows may be left out.
    pub fn is_filtering(&self) -> bool {
        self.modified_only || !self.filter.is_empty()
    }

    /// Whether a row named `name` is what the search looks for.
    pub fn matches(&self, name: &str) -> bool {
        contains_folded(name, &self.filter)
    }
}

/// The share of property grid `grid`'s width its names get with its divider dragged to (`x`, `y`) on the page:
/// `None` when the grid isn't drawn, or is too narrow to share.
pub fn props_split(doc: &Document, grid: NodeId, x: f32, y: f32) -> Option<f32> {
    let (at, _) = doc.fraction_in(grid, x, y)?;
    split_fraction(at, doc.element_rect(grid)?.w)
}

/// Writes the style that puts a property grid's divider at `split` ([`PropsView::split`]) into `out`: nothing for
/// the theme's.
pub fn write_props_style(split: Option<f32>, out: &mut String) {
    if let Some(split) = split {
        // To a hundredth of a percent: a fraction of a pixel, as it's dragged by the pixel.
        _ = write!(
            out,
            "--ru-key-width: {}%",
            (split.clamp(0.0, 1.0) * 10000.0).round() / 100.0
        );
    }
}

/// Gives every other row of property grid `grid` the class `alt`, counting the rows shown in the order they're
/// shown in: into open (or `found`) groups and past closed ones, and leaving out what's filtered (`off`) or `hidden`. Headers
/// aren't counted. For a grid whose rows a builder doesn't number itself; run it when a row or a group in it changes.
pub fn stripe_props(doc: &mut Document, grid: NodeId) {
    let class = |name: &str| doc.atoms().get(name);
    let Some(row) = class("ru-prop") else { return };
    let (group, node, open, found, rows, off, inner) = (
        class("ru-pgroup"),
        class("ru-pnode"),
        class("open"),
        class("found"),
        class("ru-rows"),
        class("off"),
        class("ru-props"),
    );
    let hidden = class("hidden");
    let tree = doc.tree();
    let mut shown = Vec::new();
    // What's still to visit, the next last.
    let mut todo: Vec<NodeId> = tree.children(grid).collect();
    todo.reverse();
    while let Some(n) = todo.pop() {
        let Some(e) = tree.element(n) else { continue };
        let has = |c: Option<crate::dom::Atom>| c.is_some_and(|c| e.has_class(c));
        if has(off) || has(inner) || hidden.is_some_and(|h| e.attr(h).is_some()) {
            continue;
        }
        if e.has_class(row) {
            shown.push(n);
            continue;
        }
        let closed = (has(group) || has(node)) && !has(open) && !has(found);
        let from = todo.len();
        for c in tree.children(n) {
            let under = tree
                .element(c)
                .is_some_and(|e| rows.is_some_and(|rows| e.has_class(rows)));
            if !(closed && under) {
                todo.push(c);
            }
        }
        todo[from..].reverse();
    }
    for (i, n) in shown.into_iter().enumerate() {
        doc.set_class(n, "alt", i % 2 == 1);
    }
}

/// Shows the rows of property grid `grid` that `view` leaves, and stripes them ([`stripe_props`]): the others get the
/// class `off`, and the groups and rows that hold one it finds get `found`, which opens them. A row's name is its text,
/// and it's changed from its default with the class `modified`. When the search finds none, the grid says so. For a grid whose rows a builder doesn't filter itself.
pub fn filter_props(doc: &mut Document, grid: NodeId, view: &PropsView) {
    let mut marks = Vec::new();
    let any = find(doc, grid, view, false, &mut marks);
    for (n, off, found) in marks {
        doc.set_class(n, "off", off);
        doc.set_class(n, "found", found);
    }
    say_none(doc, grid, !any && !view.filter.is_empty());
    stripe_props(doc, grid);
}

/// Keeps room at property grid `grid`'s right edge (the class `gutter`) while a row in it has an arrow back to its
/// default, or is a list's item, with a cross. Rows in what's closed don't count, unless `all` do: a search looks
/// into those.
#[cfg(feature = "widgets")]
pub(crate) fn props_gutter(doc: &mut Document, grid: NodeId, all: bool) {
    let tree = doc.tree();
    let is = |n: NodeId, class: &str| {
        let atom = doc.atoms().get(class);
        atom.is_some_and(|a| tree.element(n).is_some_and(|e| e.has_class(a)))
    };
    let mut todo: Vec<NodeId> = tree.children(grid).collect();
    let mut gutter = false;
    while let Some(n) = todo.pop() {
        if is(n, "ru-props") {
            continue;
        }
        if is(n, "ru-reset") || (is(n, "ru-prop") && is(n, "item")) {
            gutter = true;
            break;
        }
        let closed = !all && (is(n, "ru-pgroup") || is(n, "ru-pnode")) && !is(n, "open");
        todo.extend(tree.children(n).filter(|&c| !(closed && is(c, "ru-rows"))));
    }
    doc.set_class(grid, "gutter", gutter);
}

/// What a property grid says when its search finds no row.
pub(crate) const NO_MATCH: &str = "No properties match";

/// Puts [`NO_MATCH`] at the end of property grid `grid`, or takes it away.
fn say_none(doc: &mut Document, grid: NodeId, none: bool) {
    let tree = doc.tree();
    let class = doc.atoms().get("ru-none");
    let is = |n: &NodeId| class.is_some_and(|c| tree.element(*n).is_some_and(|e| e.has_class(c)));
    let there = tree.children(grid).find(is);
    let last = there.is_some_and(|n| tree.children(grid).last() == Some(n));
    match there {
        // Rows came after it, or it's not to be said now.
        Some(n) if !none || !last => _ = doc.remove(n),
        None => {}
        Some(_) => return,
    }
    if none && let Ok(n) = doc.create_element(grid, None, "p", &[("class", "ru-text ru-none")]) {
        _ = doc.create_text(n, None, NO_MATCH);
    }
}

/// Notes in `marks` which of the rows in `at` are left out, and which opened: whether one shows. `named` when a group
/// around them is what's searched for.
fn find(doc: &Document, at: NodeId, view: &PropsView, named: bool, marks: &mut Vec<(NodeId, bool, bool)>) -> bool {
    let tree = doc.tree();
    let has = |n: NodeId, class: &str| {
        let atom = doc.atoms().get(class);
        atom.is_some_and(|a| tree.element(n).is_some_and(|e| e.has_class(a)))
    };
    let child = |n: NodeId, class: &str| tree.children(n).find(|&c| has(c, class));
    let name = |n: Option<NodeId>| -> String {
        let texts = n.into_iter().flat_map(|n| tree.descendants(n));
        texts.filter_map(|n| tree.get(n)?.text()).collect()
    };
    let shows = |name: &str, modified: bool| (named || view.matches(name)) && (modified || !view.modified_only);
    let mut any = false;
    for n in tree.children(at) {
        if tree.element(n).is_none() || has(n, "ru-props") {
            continue;
        }
        let (group, node) = (has(n, "ru-pgroup"), has(n, "ru-pnode"));
        let shown = if group || node {
            let head = child(n, if group { "ru-head" } else { "ru-prop" });
            let label = match head {
                Some(row) if node => name(child(row, "ru-key")),
                head => name(head),
            };
            let named = named || (!view.filter.is_empty() && view.matches(&label));
            let inside = child(n, "ru-rows").is_some_and(|rows| find(doc, rows, view, named, marks));
            let shown = inside || shows(&label, head.is_some_and(|h| has(h, "modified")));
            marks.push((n, !shown, inside && view.is_filtering()));
            shown
        } else if has(n, "ru-prop") {
            let shown = shows(&name(child(n, "ru-key")), has(n, "modified"));
            marks.push((n, !shown, false));
            shown
        } else {
            find(doc, n, view, named, marks)
        };
        any |= shown;
    }
    any
}

/// Turns the controls in `node` off or back on, all but the arrow back to the default and a list's cross: a property's
/// while its checkbox is off.
#[cfg(any(feature = "im", feature = "widgets"))]
pub(crate) fn disable_controls(doc: &mut Document, node: NodeId, off: bool) {
    let keeps = doc.atoms().get("ru-reset");
    let slider = doc.atoms().get("ru-track");
    let tree = doc.tree();
    let controls: Vec<NodeId> = tree
        .descendants(node)
        .filter(|&n| {
            tree.element(n).is_some_and(|e| {
                (matches!(doc.atoms().name(e.tag), "button" | "input" | "textarea" | "select")
                    && !keeps.is_some_and(|c| e.has_class(c)))
                    || slider.is_some_and(|c| e.has_class(c))
            })
        })
        .collect();
    for n in controls {
        if slider.is_some_and(|c| doc.tree().element(n).is_some_and(|e| e.has_class(c))) {
            // Not a control of HTML's, so `disabled` says nothing on it. A progress bar's takes no focus either way.
            if doc.attr(n, "role") == Some("slider") {
                doc.set_attr(n, "aria-disabled", off.then_some("true"));
                doc.set_attr(n, "tabindex", (!off).then_some("0"));
            }
        } else {
            doc.set_attr(n, "disabled", off.then_some(""));
        }
    }
}
