//! The panel's sections as a dock: one tab each, stacked when the panel is narrow and side by side when it has
//! room, and the rows its tables show.

use crate::widgets::{Dock, DockLayout, PanelOptions};

/// The sections, in the order the narrow layout's tabs list them after the outline.
pub(crate) const ELEMENTS: &str = "Elements";
pub(crate) const PROPERTIES: &str = "Properties";
pub(crate) const CASCADE: &str = "Cascade";
pub(crate) const EVENTS: &str = "Events";
pub(crate) const MOTION: &str = "Motion";
pub(crate) const DRAW: &str = "Draw";
pub(crate) const COST: &str = "Cost";
pub(crate) const PROBLEMS: &str = "Problems";

/// Every section.
pub(crate) const ALL: [&str; 8] = [ELEMENTS, PROPERTIES, CASCADE, EVENTS, MOTION, DRAW, COST, PROBLEMS];

/// The sections that read the page itself, so can't show one on another device yet.
const HERE_ONLY: [&str; 3] = [CASCADE, EVENTS, MOTION];

/// From this wide (CSS pixels) the panel lays its sections out side by side; below [`NARROW_BELOW`] it stacks
/// them again. The gap between keeps a width near the line from flipping back and forth.
pub(crate) const WIDE_FROM: f32 = 900.0;
pub(crate) const NARROW_BELOW: f32 = 840.0;

/// The sections' first layout: narrow, the outline over a stack of the rest; wide, the outline down the left,
/// what's picked in the middle and how it's drawn and what it did on the right. Of a page `elsewhere`, on another
/// device, [`HERE_ONLY`] are left out.
pub(crate) fn layout(wide: bool, elsewhere: bool) -> DockLayout {
    let stack = |names: &[&str]| Dock::stack(names.iter().copied());
    let root = if wide {
        Dock::h(
            0.28,
            stack(&[ELEMENTS]),
            Dock::h(
                0.52,
                Dock::v(0.66, stack(&[PROPERTIES, CASCADE]), stack(&[PROBLEMS])),
                stack(&[DRAW, COST, EVENTS, MOTION]),
            ),
        )
    } else {
        Dock::v(
            0.4,
            stack(&[ELEMENTS]),
            stack(&[PROPERTIES, CASCADE, EVENTS, MOTION, DRAW, COST, PROBLEMS]),
        )
    };
    // Any section hides to the side for more room; none closes, as the panel has no way to bring it back.
    let mut layout = DockLayout::new(root).with_defaults(PanelOptions::new().auto_hide(true));
    for name in HERE_ONLY.iter().filter(|_| elsewhere) {
        layout.remove(name);
    }
    layout
}

/// Whether section `name` is shown in `layout`: the tab shown in its stack, docked, floating or hidden to a side.
pub(crate) fn shown(layout: &DockLayout, name: &str) -> bool {
    fn current(d: &Dock, name: &str) -> bool {
        match d {
            Dock::Stack { panels, current, .. } => panels.get(*current).is_some_and(|p| p == name),
            Dock::Split { first, second, .. } => current(first, name) || current(second, name),
        }
    }
    current(layout.root(), name)
        || layout.floating().iter().any(|f| current(&f.dock, name))
        || layout.collapsed().iter().any(|c| current(&c.dock, name))
}

/// A row of a table of names and values: an attribute, or a computed property.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Row {
    pub(crate) name: String,
    pub(crate) value: String,
}

/// One of the page's problems, as the Problems section lists it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Problem {
    pub(crate) index: usize,
    /// `error`, `warning` or `info`: its row's class.
    pub(crate) severity: String,
    pub(crate) text: String,
}

/// The problems [`crate::reflector::problems`] words, as rows.
pub(crate) fn problem_rows(lines: &[String]) -> Vec<Problem> {
    lines
        .iter()
        .enumerate()
        .map(|(index, line)| {
            let (severity, text) = line.split_once(' ').unwrap_or(("info", line));
            Problem {
                index,
                severity: severity.to_owned(),
                text: text.to_owned(),
            }
        })
        .collect()
}
