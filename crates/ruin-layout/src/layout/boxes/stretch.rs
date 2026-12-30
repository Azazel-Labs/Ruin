//! What a box was asked and answered: stretched widths, envelopes and the records that let a box skip its layout.

use super::*;

/// How many boxes in each other's lines a share of a height is taken in (see [`Boxes::deep_in_lines`]).
const DEEPEST: usize = 8;

impl Boxes {
    /// Forgets how leaf `n` and the boxes holding it stretch: its text changed, and they kept what they
    /// measured.
    pub(crate) fn unstretch_up(&mut self, n: NodeId) {
        let mut next = Some(n);
        while let Some(m) = next {
            self.unstretch(index(m));
            next = self.nodes[index(m)].parent;
        }
    }

    /// Keeps what box `n` was just laid out with if it's of a fixed size, to lay it out again on its own; lets
    /// go of what it kept if not, or if its lines count towards a clamp around it (`clamped`).
    pub(crate) fn keep_input(&mut self, n: NodeId, input: LayoutInput, clamped: bool) {
        let i = index(n);
        let kept = self.nodes[i].input;
        if !clamped && fixed_size(&self.styles[self.style_of[i] as usize]) {
            if kept != NONE {
                self.inputs[kept as usize] = (input, false);
            } else if let Some(k) = self.free_inputs.pop() {
                self.inputs[k as usize] = (input, false);
                self.nodes[i].input = k;
            } else {
                self.nodes[i].input = self.inputs.len() as u32;
                self.inputs.push((input, false));
            }
        } else if kept != NONE {
            self.free_inputs.push(kept);
            self.nodes[i].input = NONE;
        }
    }

    /// Notes of box `n`, just laid out as `output`, whether a box in it is placed by one that holds it, if what it was
    /// laid out with is kept.
    #[inline]
    pub(crate) fn keep_held(&mut self, n: NodeId, output: &LayoutOutput) {
        if !output.oof_candidates.is_empty() {
            let kept = self.nodes[index(n)].input;
            if let Some((_, held)) = self.inputs.get_mut(kept as usize) {
                *held = true;
            }
        }
    }

    /// Forgets how box `i` stretches, and how a grid's items fit and are laid out.
    pub(crate) fn unstretch(&mut self, i: usize) {
        let node = &mut self.nodes[i];
        node.stretch_from = f32::INFINITY;
        node.all_alike = false;
        let e = std::mem::replace(&mut node.elastic, NONE);
        if e != NONE {
            self.free_elastics.push(e);
        }
    }

    /// Notes how block `n`, just laid out from `input` as `output`, lays out at other widths it may be given.
    pub(crate) fn elastic(&mut self, n: NodeId, input: &LayoutInput, output: &LayoutOutput) {
        let i = index(n);
        let Some(width) = input.known_dimensions.width else {
            self.unstretch(i);
            return;
        };
        let from = self.stretches_from(n, width);
        if from == f32::INFINITY {
            self.unstretch(i);
            return;
        }
        let record = Elastic {
            input: *input,
            output: output.clone(),
            width,
        };
        let e = match self.nodes[i].elastic {
            NONE => match self.free_elastics.pop() {
                Some(e) => {
                    self.elastics[e as usize] = record;
                    e
                }
                None => {
                    self.elastics.push(record);
                    (self.elastics.len() - 1) as u32
                }
            },
            e => {
                self.elastics[e as usize] = record;
                e
            }
        };
        let node = &mut self.nodes[i];
        (node.stretch_from, node.elastic) = (from, e);
    }

    /// The narrowest block `n`, just laid out `width` wide, may be given and lay out alike: with the boxes in it
    /// where they are, as tall, and as much narrower or wider as it is. That's so when each box in it in flow
    /// either stretches across it from its content edge and lays out alike itself from some width on (see
    /// [`Node::stretch_from`]), or is a leaf as wide as its content (see [`holds_width`]) with room to spare,
    /// and nothing depends on its width otherwise: percentages, auto margins across, boxes out of flow, or
    /// layout of another kind. Infinity when it isn't.
    pub(crate) fn stretches_from(&self, n: NodeId, width: f32) -> f32 {
        // Floats are placed by the width there is, and push what follows them about. Right to left, boxes are
        // placed from the right edge, which moves with the width.
        if self.floaters > 0 || self.style_at(n).direction == crate::flow::Direction::Rtl {
            return f32::INFINITY;
        }
        let Some((left, across)) = fixed_edges(self.style_at(n)) else {
            return f32::INFINITY;
        };
        let inner = width - across;
        let mut from = 0.0f32;
        let mut any = false;
        for &k in self.kids_of(n) {
            let ks = self.style_at(k);
            if ks.display == crate::flow::Display::None {
                continue;
            }
            let leaf = self.nodes[index(k)].len == 0;
            let unlimited = crate::flow::LengthPercentageAuto::auto();
            let placed = !ks.position.is_out_of_flow()
                && ks.min_size.width == unlimited
                && ks.max_size.width == unlimited
                && [ks.inset.left, ks.inset.right, ks.inset.top, ks.inset.bottom] == [unlimited; 4]
                && [ks.margin.left, ks.margin.right]
                    .iter()
                    .all(|m| tag(m.into_raw()) == LENGTH)
                && [ks.margin.top, ks.margin.bottom]
                    .iter()
                    .all(|m| matches!(tag(m.into_raw()), LENGTH | AUTO));
            let l = &self.layouts[index(k)];
            let margins = l.margin.left + l.margin.right;
            if !placed || (l.location.x - l.margin.left - left).abs() > SAME {
                return f32::INFINITY;
            }
            if holds_width(ks, leaf) {
                // As wide as its content while that fits: so it stays from there on, and is narrowed with less
                // room. A box given all the room there was may be narrowed already.
                if l.size.width + margins > inner - SAME {
                    return f32::INFINITY;
                }
                // So may one whose text wraps or is fitted to it (`text-fit`), which grows with more room.
                let node = &self.nodes[index(k)];
                let text = matches!(node.kind, Kind::Text(_) | Kind::TextBox(..));
                if text && node.stretch_from == f32::INFINITY && ks.size.width == crate::flow::Dimension::fit_content()
                {
                    return f32::INFINITY;
                }
                from = from.max(l.size.width + margins + SAME);
            } else {
                let k_from = self.nodes[index(k)].stretch_from;
                let stretches = (leaf || ks.display == crate::flow::Display::Block || self.has_inline_boxes(k))
                    && ks.size.width == crate::flow::Dimension::auto();
                if !stretches || k_from == f32::INFINITY || (l.size.width + margins - inner).abs() > SAME {
                    return f32::INFINITY;
                }
                from = from.max(k_from + margins);
            }
            any = true;
        }
        if any { from + across } else { f32::INFINITY }
    }

    /// Block `n` laid out from `input` as it last was from its [`Elastic`] record, at another width it holds
    /// for; `None` when it doesn't hold. Laying it out (rather than measuring it) widens or narrows the boxes
    /// inside it to match.
    pub(crate) fn stretched(&mut self, n: NodeId, input: &LayoutInput) -> Option<LayoutOutput> {
        let i = index(n);
        let e = self.nodes[i].elastic;
        let width = input.known_dimensions.width?;
        if e == NONE || width < self.nodes[i].stretch_from {
            return None;
        }
        let record = &self.elastics[e as usize];
        let old = &record.input;
        let alike = matches!(input.run_mode, RunMode::PerformLayout | RunMode::ComputeSize)
            && input.sizing_mode == old.sizing_mode
            && input.known_dimensions.height == old.known_dimensions.height
            && input.known_dimensions_are_definite == old.known_dimensions_are_definite
            && input.parent_size.height == old.parent_size.height
            && input.available_space.height == old.available_space.height
            && input.vertical_margins_are_collapsible == old.vertical_margins_are_collapsible;
        if !alike {
            return None;
        }
        let mut output = record.output.clone();
        output.size.width = width;
        if input.run_mode == RunMode::PerformLayout {
            let shift = width - record.width;
            self.elastics[e as usize].width = width;
            self.shift_widths(n, shift);
        }
        #[cfg(test)]
        {
            self.stretched += 1;
        }
        Some(output)
    }

    /// Widens every box inside `n` by `shift`, as each stretches across the box holding it (bar those as wide as
    /// their content, which stay as they are), and has them measure afresh when next asked anything else.
    pub(crate) fn shift_widths(&mut self, n: NodeId, shift: f32) {
        let mut walk = std::mem::take(&mut self.walk);
        walk.clear();
        walk.extend_from_slice(self.kids_of(n));
        while let Some(d) = walk.pop() {
            let i = index(d);
            let style = self.style_at(d);
            if style.display == crate::flow::Display::None || holds_width(style, self.nodes[i].len == 0) {
                continue;
            }
            let l = &mut self.layouts[i];
            l.size.width += shift;
            if self.track {
                self.changed.push(d);
            }
            self.clear_cache(i);
            self.forget_asked(i);
            // The boxes holding it keep what they measured of it: what it's asked from here on isn't all they were laid
            // out from, so it keeps no records until it changes (see [`Boxes::asked`]).
            self.nodes[i].full = self.nodes[i].watched;
            let e = std::mem::replace(&mut self.nodes[i].elastic, NONE);
            if e != NONE {
                self.free_elastics.push(e);
            }
            let node = &mut self.nodes[i];
            node.widths = Widths::None;
            let input = std::mem::replace(&mut node.input, NONE);
            if input != NONE {
                self.free_inputs.push(input);
            }
            // A leaf's inline boxes stay where its text put them, as big (see `View::inline_layout`).
            if matches!(node.kind, Kind::Text(_) | Kind::TextBox(..)) {
                continue;
            }
            let (at, len) = (node.at as usize, node.len as usize);
            walk.extend_from_slice(&self.kids[at..at + len]);
        }
        self.walk = walk;
    }

    /// Whether box `n` is a leaf with inline boxes in its text, which are its children.
    pub(crate) fn has_inline_boxes(&self, n: NodeId) -> bool {
        let node = &self.nodes[index(n)];
        node.len > 0 && matches!(node.kind, Kind::Text(_) | Kind::TextBox(..))
    }

    /// Whether leaf `n` is in the lines of more than [`DEEPEST`] boxes in each other's lines. A share of a height is
    /// none there, as one of a height that isn't known: a box as wide as its height makes it would come out at two
    /// widths for each of the box it's in, one to find that box's height and one at that height, and so at a thousand in
    /// ten of them.
    pub(crate) fn deep_in_lines(&self, n: NodeId) -> bool {
        let mut around = 0;
        let mut at = self.nodes[index(n)].parent;
        while let Some(k) = at {
            at = self.nodes[index(k)].parent;
            around += at.is_some_and(|p| self.has_inline_boxes(p)) as usize;
        }
        around > DEEPEST
    }

    /// Whether the inline boxes of leaf `n` are as big at any width it's given that they fit in: placed in flow,
    /// with nothing across them a share of that width.
    pub(crate) fn boxes_hold(&self, n: NodeId) -> bool {
        let unlimited = |raw: CompactLength| matches!(tag(raw), LENGTH | AUTO);
        self.kids_of(n).iter().all(|&k| {
            let ks = self.style_at(k);
            let width = ks.size.width;
            let (p, b) = (&ks.padding, &ks.border);
            let edges = [p.left, p.right, p.top, p.bottom, b.left, b.right, b.top, b.bottom];
            !ks.position.is_out_of_flow()
                && unlimited(ks.inset.left.into_raw())
                && unlimited(ks.inset.right.into_raw())
                && edges.iter().all(|e| tag(e.into_raw()) == LENGTH)
                && unlimited(ks.margin.left.into_raw())
                && unlimited(ks.margin.right.into_raw())
                && unlimited(ks.min_size.width.into_raw())
                && unlimited(ks.max_size.width.into_raw())
                && (unlimited(width.into_raw())
                    || width == crate::flow::Dimension::fit_content()
                    || width == crate::flow::Dimension::max_content())
        })
    }

    /// Whether box `n`'s height, or a limit of it, is a share of the height of the box it's in.
    pub(crate) fn shares_height(&self, n: NodeId) -> bool {
        let s = self.style_at(n);
        let raw = [
            s.size.height.into_raw(),
            s.min_size.height.into_raw(),
            s.max_size.height.into_raw(),
        ];
        !raw.iter().all(|&h| matches!(tag(h), LENGTH | AUTO))
    }

    /// Whether box `n` measures by the height of the box it's in: it takes a share of it, or it's a text whose inline
    /// boxes do, which are shares of the same box. So may those of what's in an inline element be.
    pub(crate) fn by_parents_height(&self, n: NodeId) -> bool {
        self.shares_height(n)
            || self.style_at(n).contain.contains(crate::flow::Contain::SHARES_THROUGH)
            || matches!(self.kind(n), Kind::Text(_)) && self.kids_of(n).iter().any(|&k| self.shares_height(k))
    }

    /// Lets go of leaf node `i`'s records.
    pub(crate) fn forget_asked(&mut self, i: usize) {
        let node = &mut self.nodes[i];
        let (first, mut last) = (node.asked, node.asked);
        (node.asked, node.asked_len, node.full) = (NONE, 0, false);
        node.envelope = None;
        if first == NONE {
            return;
        }
        while self.asked[last as usize].next != NONE {
            last = self.asked[last as usize].next;
        }
        self.asked[last as usize].next = self.free;
        self.free = first;
    }

    /// Has leaf `n` keep no records of what it was asked: other lines in it than were there change what's laid out around
    /// it, whatever its size.
    pub(crate) fn keep_none(&mut self, n: NodeId) {
        self.forget_asked(index(n));
        self.nodes[index(n)].full = true;
    }

    /// Keeps what leaf `n` is asked from now on, for [`Boxes::asked`].
    pub(crate) fn watch(&mut self, n: NodeId) {
        self.nodes[index(n)].watched = true;
    }

    /// Records that leaf node `i` answered `input` with `output`, if it's watched.
    pub(crate) fn record(&mut self, i: usize, input: LayoutInput, output: &LayoutOutput) {
        let node = &mut self.nodes[i];
        if node.full || !node.watched {
            node.envelope = None;
            return;
        }
        // An answer a record can't keep (which a leaf's layout doesn't give) leaves it nothing to answer from.
        let Some(answer) = Answer::of(output) else {
            self.forget_asked(i);
            self.nodes[i].full = true;
            return;
        };
        let mut at = node.asked;
        while at != NONE {
            let r = &mut self.asked[at as usize];
            if r.input == input {
                // A question it was asked before, answered the same, leaves its records as they are, and what new
                // text may measure as with them (it's asked again each time, past `ruin::flow`'s cache: see
                // [`View::child_layout`]).
                if r.output != answer {
                    r.output = answer;
                    node.envelope = None;
                }
                return;
            }
            at = r.next;
        }
        // Its records may answer otherwise from now on. (Its answers to them may be older than its text: see
        // [`Boxes::kept_answers`].)
        node.envelope = None;
        if node.asked_len == ASKED {
            self.forget_asked(i);
            self.nodes[i].full = true;
            return;
        }
        let record = Asked {
            input,
            output: answer,
            next: node.asked,
        };
        let at = if self.free == NONE {
            self.asked.push(record);
            self.asked.len() as u32 - 1
        } else {
            let at = self.free;
            self.free = self.asked[at as usize].next;
            self.asked[at as usize] = record;
            at
        };
        let node = &mut self.nodes[i];
        node.asked = at;
        node.asked_len += 1;
    }
}
