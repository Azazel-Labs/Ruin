//! The lines in a box's gaps (CSS Gap Decorations: `column-rule`, `row-rule`), between a grid's tracks, a flex box's
//! items and lines, and a multi-column box's columns. The layout has where the gaps are and what's beside each stretch
//! of one ([`crate::layout::Gaps`]); here the style says which stretches have a line, which of those are one line, and
//! how far short of its ends each stops.

use super::*;
use crate::layout::{Gap, GapKind, Gaps};
use crate::style::computed::{GapRule, GapRules, RuleAxis, RuleBreak, RuleItems};

/// One line: a gap's segments from `from` to `to`, that one too.
struct Run {
    gap: usize,
    from: usize,
    to: usize,
}

/// What's drawn of one axis at a joint: how many segments end there, and how thick the thickest is.
#[derive(Clone, Copy, Default)]
struct Met {
    ends: u32,
    width: f32,
}

/// A line to draw, on the page from its box's border box.
pub(crate) struct RuleLine {
    pub(crate) rect: Rect,
    /// Whether it goes down.
    pub(crate) down: bool,
    pub(crate) style: BorderStyle,
    pub(crate) color: Color,
}

/// Whether a box styled `style` starts its content with a transform that its gaps' lines scroll through: its place
/// doesn't depend on there being any, so that scrolling finds it.
pub(crate) fn rules_scroll(style: &ComputedStyle) -> bool {
    style.has_gap_rules() && scrolls(style)
}

impl Builder<'_> {
    /// Draws the lines in box `b`'s gaps, each as a border's side is. In a scroll container they move with what's in
    /// it, through a transform of their own (see [`rules_scroll`]).
    pub(crate) fn gap_rules(&mut self, b: &BoxLayout, style: &ComputedStyle) {
        let scrolled = rules_scroll(style);
        if scrolled {
            self.cmds.push(scroll_transform(self.media.scroll_offset(b.node)));
        }
        let (x, y) = self.laid_at(b, style);
        for line in self.rule_lines(b.node, style) {
            let r = line.rect;
            let mut r = crisp::whole(style, Rect::new(x + r.x, y + r.y, r.w, r.h));
            match line.down {
                true => r.w = style.whole_line(line.rect.w),
                false => r.h = style.whole_line(line.rect.h),
            }
            let shape = RRect::new(r, [0.0; 4]);
            let widths = match line.down {
                true => [0.0, 0.0, 0.0, r.w],
                false => [r.h, 0.0, 0.0, 0.0],
            };
            self.border(shape, widths, [line.color; 4], [line.style; 4], false);
        }
        if scrolled {
            self.cmds.push(Cmd::PopTransform);
        }
    }

    /// The lines in the gaps of `node`'s box, in the order they're drawn.
    pub(crate) fn rule_lines(&self, node: NodeId, style: &ComputedStyle) -> Vec<RuleLine> {
        if !style.has_gap_rules() || style.visibility != Visibility::Visible {
            return Vec::new();
        }
        let gaps = self.layout.box_index(node).and_then(|i| self.layout.gaps(i));
        gaps.map_or_else(Vec::new, |gaps| {
            lines(gaps, style.gap_rules(), style.color, &self.ctx(style))
        })
    }
}

fn lines(gaps: &Gaps, rules: &GapRules, current: Color, ctx: &LengthCtx) -> Vec<RuleLine> {
    // Which stretches have a line comes first: how far each goes depends on the others it meets.
    let mut met = vec![[Met::default(); 2]; gaps.joints.len()];
    let axes = [RuleAxis::Column, RuleAxis::Row];
    let runs = axes.map(|axis| {
        let rule = rules.axis(axis);
        let mut out = Vec::new();
        for (k, gap) in gaps.axis(axis).iter().enumerate() {
            if of(&rule.style, gap) == BorderStyle::None {
                continue;
            }
            let first = out.len();
            runs_of(gaps.kind, rule, k, gap, &mut out);
            let width = width_of(rule, gap, ctx);
            for run in &out[first..] {
                for s in &gap.segments[run.from..=run.to] {
                    for j in s.joints.into_iter().flatten() {
                        let m = &mut met[j as usize][axis as usize];
                        m.ends += 1;
                        m.width = m.width.max(width);
                    }
                }
            }
        }
        out
    });
    let mut out = Vec::with_capacity(runs[0].len() + runs[1].len());
    let order = if rules.column_over_row { [1, 0] } else { [0, 1] };
    for at in order {
        let (axis, rule) = (axes[at], rules.axis(axes[at]));
        for run in &runs[at] {
            let gap = &gaps.axis(axis)[run.gap];
            // How far in from the end of the line at `joint` it stops, its insets at a cap and at a junction being
            // `cap` and `junction`: a junction is where another line goes on or comes in.
            let inset = |joint: Option<u32>, [cap, junction]: [usize; 2]| {
                let Some(j) = joint.map(|j| j as usize) else {
                    return rule.inset[cap].resolve(0.0, None, ctx);
                };
                let crossing = match axis {
                    RuleAxis::Column => gaps.joints[j].down,
                    RuleAxis::Row => gaps.joints[j].across,
                };
                if met[j][0].ends + met[j][1].ends > 1 {
                    rule.inset[junction].resolve(crossing, Some(met[j][1 - at].width), ctx)
                } else {
                    rule.inset[cap].resolve(crossing, None, ctx)
                }
            };
            let (first, last) = (&gap.segments[run.from], &gap.segments[run.to]);
            let way = if gap.backwards { -1.0 } else { 1.0 };
            let a = first.start + way * inset(first.joints[0], [0, 2]);
            let b = last.end - way * inset(last.joints[1], [1, 3]);
            let width = width_of(rule, gap, ctx);
            let color = of(&rule.color, gap).resolve(current);
            if (b - a) * way <= 0.0 || width <= 0.0 || color.is_transparent() {
                continue;
            }
            let (rect, down) = gaps.line(axis, gap, width, a, b);
            out.push(RuleLine {
                rect,
                down,
                style: match of(&rule.style, gap) {
                    // As between a table's cells.
                    BorderStyle::Inset => BorderStyle::Ridge,
                    BorderStyle::Outset => BorderStyle::Groove,
                    s => s,
                },
                color,
            });
        }
    }
    out
}

/// The value `gap` has of a list.
fn of<T: Copy>(list: &crate::style::computed::RuleList<T>, gap: &Gap) -> T {
    *list.get(gap.at[0] as usize, gap.at[1] as usize)
}

fn width_of(rule: &GapRule, gap: &Gap, ctx: &LengthCtx) -> f32 {
    px(of(&rule.width, gap), ctx).max(0.0)
}

/// The lines in `gap`, the one at `k` in its axis, into `out`.
fn runs_of(kind: GapKind, rule: &GapRule, k: usize, gap: &Gap, out: &mut Vec<Run>) {
    let breaks = match (rule.breaks, kind) {
        (RuleBreak::Normal, GapKind::Flex) => RuleBreak::None,
        (RuleBreak::Normal, GapKind::Columns) => RuleBreak::Intersection,
        (breaks, _) => breaks,
    };
    let items = match (rule.items, kind) {
        (_, GapKind::Flex) | (RuleItems::Normal, GapKind::Grid) => RuleItems::All,
        (RuleItems::Normal, GapKind::Columns) => RuleItems::Between,
        (items, _) => items,
    };
    let mut open = false;
    for (i, s) in gap.segments.iter().enumerate() {
        let shows = match items {
            RuleItems::Around => s.beside[0] || s.beside[1],
            RuleItems::Between => s.beside[0] && s.beside[1],
            RuleItems::All | RuleItems::Normal => true,
        };
        if !shows || (s.crossed && breaks != RuleBreak::None) {
            open = false;
            continue;
        }
        match out.last_mut().filter(|_| open) {
            Some(run) => run.to = i,
            None => out.push(Run { gap: k, from: i, to: i }),
        }
        // At a joint with items across it on both sides, no line of the other axis comes in.
        open = breaks != RuleBreak::Intersection || s.flanked;
    }
}
