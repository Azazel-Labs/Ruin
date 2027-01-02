//! A block in an inline element: the text before it, the block and the text after it go one under another in the block
//! container around the element (CSS 2.2, 9.2.1.1). The element is split around the blocks in it. Its text before the
//! first is on the same lines as what's before the element, its text after the last on those of what follows it, and
//! what's between goes in a box of its own, which has nothing of the element's but its place: with `position: relative`,
//! boxes may be placed against it, and its insets move it.
//!
//! The nodes of a text leaf are then not siblings: a [`Run`] goes into such elements, and out of them.

use super::inline_builder::Cut;
use super::*;
use ruin_css::sort::Sort as _;

/// How a run comes by a node.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub(crate) enum At {
    /// It's in the run, with all that's in it.
    Whole,
    /// A split element starts there.
    Start,
    /// A split element ends there.
    End,
}

/// The nodes of a text leaf, from the first to the last as they're rendered.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Run {
    pub(crate) first: NodeId,
    pub(crate) last: NodeId,
    how: How,
}

/// How a [`Run`] starts and ends, apart from its nodes: what a [`Leaf`] keeps apart, as few have any but
/// [`How::WHOLE`]. How it starts is in the lowest two bits and how it ends in the next. [`How::CUT`] says that some nodes are in elements
/// split around a block, and not all are siblings.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) struct How(u8);

impl How {
    /// Siblings, from a whole one to a whole one.
    pub(crate) const WHOLE: How = How(0);
    const CUT: u8 = 16;

    fn cut(starts: At, ends: At) -> How {
        How(How::CUT | starts as u8 | (ends as u8) << 2)
    }

    fn at(bits: u8) -> At {
        match bits & 3 {
            0 => At::Whole,
            1 => At::Start,
            _ => At::End,
        }
    }

    #[inline]
    fn starts(self) -> At {
        How::at(self.0)
    }

    #[inline]
    fn ends(self) -> At {
        How::at(self.0 >> 2)
    }

    #[inline]
    pub(crate) fn is_cut(self) -> bool {
        self.0 & How::CUT != 0
    }
}

impl Run {
    /// Node `n` alone.
    pub(crate) fn of(n: NodeId) -> Run {
        Run {
            first: n,
            last: n,
            how: How::WHOLE,
        }
    }

    /// The run a leaf keeps as `nodes` and `how`.
    pub(crate) fn kept((first, last): (NodeId, NodeId), how: How) -> Run {
        Run { first, last, how }
    }

    /// Its first node and its last, and how it starts and ends, for a leaf to keep.
    pub(crate) fn parts(&self) -> ((NodeId, NodeId), How) {
        ((self.first, self.last), self.how)
    }

    /// Whether some of its nodes are in elements split around a block, and not all are siblings.
    #[inline]
    pub(crate) fn is_cut(&self) -> bool {
        self.how.is_cut()
    }

    /// `run` on to `node`, or that one alone.
    #[inline]
    pub(crate) fn and(run: Option<Run>, node: NodeId) -> Run {
        match run {
            Some(r) => Run {
                last: node,
                how: match r.how.is_cut() {
                    true => How::cut(r.how.starts(), At::Whole),
                    false => How::WHOLE,
                },
                ..r
            },
            None => Run::of(node),
        }
    }

    /// `run` on to where split element `node` starts or ends, or that alone.
    fn and_edge(run: Option<Run>, node: NodeId, at: At) -> Run {
        let (first, starts) = run.map_or((node, at), |r| (r.first, r.how.starts()));
        Run {
            first,
            last: node,
            how: How::cut(starts, at),
        }
    }

    /// `run` on to `node`, which is in a split element.
    fn and_in(run: Option<Run>, node: NodeId) -> Run {
        let run = Run::and(run, node);
        Run {
            how: How::cut(run.how.starts(), At::Whole),
            ..run
        }
    }

    /// Its one node, if that's all there is.
    #[inline]
    pub(crate) fn single(&self) -> Option<NodeId> {
        (self.first == self.last && !self.how.is_cut()).then_some(self.first)
    }

    /// What it starts with.
    #[inline]
    pub(crate) fn start(&self) -> (At, NodeId) {
        (self.how.starts(), self.first)
    }
}

/// An inline element whose text is being read.
pub(crate) struct Open {
    pub(crate) node: NodeId,
    parent: NodeId,
    /// Its place in the text's spans.
    pub(crate) span: usize,
    outer: RunAlign,
    embed: bool,
    before: OfWidth,
    after: OfWidth,
    first_edge: usize,
    holds: bool,
    /// How many floats and positioned boxes came before it.
    pub(crate) floats: usize,
    /// Whether its start is in the text.
    starts: bool,
    rtl: bool,
}

impl Builder<'_> {
    /// Whether `node`, among inline content, is an inline element split around a block in it.
    pub(crate) fn is_split(&self, node: NodeId) -> bool {
        self.styles.get(node).is_some_and(|s| {
            s.display.is_inline() && self.replaced.joins_runs(self.tree, self.styles, node, s) && !beside_lines(s)
        }) && self.holds(node) == Among::Blocks
    }

    /// What `run` comes to after `step`.
    #[inline]
    pub(crate) fn step(&self, run: &Run, (at, node): (At, NodeId)) -> Option<(At, NodeId)> {
        if node == run.last && at == run.how.ends() {
            return None;
        }
        if !run.how.is_cut() {
            return self.styles.next_laid(self.tree, node).map(|n| (At::Whole, n));
        }
        let next = match at {
            At::Start => self.styles.laid_in(self.tree, node).next(),
            _ => self.styles.next_laid(self.tree, node),
        };
        Some(match next {
            Some(n) if self.is_split(n) => (At::Start, n),
            Some(n) => (At::Whole, n),
            None if at == At::Start => (At::End, node),
            None => (At::End, self.styles.box_parent(self.tree, node)?),
        })
    }

    /// Whether `run`, in `block`, comes before (or with `end`, after) all else in it that holds a line or is a box in
    /// its flow: see [`Builder::leads`].
    pub(crate) fn run_leads(&self, block: NodeId, run: &Run, end: bool) -> bool {
        let (at, mut child, other) = if end {
            (run.how.ends(), run.last, At::Start)
        } else {
            (run.how.starts(), run.first, At::End)
        };
        // A block is there, in the element that's split.
        if at == other {
            return false;
        }
        while run.how.is_cut()
            && let Some(parent) = self.styles.box_parent(self.tree, child)
            && parent != block
        {
            if !self.leads(parent, child, end) {
                return false;
            }
            child = parent;
        }
        self.leads(block, child, end)
    }

    /// Makes the boxes of inline element `node`, split around the blocks in it, in block container `owner`: `run` is the
    /// inline content before it, and then what goes on after it.
    pub(crate) fn split(&mut self, owner: NodeId, node: NodeId, run: &mut Option<Run>) {
        let Some(style) = self.styles.get(node) else { return };
        let first_leaf = self.built.leaves.len() as u32;
        let anchors_at = self.built.boxes.anchor_mark();
        *run = Some(Run::and_edge(run.take(), node, At::Start));
        // Where the boxes from its first block to its last start.
        let mut base = None;
        for child in self.styles.laid_in(self.tree, node) {
            let child_style = self.styles.get(child);
            if child_style.is_some_and(|s| s.marker == Some(crate::style::lists::Position::Outside)) {
                continue;
            }
            let is_text = matches!(&self.tree.node(child).kind, NodeKind::Text(_));
            if !is_text && child_style.is_none_or(|s| s.display == Display::None) {
                continue;
            }
            if self.is_split(child) {
                self.split(owner, child, run);
                base.get_or_insert(self.kids.len().saturating_sub(1));
            } else if is_text
                || self.stray_part(child)
                || child_style
                    .is_some_and(|s| beside_lines(s) || self.replaced.joins_runs(self.tree, self.styles, child, s))
            {
                *run = Some(Run::and_in(run.take(), child));
                if self.clears(child, child_style) {
                    self.break_under(owner, child_style, run);
                    base.get_or_insert(self.kids.len().saturating_sub(1));
                }
            } else {
                let at = self.kids.len();
                let texts = self.flush(owner, run.take());
                base.get_or_insert(if texts { self.kids.len() } else { at });
                if let Some(n) = self.element(child) {
                    self.kids.push(n);
                }
            }
        }
        // Boxes beside no text after its last block are in its box, which places them.
        if run.is_some_and(|r| self.only_beside(&r)) {
            self.flush(owner, run.take());
        }
        *run = Some(Run::and_edge(run.take(), node, At::End));
        let base = base.unwrap_or(self.kids.len());
        let ctx = style.length_ctx(self.styles.root, (self.viewport.width, self.viewport.height));
        let mut rel = Relative::default();
        // Its box has its place alone, for what's placed against it, and its insets, which move the blocks with it. The
        // blocks are where they'd be right in the block container.
        let inset = match style.position {
            Position::Relative => {
                self.replaced
                    .style(self.tree, node, self.styles, style, &ctx, &mut rel)
                    .inset
            }
            _ => crate::flow::Rect::auto(),
        };
        if rel.viewport {
            self.built.uses_viewport(node);
        }
        self.built.boxes.set_frag(node.index(), Frag::default());
        self.built
            .boxes
            .set_calcs(node.index(), &ctx, &rel.calcs, style.position_anchor());
        self.built.boxes.set_tries(node.index(), None);
        let around = self.styles.get(owner);
        let ts = crate::flow::Style {
            display: crate::flow::Display::Block,
            position: match style.position.positioned() {
                true => crate::flow::Position::Relative,
                false => crate::flow::Position::Static,
            },
            direction: match around.map(|s| s.used_direction()) {
                Some(TextDirection::Rtl) => crate::flow::Direction::Rtl,
                _ => crate::flow::Direction::Ltr,
            },
            text_align: around.map(legacy_align).unwrap_or_default(),
            inset,
            contain: crate::flow::Contain::SHARES_THROUGH,
            ..crate::flow::Style::default()
        };
        let n = self.built.boxes.node(ts, Kind::Element(node), &self.kids[base..]);
        self.kids.truncate(base);
        self.built.boxes.mark_split(n);
        self.built.splits.push(node);
        self.built.info[node.index()].marker = None;
        self.note(node, n, style, &ctx, (anchors_at, first_leaf, false, false, false));
        self.kids.push(n);
    }

    /// Whether `run` has floats or positioned boxes in it, and no text.
    fn only_beside(&self, run: &Run) -> bool {
        let mut beside = false;
        let mut next = Some(run.start());
        while let Some(step) = next {
            next = self.step(run, step);
            if step.0 != At::Whole {
                continue;
            }
            match self.styles.get(step.1) {
                Some(s) if beside_lines(s) => beside = true,
                _ if !self.blank(&Run::of(step.1)) => return false,
                _ => {}
            }
        }
        beside
    }

    /// Reads the text of `run`, which goes into or out of elements split around a block, into `b`.
    pub(crate) fn read_cut(&mut self, owner: NodeId, run: &Run, b: &mut InlineBuilder) {
        let start = run.start();
        let inner = match start.0 {
            At::End => Some(start.1),
            _ => self.styles.box_parent(self.tree, start.1),
        };
        // Those that started before it, outermost first.
        let mut around: Vec<NodeId> = std::iter::successors(inner, |&n| self.styles.box_parent(self.tree, n))
            .take_while(|&n| n != owner)
            .collect();
        around.reverse();
        let mut open = Vec::with_capacity(around.len() + 1);
        for n in around {
            let parent = self.styles.box_parent(self.tree, n).unwrap_or(owner);
            open.extend(self.open(n, parent, false, b));
        }
        // An anonymous table's parts are read with its first.
        let mut table = None;
        let mut next = Some(start);
        while let Some(step) = next {
            next = self.step(run, step);
            let (at, n) = step;
            let parent = self.styles.box_parent(self.tree, n).unwrap_or(owner);
            match at {
                At::Start => open.extend(self.open(n, parent, true, b)),
                At::End => {
                    if let Some(o) = open.pop() {
                        self.close(o, true, b);
                    }
                }
                At::Whole if table.is_some() => {
                    if table == Some(n) {
                        table = None;
                    }
                }
                At::Whole if parent != owner && self.stray_part(n) => {
                    self.anonymous_table(n, parent, b);
                    table = Some(self.strays_after(n)).filter(|&last| last != n);
                }
                At::Whole if self.in_run(parent, n) => self.inline(n, parent, b),
                At::Whole => {}
            }
        }
        while let Some(o) = open.pop() {
            self.close(o, false, b);
        }
    }

    /// Adds the anonymous inline table that starts with `first`, in inline element `parent`, to the text.
    pub(crate) fn anonymous_table(&mut self, first: NodeId, parent: NodeId, b: &mut InlineBuilder) {
        let from = self.styling(parent);
        let Some(style) = self.styles.get(from) else { return };
        let mut s = self.run_style(from, style);
        s.0.align = b.align;
        b.inline_box(first, s);
    }

    /// Starts inline element `node`, in `parent`, in the text: with its start edge, if it `starts` there.
    pub(crate) fn open(&mut self, node: NodeId, parent: NodeId, starts: bool, b: &mut InlineBuilder) -> Option<Open> {
        let style = self.styles.get(node)?;
        let (start, outer) = (b.text.len(), b.align);
        let own = self.styles.get(self.styling(node)).unwrap_or(style);
        if own.vertical_align != VerticalAlign::Baseline {
            let parent_style = self.styles.get(self.styling(parent)).expect("parent style");
            b.align = outer.within(self.own_align(own, parent_style, AlignOf::Text));
        }
        let [before, after] = self.inline_edges(node, style);
        let before = if starts { before } else { OfWidth::ZERO };
        // Before those of the elements in it, whose backgrounds go over its own.
        let span = b.spans.len();
        b.spans.push(InlineSpan {
            node,
            range: start..start,
        });
        let rtl = style.used_direction() == TextDirection::Rtl;
        let embed = embed(style.unicode_bidi, rtl);
        if let Some(e) = embed {
            b.embed(e);
            // The element's edges go with its text.
            if before != OfWidth::ZERO || after != OfWidth::ZERO {
                let mut s = self.run_style(self.styling(node), own);
                s.0.align = b.align;
                b.begin(s);
                b.open();
            }
        }
        let first_edge = b.edges.len();
        if before != OfWidth::ZERO {
            b.start_edge(before);
        }
        let holds = style.position.positioned() || style.will_change.position();
        if holds {
            b.holders.push(Holder { node, align: b.align });
        }
        Some(Open {
            node,
            parent,
            span,
            outer,
            embed: embed.is_some(),
            before,
            after,
            first_edge,
            holds,
            floats: b.floats.len(),
            starts,
            rtl,
        })
    }

    /// Has inline element `o`, with nothing in it and its end edge `after` wide, on its line where that shows: by its
    /// edges, or by a line height, font or `vertical-align` that isn't its parent's (CSS 2.2 10.8.1).
    fn empty(&mut self, o: &Open, after: OfWidth, b: &mut InlineBuilder) {
        let from = self.styling(o.node);
        let Some(own) = self.styles.get(from) else { return };
        let mut s = self.run_style(from, own);
        s.0.align = b.align;
        let edged = o.before != OfWidth::ZERO || after != OfWidth::ZERO;
        if !edged {
            let from = self.styling(o.parent);
            let Some(parent) = self.styles.get(from) else { return };
            let p = self.run_style(from, parent);
            if (s.0.font, s.0.line_height, s.1) == (p.0.font, p.0.line_height, p.1) && b.align == o.outer {
                return;
            }
        }
        b.empty(s, edged);
    }

    /// Ends the inline element that [`Builder::open`] started: with its end edge, if it `ends` there.
    pub(crate) fn close(&mut self, o: Open, ends: bool, b: &mut InlineBuilder) {
        if o.holds {
            b.holders.pop();
        }
        let after = if ends { o.after } else { OfWidth::ZERO };
        if b.spans[o.span].range.start >= b.text.len() {
            self.empty(&o, after, b);
        }
        if after != OfWidth::ZERO {
            b.end_edge(b.spans[o.span].range.start, after);
        }
        b.align = o.outer;
        b.spans[o.span].range.end = b.text.len();
        if o.before != OfWidth::ZERO || after != OfWidth::ZERO {
            b.sided.push(Sided {
                span: o.span,
                first: (o.before != OfWidth::ZERO).then_some(o.first_edge),
                last: (after != OfWidth::ZERO).then(|| b.edges.len() - 1),
                rtl: o.rtl,
            });
        }
        // Text between blocks in it is in its box, which moves with it.
        if o.starts || ends {
            self.note_move(&o, b);
        }
        if o.embed {
            b.end_embed();
        }
        if !(o.starts && ends) {
            b.cuts.push(Cut {
                node: o.node,
                span: o.span,
                sides: [!o.starts, !ends],
            });
        }
    }
}

impl Built {
    /// Adds the boxes in lines before and after the blocks of an inline element that may fade to `faded`: they fade with
    /// it, and aren't in its box (see [`LayoutResult::faded_with`]).
    pub(crate) fn splits_fade(&mut self, tree: &Tree, styles: &Styles, faded: &mut Vec<(NodeId, NodeId)>) {
        if self.splits.is_empty() {
            return;
        }
        let Built {
            splits, boxes, info, ..
        } = self;
        let flow = |n: NodeId| info.get(n.index()).and_then(|i| i.flow);
        splits.retain(|&n| flow(n).is_some_and(|b| boxes.split(b)));
        splits.sort_unstable();
        splits.dedup();
        let mut within = Vec::new();
        for &n in splits.iter().filter(|&&n| styles.get(n).is_some_and(may_fade)) {
            within.extend(tree.rendered(n));
            while let Some(child) = within.pop() {
                let Some(b) = flow(child) else {
                    within.extend(tree.rendered(child));
                    continue;
                };
                if boxes.split(b) {
                    within.extend(tree.rendered(child));
                } else if !std::iter::successors(boxes.parent(b), |&p| boxes.parent(p)).any(|p| Some(p) == flow(n)) {
                    faded.push((child, n));
                }
            }
        }
    }
}

/// How `text-align` puts a block styled `s`'s blocks, as old HTML has it.
pub(crate) fn legacy_align(s: &ComputedStyle) -> crate::flow::TextAlign {
    match s.text_align {
        TextAlign::LegacyLeft => crate::flow::TextAlign::LegacyLeft,
        TextAlign::LegacyRight => crate::flow::TextAlign::LegacyRight,
        TextAlign::LegacyCenter => crate::flow::TextAlign::LegacyCenter,
        _ => crate::flow::TextAlign::Auto,
    }
}

impl InlineText {
    /// Its spans, those of [`InlineBuilder::spans`]. After that of an element that doesn't start or end in the text are
    /// one to three empty ones of the same element that say so, for [`InlineText::cut`]: few texts have any, and each
    /// text on a page is kept with its spans.
    pub(crate) fn set_spans(&mut self, b: &mut InlineBuilder) {
        self.spans.clear();
        if b.cuts.is_empty() {
            self.spans.extend_from_slice(&b.spans);
            return;
        }
        b.cuts.order_by_key(|c| c.span);
        let mut cuts = b.cuts.iter().peekable();
        for (i, s) in b.spans.iter().enumerate() {
            self.spans.push(s.clone());
            if let Some(c) = cuts.next_if(|c| c.span == i) {
                let says = usize::from(c.sides[0]) + 2 * usize::from(c.sides[1]);
                self.spans.extend(std::iter::repeat_n(
                    InlineSpan {
                        node: c.node,
                        range: 0..0,
                    },
                    says,
                ));
            }
        }
    }

    /// Whether the inline element of span `k` started before the text, and whether it goes on after it: one with a block
    /// in it has text before the block and after it, apart, and its borders and padding at each side are on one of them.
    pub fn cut(&self, k: usize) -> [bool; 2] {
        let node = self.spans[k].node;
        let says = self.spans[k + 1..]
            .iter()
            .take_while(|s| s.node == node && s.range.is_empty())
            .count();
        [says & 1 != 0, says & 2 != 0]
    }
}
