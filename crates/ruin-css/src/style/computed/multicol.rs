//! CSS Multi-column Layout's properties and CSS Fragmentation's breaks: how many columns a box lays its content
//! out in and how wide (`column-count`, `column-width`), how they're filled (`column-fill`), what spans them
//! (`column-span`), and where their content may break between columns (`break-before`, `break-after`,
//! `break-inside`, `orphans`, `widows`). Rare, so kept together in one group that most styles don't have. The lines
//! drawn between them are in it too, as [`super::GapRules`], and so are `fit-tolerance`, `grid-lanes-direction` and
//! `grid-lanes-pack`, of the boxes that stack their items in lanes.

use std::sync::{Arc, LazyLock};

use super::{ComputedStyle, GapRules};
use crate::style::values::Length;

/// The multi-column and break properties an element has; [`ComputedStyle::columns`] has them, initial where
/// unset.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Columns {
    /// `column-count`: `None` for `auto`.
    pub count: Option<u32>,
    /// `column-width`: `None` for `auto`. A length, never a percentage.
    pub width: Option<Length>,
    pub fill: ColumnFill,
    /// `column-span: all`: the box spans every column of the multi-column box it's in.
    pub span: bool,
    pub break_before: Break,
    pub break_after: Break,
    pub break_inside: BreakInside,
    /// `orphans` and `widows` (inherited): the fewest lines of a block left at the end of a column before a
    /// break, and carried to the start of the next one.
    pub orphans: u32,
    pub widows: u32,
    /// `fit-tolerance`: how much longer than the shortest a lane of `display: grid-lanes` may be and still take the next
    /// item in turn. `None` is `normal`, and an infinite length `infinite`.
    pub fit_tolerance: Option<Length>,
    /// `grid-lanes-direction`.
    pub lanes_direction: LanesDirection,
    /// `grid-lanes-pack`: whether it's `dense`, so that items go back to fill the room others left.
    pub lanes_dense: bool,
    /// The lines in its gaps, which grids and flex boxes have too; `None` when all of that is initial. See
    /// [`ComputedStyle::gap_rules`].
    pub rules: Option<Arc<GapRules>>,
}

impl Default for Columns {
    fn default() -> Columns {
        Columns {
            count: None,
            width: None,
            fill: ColumnFill::Balance,
            span: false,
            break_before: Break::Auto,
            break_after: Break::Auto,
            break_inside: BreakInside::Auto,
            orphans: 2,
            widows: 2,
            fit_tolerance: None,
            lanes_direction: LanesDirection::default(),
            lanes_dense: false,
            rules: None,
        }
    }
}

impl Columns {
    /// Whether a box with these lays its content out in columns: `column-count` or `column-width` isn't `auto`.
    pub fn multicol(&self) -> bool {
        self.count.is_some() || self.width.is_some()
    }
}

/// What a child inherits of a parent's group: `orphans` and `widows`, the rest initial; `None` when that's all
/// initial. The parent's own group is shared when it has nothing else.
pub(super) fn inherited(parent: &Option<Arc<Columns>>) -> Option<Arc<Columns>> {
    let c = parent.as_deref()?;
    let initial = Columns::default();
    if c.orphans == initial.orphans && c.widows == initial.widows {
        return None;
    }
    let child = Columns {
        orphans: c.orphans,
        widows: c.widows,
        ..initial
    };
    if *c == child {
        parent.clone()
    } else {
        Some(Arc::new(child))
    }
}

/// `grid-lanes-direction`: which way the lanes of `display: grid-lanes` go, and from which ends they're filled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LanesDirection {
    /// Whether the lanes are rows. `None` says neither: they're rows if those alone have a template.
    pub rows: Option<bool>,
    /// `fill-reverse`: items stack from the far end of the lanes.
    pub fill_reverse: bool,
    /// `track-reverse`: items take the last lane first.
    pub track_reverse: bool,
}

/// `column-fill`: how a multi-column box's content is shared between its columns.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColumnFill {
    /// Balanced: the columns are as short as they can be with the content in as many as there are. The initial
    /// value.
    #[default]
    Balance,
    /// Filled one after another, each as tall as the box (balanced when its height isn't set).
    Auto,
    /// `balance-all`: balanced in every fragment; Ruin's multi-column boxes aren't themselves broken across
    /// pages, so this is `balance`.
    BalanceAll,
}

/// `break-before` and `break-after`: whether content breaks to a new column at a box's edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Break {
    #[default]
    Auto,
    /// `avoid` and `avoid-column`: no break here if there's another place for it.
    Avoid,
    /// `column`, `always` and `all`: always a break here.
    Column,
    /// `avoid-page`, `page`, `left`, `right`, `recto` and `verso`: breaks between pages, which Ruin doesn't
    /// lay out (as in a browser's window, they do nothing in a multi-column box).
    Page,
}

/// `break-inside`: whether content breaks between columns inside a box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BreakInside {
    #[default]
    Auto,
    /// `avoid` and `avoid-column`: not inside the box if it fits in a column.
    Avoid,
    /// `avoid-page`: between pages only, which Ruin doesn't lay out.
    AvoidPage,
}

impl ComputedStyle {
    /// The multi-column and break properties' values.
    pub fn columns(&self) -> &Columns {
        static INITIAL: LazyLock<Columns> = LazyLock::new(Columns::default);
        self.multicol.as_deref().unwrap_or(&INITIAL)
    }

    /// Whether its content is laid out in columns as `other`'s is, and its gaps are noted for their lines as its are:
    /// the lines themselves are drawn over a layout.
    pub(super) fn same_columns(&self, other: &ComputedStyle) -> bool {
        let of = |s: &ComputedStyle| Columns {
            rules: None,
            ..s.columns().clone()
        };
        self.multicol == other.multicol || (of(self) == of(other) && self.has_gap_rules() == other.has_gap_rules())
    }

    /// Whether it lays its content out in columns (see [`Columns::multicol`]).
    pub fn is_multicol(&self) -> bool {
        self.multicol.as_deref().is_some_and(Columns::multicol)
    }

    pub(crate) fn set_columns(&mut self, change: impl FnOnce(&mut Columns)) {
        let mut c = self.multicol.as_deref().cloned().unwrap_or_default();
        change(&mut c);
        self.multicol = (c != Columns::default()).then(|| Arc::new(c));
    }
}
