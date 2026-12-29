//! CSS Gap Decorations' properties: the lines drawn in the gaps between a grid's tracks, a flex box's items and
//! lines, and a multi-column box's columns (`column-rule-*`, `row-rule-*`, `rule-overlap`). Kept with the
//! multi-column properties, in the group that most styles don't have.

use std::sync::{Arc, LazyLock};

use super::{BorderStyle, ComputedStyle};
use crate::style::values::{ColorValue, Length, LengthCtx};

/// The gap decoration properties an element has; [`ComputedStyle::gap_rules`] has them, initial where unset.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GapRules {
    /// `column-rule-*`: the lines in the gaps between columns, which go down.
    pub column: GapRule,
    /// `row-rule-*`: the lines in the gaps between rows, which go across.
    pub row: GapRule,
    /// `rule-overlap: column-over-row`: which are drawn over the others where they cross.
    pub column_over_row: bool,
}

/// Which gaps a rule property is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleAxis {
    Column,
    Row,
}

/// The lines in one axis' gaps.
#[derive(Clone, Debug, PartialEq)]
pub struct GapRule {
    /// `*-rule-width`, `*-rule-style` and `*-rule-color`: each line is drawn as a border's side is, with the value its
    /// gap has of each list.
    pub width: RuleList<Length>,
    pub style: RuleList<BorderStyle>,
    pub color: RuleList<ColorValue>,
    /// `*-rule-break`: where a line stops for the gaps that cross its own.
    pub breaks: RuleBreak,
    /// `*-rule-visibility-items`: beside which items a line is drawn.
    pub items: RuleItems,
    /// `*-rule-inset-*`: how far a line stops short of its gap's ends (`cap-start`, `cap-end`), and of the lines it
    /// meets (`junction-start`, `junction-end`).
    pub inset: [RuleInset; 4],
}

impl Default for GapRule {
    fn default() -> GapRule {
        GapRule {
            width: RuleList::One(Length::Px(3.0)),
            style: RuleList::One(BorderStyle::None),
            color: RuleList::One(ColorValue::CurrentColor),
            breaks: RuleBreak::Normal,
            items: RuleItems::Normal,
            inset: [RuleInset::ZERO; 4],
        }
    }
}

impl GapRule {
    /// Whether any gap may have a line: a style isn't `none`.
    pub fn draws(&self) -> bool {
        self.style.values().any(|s| *s != BorderStyle::None)
    }
}

impl GapRules {
    pub fn axis(&self, axis: RuleAxis) -> &GapRule {
        match axis {
            RuleAxis::Column => &self.column,
            RuleAxis::Row => &self.row,
        }
    }

    pub(crate) fn axis_mut(&mut self, axis: RuleAxis) -> &mut GapRule {
        match axis {
            RuleAxis::Column => &mut self.column,
            RuleAxis::Row => &mut self.row,
        }
    }
}

/// The values a list gives an axis' gaps, one after another: `red, repeat(auto, blue, green), red`.
#[derive(Clone, Debug, PartialEq)]
pub enum RuleList<T> {
    /// One value, which every gap has.
    One(T),
    Many(Arc<RuleValues<T>>),
}

/// A list of more than one value (see [`RuleList`]).
#[derive(Clone, Debug, PartialEq)]
pub struct RuleValues<T> {
    /// The values before `repeat(auto, ...)`, or all of them without one.
    pub before: Vec<RuleRepeat<T>>,
    /// What `repeat(auto, ...)` repeats for the gaps the others leave; empty without one.
    pub auto: Vec<T>,
    /// The values after it, for the last gaps.
    pub after: Vec<RuleRepeat<T>>,
}

/// `repeat(times, values)`; values written out are repeated once.
#[derive(Clone, Debug, PartialEq)]
pub struct RuleRepeat<T> {
    pub times: u32,
    pub values: Vec<T>,
}

impl<T> RuleRepeat<T> {
    fn len(&self) -> u64 {
        u64::from(self.times) * self.values.len() as u64
    }
}

impl<T> RuleList<T> {
    /// The value of gap `k` of `count`.
    pub fn get(&self, k: usize, count: usize) -> &T {
        let list = match self {
            RuleList::One(v) => return v,
            RuleList::Many(list) => list,
        };
        let len = |r: &[RuleRepeat<T>]| r.iter().map(RuleRepeat::len).sum::<u64>();
        let at = |r: &'_ [RuleRepeat<T>], mut k: u64| -> (usize, usize) {
            for (i, r) in r.iter().enumerate() {
                if k < r.len() {
                    return (i, (k % r.values.len() as u64) as usize);
                }
                k -= r.len();
            }
            (0, 0)
        };
        let (k, count, first) = (k as u64, count as u64, len(&list.before));
        if list.auto.is_empty() {
            let (i, v) = at(&list.before, k % first.max(1));
            return &list.before[i].values[v];
        }
        if k < first {
            let (i, v) = at(&list.before, k);
            return &list.before[i].values[v];
        }
        // The last gaps, but for those the first values have.
        let last = len(&list.after).min(count.saturating_sub(first));
        if last > 0 && k >= count - last {
            let (i, v) = at(&list.after, k - (count - last));
            return &list.after[i].values[v];
        }
        &list.auto[((k - first) % list.auto.len() as u64) as usize]
    }

    /// Each value written in it.
    pub fn values(&self) -> impl Iterator<Item = &T> {
        let (one, many) = match self {
            RuleList::One(v) => (Some(v), None),
            RuleList::Many(list) => (None, Some(&**list)),
        };
        one.into_iter().chain(many.into_iter().flat_map(|l| {
            l.before
                .iter()
                .flat_map(|r| &r.values)
                .chain(&l.auto)
                .chain(l.after.iter().flat_map(|r| &r.values))
        }))
    }

    /// The list with `f` of each value.
    pub(crate) fn map<U>(&self, f: impl Fn(&T) -> U) -> RuleList<U> {
        let runs = |r: &[RuleRepeat<T>]| {
            r.iter()
                .map(|r| RuleRepeat {
                    times: r.times,
                    values: r.values.iter().map(&f).collect(),
                })
                .collect()
        };
        match self {
            RuleList::One(v) => RuleList::One(f(v)),
            RuleList::Many(l) => RuleList::Many(Arc::new(RuleValues {
                before: runs(&l.before),
                auto: l.auto.iter().map(&f).collect(),
                after: runs(&l.after),
            })),
        }
    }
}

/// `column-rule-break` and `row-rule-break`: where a line stops for the gaps that cross its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RuleBreak {
    /// In a grid, only at the items that span its gap, and where a line meets the side of another; in a flex box
    /// nowhere; between a multi-column box's columns, at what spans them.
    #[default]
    Normal,
    /// Nowhere: from one end of its gap to the other, behind the items that span it.
    None,
    /// At each gap that crosses it.
    Intersection,
}

/// `column-rule-visibility-items` and `row-rule-visibility-items`: beside which items a line is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RuleItems {
    /// All of it, but between a multi-column box's columns only beside two with content.
    #[default]
    Normal,
    /// All of it.
    All,
    /// Where an item is on at least one side.
    Around,
    /// Where items are on both sides.
    Between,
}

/// How far a line stops short of an end of its gap, or of a line it meets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RuleInset {
    /// Its percentages are of the width of the gap that crosses there. Past the end when negative.
    Length(Length),
    /// `overlap-join`: up to the far edge of the line it meets, so that the two make a corner.
    OverlapJoin,
}

impl RuleInset {
    pub const ZERO: RuleInset = RuleInset::Length(Length::Px(0.0));

    /// How far in pixels, with `crossing` the width of the gap that crosses there and `rule` that of the line it meets,
    /// if it meets one.
    pub fn resolve(self, crossing: f32, rule: Option<f32>, ctx: &LengthCtx) -> f32 {
        match (self, rule) {
            (RuleInset::Length(l), _) => l.resolve(crossing, ctx),
            (RuleInset::OverlapJoin, Some(rule)) => -0.5 * (crossing + rule),
            (RuleInset::OverlapJoin, None) => 0.0,
        }
    }
}

impl ComputedStyle {
    /// The gap decoration properties' values.
    pub fn gap_rules(&self) -> &GapRules {
        static INITIAL: LazyLock<GapRules> = LazyLock::new(GapRules::default);
        self.own_gap_rules().unwrap_or(&INITIAL)
    }

    fn own_gap_rules(&self) -> Option<&GapRules> {
        self.multicol.as_deref()?.rules.as_deref()
    }

    /// Whether its gaps may have lines: one of its rules' styles isn't `none`.
    pub fn has_gap_rules(&self) -> bool {
        self.own_gap_rules().is_some_and(|r| r.column.draws() || r.row.draws())
    }

    pub(crate) fn set_gap_rules(&mut self, change: impl FnOnce(&mut GapRules)) {
        let mut r = self.gap_rules().clone();
        change(&mut r);
        self.set_columns(|c| c.rules = (r != GapRules::default()).then(|| Arc::new(r)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(times: u32, values: &[i32]) -> RuleRepeat<i32> {
        RuleRepeat {
            times,
            values: values.to_vec(),
        }
    }

    fn all(list: &RuleList<i32>, count: usize) -> Vec<i32> {
        (0..count).map(|k| *list.get(k, count)).collect()
    }

    #[test]
    fn a_list_gives_each_gap_its_value() {
        let many = |before, auto: &[i32], after| {
            RuleList::Many(Arc::new(RuleValues {
                before,
                auto: auto.to_vec(),
                after,
            }))
        };
        assert_eq!(all(&RuleList::One(7), 3), [7, 7, 7]);
        // Without an auto repeat the list starts over.
        let list = many(vec![run(1, &[1]), run(2, &[2, 3])], &[], vec![]);
        assert_eq!(all(&list, 7), [1, 2, 3, 2, 3, 1, 2]);
        // With one, the values after it are the last gaps', and those before it come first.
        let list = many(vec![run(1, &[1])], &[2, 3], vec![run(1, &[8, 9])]);
        assert_eq!(all(&list, 7), [1, 2, 3, 2, 3, 8, 9]);
        assert_eq!(all(&list, 3), [1, 8, 9]);
        assert_eq!(all(&list, 2), [1, 8]);
        assert_eq!(all(&list, 1), [1]);
        // Counts too big to write out.
        let list = many(vec![run(u32::MAX, &[1, 2]), run(1, &[3])], &[], vec![]);
        assert_eq!(all(&list, 4), [1, 2, 1, 2]);
    }
}
