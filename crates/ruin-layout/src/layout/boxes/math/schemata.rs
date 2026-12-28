//! The schemata: fractions, radicals, and scripts beside, over and under a base.

use super::spec::{Extent, plain};
use super::*;

impl<M: Measure> View<'_, M> {
    /// A fraction: `kids`, one over the other with a bar between, on the axis.
    pub(super) fn fraction(&mut self, kids: &[NodeId], spec: &MathSpec, ask: Ask) -> Content {
        let k = &*spec.k;
        let (num, den) = (self.math_box(kids[0], ask), self.math_box(kids[1], Ask::default()));
        let rule = spec.px(k.fraction_rule_thickness);
        let thickness = spec.extents.thickness.map_or(rule, |t| t.of(rule)).max(0.0);
        let axis = spec.axis();
        // How far the numerator's baseline is above the fraction's, and the denominator's below.
        let (up, down) = if thickness > 0.0 {
            let above = axis + 0.5 * thickness + spec.styled(k.fraction_numerator_gap_min) + num.descent();
            let below = 0.5 * thickness + spec.styled(k.fraction_denominator_gap_min) + den.ascent() - axis;
            (
                spec.styled(k.fraction_numerator_shift_up).max(above),
                spec.styled(k.fraction_denominator_shift_down).max(below),
            )
        } else {
            let (up, down) = (
                spec.styled(k.stack_top_shift_up),
                spec.styled(k.stack_bottom_shift_down),
            );
            let gap = (down - den.ascent()) + (up - num.descent());
            let short = (spec.styled(k.stack_gap_min) - gap).max(0.0);
            (up + 0.5 * short, down + 0.5 * short)
        };
        let mut c = Content {
            width: num.width().max(den.width()),
            centered: true,
            ..Content::empty()
        };
        c.reach(&num, up);
        c.reach(&den, -down);
        if thickness > 0.0 {
            c.ascent = c.ascent.max(axis + 0.5 * thickness);
            c.descent = c.descent.max(0.5 * thickness - axis);
            c.bars.push(Bar {
                x: 0.0,
                up: axis + 0.5 * thickness,
                width: c.width,
                thickness,
            });
        }
        c.descent = c.descent.max(0.0);
        let (nx, dx) = (0.5 * (c.width - num.width()), 0.5 * (c.width - den.width()));
        c.put(kids[0], nx, up, num);
        c.put(kids[1], dx, -down, den);
        c
    }

    /// `kids` in a row under a root's sign and line, with `index`, when there's one, up on the sign.
    pub(super) fn radical(&mut self, kids: &[NodeId], index: Option<NodeId>, spec: &MathSpec) -> Content {
        let k = &*spec.k;
        let base = self.math_row(kids, Ask::default(), false);
        let rule = spec.px(k.radical_rule_thickness);
        let gap = spec.styled(k.radical_vertical_gap);
        let extra = spec.px(k.radical_extra_ascender);
        let tall = (base.ascent + base.descent).max(0.0);
        let sign = self.measure.math_radical(spec.font, spec.size, rule + gap + tall);
        // The sign and what's under it, as a box.
        let ascent = base.ascent + gap + rule + extra;
        let descent = base.descent.max(sign.ascent + sign.descent + extra - ascent);
        let mut c = Content {
            ascent,
            descent,
            ..Content::default()
        };
        let mut x = 0.0;
        if let Some(index) = index {
            let out = self.math_box(index, Ask::default());
            let before = spec.px(k.radical_kern_before_degree).max(0.0);
            let after = spec.px(k.radical_kern_after_degree).max(-out.width());
            // Its bottom is this share of the way up the sign, without the space over it.
            let up = k.radical_degree_bottom_raise * (ascent - extra + descent) + out.descent() - descent;
            c.reach(&out, up);
            x = before + out.width() + after;
            c.put(index, before, up, out);
        }
        let top = ascent - extra;
        let left = x + sign.width;
        c.sign = Some((x, top - sign.ascent, sign));
        c.bars.push(Bar {
            x: left,
            up: top,
            width: base.width,
            thickness: rule,
        });
        c.width = left + base.width;
        c.kids
            .extend(base.kids.into_iter().map(|p| Placed { x: p.x + left, ..p }));
        c
    }

    /// `kids`, a base and its scripts (`which` of them), these after it.
    pub(super) fn scripts(&mut self, kids: &[NodeId], which: Scripts, spec: &MathSpec, ask: Ask) -> Content {
        let base = self.math_box(kids[0], ask);
        let lean = self.leans(kids[0], ask.form, &base);
        let mut script = |i: usize| self.math_box(kids[i], Ask::SCRIPT);
        let (sub, sup) = match which {
            Scripts::Low => (Some(script(1)), None),
            Scripts::High => (None, Some(script(1))),
            Scripts::Both => (Some(script(1)), Some(script(2))),
        };
        let (down, up) = shifts(spec, &base, sub.as_ref(), sup.as_ref());
        let after = spec.px(spec.k.space_after_script);
        let mut c = Content::empty();
        c.reach(&base, 0.0);
        let x = base.width();
        c.width = x;
        c.put(kids[0], 0.0, 0.0, base);
        if let Some(out) = sub {
            c.width = c.width.max(x + lean[0] + out.width() + after);
            c.reach(&out, -down);
            c.put(kids[1], x + lean[0], -down, out);
        }
        if let Some(out) = sup {
            c.width = c.width.max(x + lean[1] + out.width() + after);
            c.reach(&out, up);
            c.put(kids[which.children() - 1], x + lean[1], up, out);
        }
        c
    }

    /// How far to the right of base `n`, laid out as `base`, its sub- and superscripts go: a big operator that
    /// leans (an integral) has the lower one tucked in under it, and any other base that does the higher one out
    /// past it.
    fn leans(&mut self, n: NodeId, form: Form, base: &Out) -> [f32; 2] {
        if self.base_operator(n, form).is_some_and(|o| o.largeop) {
            [-base.italic, 0.0]
        } else {
            [0.0, base.italic]
        }
    }

    /// `kids`, a base with its scripts in pairs after it, and then before it. `None` when they aren't: laid out as
    /// a row.
    pub(super) fn multiscripts(&mut self, kids: &[NodeId], spec: &MathSpec, ask: Ask) -> Option<Content> {
        let splits: Vec<bool> = kids
            .iter()
            .map(|&k| self.boxes.math(k).is_some_and(|m| m.role == Role::Prescripts))
            .collect();
        let (&first, rest) = kids.split_first()?;
        let at = splits[1..].iter().position(|&s| s);
        let (post, pre) = match at {
            Some(i) => (&rest[..i], &rest[i + 1..]),
            None => (rest, &rest[..0]),
        };
        let marks = splits.iter().filter(|&&s| s).count();
        if splits[0] || marks > 1 || post.len() % 2 != 0 || pre.len() % 2 != 0 {
            return None;
        }
        let base = self.math_box(first, ask);
        let lean = self.leans(first, ask.form, &base);
        let mut pairs = |of: &[NodeId]| -> Vec<[(NodeId, Out); 2]> {
            let (whole, _) = of.as_chunks::<2>();
            whole
                .iter()
                .map(|p| p.map(|k| (k, self.math_box(k, Ask::SCRIPT))))
                .collect()
        };
        let (post, pre) = (pairs(post), pairs(pre));
        let (mut down, mut up) = (0.0f32, 0.0f32);
        for [(_, sub), (_, sup)] in post.iter().chain(&pre) {
            let (d, u) = shifts(spec, &base, Some(sub), Some(sup));
            (down, up) = (down.max(d), up.max(u));
        }
        let after = spec.px(spec.k.space_after_script);
        let mut c = Content::empty();
        c.reach(&base, 0.0);
        let mut x = 0.0;
        for [(low, sub), (high, sup)] in pre {
            x += after;
            let wide = sub.width().max(sup.width());
            c.reach(&sub, -down);
            c.reach(&sup, up);
            c.put(low, x + wide - sub.width(), -down, sub);
            c.put(high, x + wide - sup.width(), up, sup);
            x += wide;
        }
        let start = x;
        x += base.width();
        c.width = x;
        c.put(first, start, 0.0, base);
        if let Some(i) = at {
            let mark = self.math_box(rest[i], Ask::default());
            c.put(rest[i], start, 0.0, mark);
        }
        for [(low, sub), (high, sup)] in post {
            c.width = c
                .width
                .max(x + lean[0] + sub.width() + after)
                .max(x + lean[1] + sup.width() + after);
            c.reach(&sub, -down);
            c.reach(&sup, up);
            let wide = sub.width().max(sup.width());
            c.put(low, x + lean[0], -down, sub);
            c.put(high, x + lean[1], up, sup);
            x += wide + after;
        }
        Some(c)
    }

    /// `kids`, a base and its scripts (`which` of them), these under and over it.
    pub(super) fn limits(&mut self, kids: &[NodeId], which: Scripts, spec: &MathSpec, ask: Ask) -> Content {
        let core = self.base_operator(kids[0], ask.form);
        // In text, a sum's limits go beside it.
        if !spec.display && core.is_some_and(|o| o.movablelimits) {
            return self.scripts(kids, which, spec, ask);
        }
        let ask_of = |i: usize| if i == 0 { ask } else { Ask::SCRIPT };
        // Arrows and braces stretch to what's the widest of the rest, and all of it to a width that's asked for.
        let mut widest = match ask.stretch {
            Stretch::Inline(t) => t,
            _ => 0.0,
        };
        let mut outs: [Option<Out>; 3] = [None, None, None];
        for (i, &kid) in kids.iter().enumerate() {
            let grows = self
                .base_operator(kid, ask_of(i).form)
                .is_some_and(|o| o.stretchy && o.across);
            if !grows {
                let out = self.math_box(kid, ask_of(i));
                widest = widest.max(out.width());
                outs[i] = Some(out);
            }
        }
        for (i, &kid) in kids.iter().enumerate() {
            if outs[i].is_none() {
                let stretch = Stretch::Inline(widest);
                outs[i] = Some(self.math_box(kid, Ask { stretch, ..ask_of(i) }));
            }
        }
        let [base, second, third] = outs;
        let base = base.expect("a base");
        let (under, over) = match which {
            Scripts::Low => (second, None),
            Scripts::High => (None, second),
            Scripts::Both => (second, third),
        };
        let k = &*spec.k;
        let largeop = core.is_some_and(|o| o.largeop);
        let arrow = core.is_some_and(|o| o.stretchy && o.across);
        let lean = if largeop { 0.5 * base.italic } else { 0.0 };
        let mut c = Content {
            centered: true,
            ..Content::empty()
        };
        c.reach(&base, 0.0);
        let (base_ascent, base_descent) = (base.ascent(), base.descent());
        // Everything about the base's middle, which is then moved in from the leftmost.
        let mut placed = vec![(kids[0], -0.5 * base.width(), 0.0, base)];
        if let Some(out) = under {
            let (shift, extra) = if largeop {
                let gap = spec.px(k.lower_limit_gap_min) + out.ascent();
                (spec.px(k.lower_limit_baseline_drop_min).max(gap), 0.0)
            } else if arrow {
                let gap = spec.px(k.stretch_stack_gap_above_min) + out.ascent();
                (spec.px(k.stretch_stack_bottom_shift_down).max(gap), 0.0)
            } else {
                let gap = if spec.accents[1] {
                    0.0
                } else {
                    spec.px(k.underbar_vertical_gap)
                };
                (gap + out.ascent(), spec.px(k.underbar_extra_descender))
            };
            let down = base_descent + shift;
            c.reach(&out, -down);
            c.descent = c.descent.max(down + out.descent() + extra);
            placed.push((kids[1], -0.5 * out.width() - lean, -down, out));
        }
        if let Some(out) = over {
            let (shift, extra) = if largeop {
                let gap = spec.px(k.upper_limit_gap_min) + out.descent();
                (spec.px(k.upper_limit_baseline_rise_min).max(gap), 0.0)
            } else if arrow {
                let gap = spec.px(k.stretch_stack_gap_below_min) + out.descent();
                (spec.px(k.stretch_stack_top_shift_up).max(gap), 0.0)
            } else {
                let gap = if spec.accents[0] {
                    // An accent is drawn to sit on a letter this tall.
                    (spec.px(k.accent_base_height) - base_ascent).max(0.0)
                } else {
                    spec.px(k.overbar_vertical_gap)
                };
                (gap + out.descent(), spec.px(k.overbar_extra_ascender))
            };
            let up = base_ascent + shift;
            c.reach(&out, up);
            c.ascent = c.ascent.max(up + out.ascent() + extra);
            // An accent goes by where its font has its middle, which other things over a base don't.
            let middle = out.accent.filter(|_| spec.accents[0]).unwrap_or(0.5 * out.width());
            placed.push((kids[which.children() - 1], lean - middle, up, out));
        }
        let left = placed.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
        let right = placed
            .iter()
            .map(|p| p.1 + p.3.width())
            .fold(f32::NEG_INFINITY, f32::max);
        c.width = right - left;
        for (n, x, up, out) in placed {
            c.put(n, x - left, up, out);
        }
        c
    }

    /// `kids` in a row, given the size and place in it an `mpadded`'s attributes say.
    pub(super) fn padded(&mut self, kids: &[NodeId], spec: &MathSpec, ask: Ask) -> Content {
        let mut row = self.math_row(kids, ask, false);
        let e = &spec.extents;
        let x = plain(e.lspace).unwrap_or(0.0);
        let up = match e.voffset {
            Some(Extent::Px(v)) => v,
            _ => 0.0,
        };
        for p in &mut row.kids {
            p.x += x;
            p.up += up;
        }
        Content {
            width: plain(e.width).unwrap_or(row.width),
            ascent: plain(e.height).unwrap_or(row.ascent),
            descent: plain(e.depth).unwrap_or(row.descent),
            accent: None,
            ..row
        }
    }
}

/// How far below `base`'s baseline its subscript's goes, and above it its superscript's.
fn shifts(spec: &MathSpec, base: &Out, sub: Option<&Out>, sup: Option<&Out>) -> (f32, f32) {
    let k = &*spec.k;
    let mut down = sub.map_or(0.0, |s| {
        spec.px(k.subscript_shift_down)
            .max(s.ascent() - spec.px(k.subscript_top_max))
            .max(spec.px(k.subscript_baseline_drop_min) + base.descent())
    });
    let mut up = sup.map_or(0.0, |s| {
        let shift = if spec.cramped {
            k.superscript_shift_up_cramped
        } else {
            k.superscript_shift_up
        };
        spec.px(shift)
            .max(spec.px(k.superscript_bottom_min) + s.descent())
            .max(base.ascent() - spec.px(k.superscript_baseline_drop_max))
    });
    if let (Some(sub), Some(sup)) = (sub, sup) {
        let gap = (down - sub.ascent()) + (up - sup.descent());
        let short = spec.px(k.sub_superscript_gap_min) - gap;
        if short > 0.0 {
            // The higher one goes up as far as it may, and the lower one down the rest.
            let room = spec.px(k.superscript_bottom_max_with_subscript) - (up - sup.descent());
            let raise = room.clamp(0.0, short);
            up += raise;
            down += short - raise;
        }
    }
    (down, up)
}
