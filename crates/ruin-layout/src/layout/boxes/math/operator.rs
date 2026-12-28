//! Operators: their spaces and properties, and how one is drawn at the size it's stretched to.

use super::dictionary::{Form, category, inline_axis};
use super::spec::{Extent, MathSpec};
use super::*;

/// An operator where it stands: its spaces, in pixels, and what the dictionary and its attributes make it.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Operator {
    pub(super) lspace: f32,
    pub(super) rspace: f32,
    /// Whether it grows to what it's beside, or over or under, `across` saying which.
    pub(super) stretchy: bool,
    pub(super) across: bool,
    pub(super) symmetric: bool,
    pub(super) largeop: bool,
    pub(super) movablelimits: bool,
    /// Whether it's one character: only then is it ever drawn at another size.
    single: bool,
}

impl Operator {
    /// The operator `spec` with the text that starts with `text`, standing as `form` unless its attributes say.
    pub(super) fn of(spec: &MathSpec, text: [Option<char>; 3], form: Form) -> Operator {
        let given = spec.op.form;
        let entry = category(text, given.unwrap_or(form), given.is_some()).entry();
        let space = |attr: Option<Extent>, em: f32| {
            let own = spec.px(em);
            attr.map_or(own, |e| e.of(own))
        };
        let single = text[0].is_some() && text[1].is_none();
        Operator {
            lspace: space(spec.extents.lspace, entry.lspace),
            rspace: space(spec.extents.rspace, entry.rspace),
            stretchy: single && spec.op.stretchy.unwrap_or(entry.stretchy),
            across: text[0].is_some_and(inline_axis),
            symmetric: spec.op.symmetric.unwrap_or(entry.symmetric),
            largeop: spec.op.largeop.unwrap_or(entry.largeop),
            movablelimits: spec.op.movablelimits.unwrap_or(entry.movablelimits),
            single,
        }
    }
}

impl<M: Measure> View<'_, M> {
    /// Operator `n`, asked `ask`: its text, or its character drawn at another size.
    pub(super) fn operator(&mut self, n: NodeId, spec: &MathSpec, ask: Ask) -> Content {
        let kind = self.boxes.kind(n);
        let op = Operator::of(spec, self.measure.math_text(kind), ask.form);
        let to = match ask.stretch {
            Stretch::Inline(t) if op.stretchy && op.across => Some(Stretched {
                target: t,
                vertical: false,
                lean: None,
            }),
            Stretch::Block(up, down) if op.stretchy && !op.across => {
                // Its own size, which `minsize` and `maxsize` are of.
                let own = self.measure.math_token(kind, None).unwrap_or_default();
                let (up, down) = target(spec, op.symmetric, (up, down), own.ascent + own.descent);
                Some(Stretched {
                    target: up + down,
                    vertical: true,
                    lean: Some(up - down),
                })
            }
            _ if !op.stretchy && op.single && op.largeop && spec.display => Some(Stretched {
                target: spec.px(spec.k.display_operator_min_height),
                vertical: true,
                lean: op.symmetric.then(|| 2.0 * spec.axis()),
            }),
            _ => None,
        };
        let t = self.measure.math_token(kind, to).unwrap_or_default();
        Content {
            width: t.width,
            ascent: t.ascent,
            descent: t.descent,
            italic: t.italic,
            accent: t.accent,
            ..Content::default()
        }
    }
}

/// How far above and below the baseline an operator `own` tall reaches, beside what reaches `beside`: as far
/// both ways from the axis when it's `symmetric`, within its `minsize` and `maxsize`.
fn target(spec: &MathSpec, symmetric: bool, beside: (f32, f32), own: f32) -> (f32, f32) {
    let axis = spec.axis();
    let (mut up, mut down) = beside;
    if symmetric {
        let half = (up - axis).max(down + axis);
        (up, down) = (half + axis, half - axis);
    }
    let min = spec.extents.min.map_or(own, |e| e.of(own)).max(0.0);
    let max = spec.extents.max.map_or(f32::INFINITY, |e| e.of(own)).max(min);
    let whole = up + down;
    if whole <= 0.0 {
        let up = min / 2.0 + axis;
        (up, min - up)
    } else if whole < min || whole > max {
        let size = if whole < min { min } else { max };
        let up = ((up - axis) * size / whole + axis).max(0.0);
        (up, size - up)
    } else {
        (up, down)
    }
}
