//! Boxes in vertical writing modes: each box's style in the frame it's laid out in, and in its own when that's
//! another (see [`crate::layout::frame`]); laying a box whose lines run across its holder's out turned; and reading
//! places back out onto the page.

use crate::flow::{BoxSizing, MaybeResolve, ResolveOrZero};

use super::view::View;
use super::*;

impl Boxes {
    /// CSS Writing Modes §7.3.1. With no definite containing block, an
    /// orthogonal line is limited by the initial containing block, the
    /// parent's fixed maximum and the nearest scroll container. Use their
    /// content sizes along the line's physical axis, not the space left over
    /// after laying out preceding siblings. A nearer unconstrained scroller
    /// still ends the search.
    fn orthogonal_room(&self, n: NodeId) -> f32 {
        let horizontal = self.nodes[index(n)].outer.vertical();
        let mut room = if horizontal { self.icb.width } else { self.icb.height };
        let mut ancestor = self.parent(n);
        while let Some(k) = ancestor {
            let style = self.page_style(k);
            let scroll = style.overflow.x.is_scroll_container() || style.overflow.y.is_scroll_container();
            if scroll || Some(k) == self.parent(n) {
                let calc = |v, b| self.resolve_calc(v, b);
                let axis = |s: Size<Option<f32>>| if horizontal { s.width } else { s.height };
                let max = axis(style.max_size.maybe_resolve(Size::NONE, calc));
                if let Some(size) = axis(style.size.maybe_resolve(Size::NONE, calc)).or(max) {
                    let min = axis(style.min_size.maybe_resolve(Size::NONE, calc));
                    let size = size.min(max.unwrap_or(size)).max(min.unwrap_or(0.0));
                    let edges = if style.box_sizing == BoxSizing::BorderBox {
                        let inset =
                            style.padding.resolve_or_zero(None, calc) + style.border.resolve_or_zero(None, calc);
                        if horizontal {
                            inset.left + inset.right
                        } else {
                            inset.top + inset.bottom
                        }
                    } else {
                        0.0
                    };
                    room = room.min((size - edges).max(0.0));
                }
            }
            if scroll {
                break;
            }
            ancestor = self.parent(k);
        }
        room
    }

    /// Whether any box is in a frame other than the page's.
    pub(crate) fn vertical(&self) -> bool {
        self.vertical
    }

    /// The frame box `n` lays its content out in.
    pub(crate) fn frame(&self, n: NodeId) -> Frame {
        self.nodes[index(n)].frame
    }

    /// Whether box `n`'s lines run across those of the box holding it.
    pub(crate) fn turned(&self, n: NodeId) -> bool {
        let node = &self.nodes[index(n)];
        node.frame.vertical() != node.outer.vertical()
    }

    /// How box `n`'s axes lie to those of the box holding it.
    pub(crate) fn turn_of(&self, n: NodeId) -> SubgridTurn {
        let node = &self.nodes[index(n)];
        SubgridTurn {
            across: self.turned(n),
            flipped: node.frame.flipped_in(node.outer),
        }
    }

    /// How far a step down in the frame box `n` is laid out in is across its own, and down it.
    pub(crate) fn down_in(&self, n: NodeId) -> (f32, f32) {
        let node = &self.nodes[index(n)];
        node.frame.along_blocks_of(node.outer)
    }

    /// Puts box `n` in frame `outer`, its holder's, laying its own content out in `frame`: its style, made on the
    /// page, is kept and turned into each (see [`Frame::style`]). A box already in them stays as it is. The
    /// document's box is in its own frame, the root element's.
    pub(crate) fn set_frames(&mut self, n: NodeId, outer: Frame, frame: Frame) {
        let i = index(n);
        let node = &self.nodes[i];
        if node.page == NONE {
            if outer == Frame::Page && frame == Frame::Page {
                return;
            }
            let s = self.style_of[i];
            self.style_refs[s as usize] += 1;
            self.nodes[i].page = s;
        } else if node.outer == outer && node.frame == frame {
            return;
        }
        self.vertical = true;
        (self.nodes[i].outer, self.nodes[i].frame) = (outer, frame);
        self.turn(n);
    }

    /// Takes style `s`, made on the page, as box `n`'s, which [`Boxes::set_frames`] put in a frame.
    pub(crate) fn restyle_page(&mut self, n: NodeId, s: u32) {
        let old = std::mem::replace(&mut self.nodes[index(n)].page, s);
        self.release(old);
        self.turn(n);
    }

    /// Box `n`'s style as it was made, on the page.
    pub(crate) fn page_style(&self, n: NodeId) -> &Style {
        match self.nodes[index(n)].page {
            NONE => self.style(n),
            s => &self.styles[s as usize],
        }
    }

    /// Turns box `n`'s page style into its frames. A block-level box whose lines run across its block container's
    /// is as wide as its content where it's `auto` (CSS Writing Modes 7.3), its lines as long as there's room for.
    fn turn(&mut self, n: NodeId) {
        let i = index(n);
        let Node { page, outer, frame, .. } = self.nodes[i];
        let block_parent = self.nodes[i].parent.is_some_and(|p| {
            matches!(
                self.style(p).display,
                crate::flow::Display::Block | crate::flow::Display::FlowRoot
            )
        });
        let mut t = outer.style(&self.styles[page as usize]);
        if frame.vertical() != outer.vertical() && block_parent && t.size.width == crate::flow::Dimension::auto() {
            t.size.width = crate::flow::Dimension::fit_content();
        }
        let s = self.intern(t);
        self.lay_out_as(n, s);
        let inner = if frame != outer {
            let t = frame.style(&self.styles[page as usize]);
            self.intern(t)
        } else {
            NONE
        };
        let old = std::mem::replace(&mut self.nodes[i].inner, inner);
        if old != NONE {
            self.release(old);
            self.turns -= 1;
        }
        if inner != NONE {
            self.turns += 1;
        }
    }

    /// Box `n`'s style in the frame it lays its content out in.
    pub(crate) fn own_style(&self, n: NodeId) -> &Style {
        match self.nodes[index(n)].inner {
            NONE => self.style(n),
            s => &self.styles[s as usize],
        }
    }

    /// Box `n`'s border box size in its own frame (its layout's is in its holder's).
    pub(crate) fn own_size(&self, n: NodeId) -> Size<f32> {
        let node = &self.nodes[index(n)];
        let size = self.layouts[index(n)].size;
        if node.frame.vertical() != node.outer.vertical() {
            size.transpose()
        } else {
            size
        }
    }

    /// Box `n`'s layout in its own frame: its size, and its sides (its location stays its holder's).
    pub(crate) fn own_layout(&self, n: NodeId) -> Layout {
        let mut l = self.layouts[index(n)];
        let node = &self.nodes[index(n)];
        if node.frame == node.outer {
            return l;
        }
        let (outer, own) = (node.outer, node.frame);
        l.size = self.own_size(n);
        l.margin = own.sides_in(outer.sides_out(l.margin));
        l.padding = own.sides_in(outer.sides_out(l.padding));
        l.border = own.sides_in(outer.sides_out(l.border));
        if outer.vertical() != own.vertical() {
            l.scrollbar_size = l.scrollbar_size.transpose();
        }
        l
    }

    /// The layout of `child`, read under `holder`, on the page: where its border box is from `holder`'s, how big,
    /// and its sides.
    pub(crate) fn physical(&self, holder: NodeId, child: NodeId) -> Layout {
        let mut l = self.layouts[index(child)];
        let f = self.nodes[index(holder)].frame;
        if f == Frame::Page {
            return l;
        }
        (l.location, l.size) = f.place(l.location, l.size, self.own_size(holder));
        l.margin = f.sides_out(l.margin);
        l.padding = f.sides_out(l.padding);
        l.border = f.sides_out(l.border);
        l.scrollbar_size = l.scrollbar_size.transpose();
        l
    }
}

impl<M> View<'_, M>
where
    M: Measure,
{
    /// Lays out box `n`, given `inputs` in the frame it's laid out in: one that lays its content out in another
    /// is laid out in that, turned when its lines run the other way, its style its own frame's while it is. It
    /// lays its content out on its own: its margins don't collapse with others, nor do floats reach in.
    pub(crate) fn child_layout(
        &mut self,
        n: NodeId,
        inputs: LayoutInput,
        block_ctx: Option<&mut BlockContext<'_>>,
    ) -> LayoutOutput {
        if self.boxes.turns == 0 || self.boxes.nodes[index(n)].inner == NONE {
            let output = self.flat_layout(n, inputs, block_ctx, true);
            if inputs.run_mode == RunMode::PerformLayout {
                self.boxes.keep_held(n, &output);
            }
            return output;
        }
        if inputs.run_mode == RunMode::PerformHiddenLayout {
            return crate::flow::compute_hidden_layout(self, n);
        }
        // One that asks for its own size while it's laid out, as one with proportions does, asks in its own frame.
        if self.boxes.inside.last() == Some(&n) {
            return self.flat_layout(n, inputs, None, false);
        }
        if inputs.run_mode == RunMode::PerformLayout {
            self.boxes.keep_input(n, inputs, false);
        }
        let node = &self.boxes.nodes[index(n)];
        let across = node.frame.vertical() != node.outer.vertical();
        let mut own = inputs;
        own.vertical_margins_are_collapsible = crate::flow::Line::FALSE;
        if across {
            own = own.transpose();
            // Its lines are as long as its holder is in their axis, or the initial containing block is, unless it's asked
            // for how short its content can make them, as a grid does for its rows and its own `min-content` does.
            let in_grid = own.axis == crate::flow::RequestedAxis::Horizontal
                && node.parent.is_some_and(|p| {
                    matches!(
                        self.boxes.style(p).display,
                        crate::flow::Display::Grid | crate::flow::Display::GridLanes
                    )
                });
            let shortest = own.available_space.width == AvailableSpace::MinContent
                && (in_grid
                    || own.sizing_mode == crate::flow::SizingMode::ContentSize
                    || self.boxes.own_style(n).size.width == crate::flow::Dimension::min_content());
            // Size containment and opposing min/max constraints can make a
            // block's used height definite without specifying its height.
            // Orthogonal fallback sizing still applies to those auto heights.
            let auto_block = node.parent.is_some_and(|p| {
                let style = self.boxes.style_at(p);
                matches!(
                    style.display,
                    crate::flow::Display::Block | crate::flow::Display::FlowRoot
                ) && style.size.height.is_auto()
                    && (style.contain.contains(crate::flow::Contain::BLOCK_SIZE) || !style.max_size.height.is_auto())
            });
            // A grid sizing rows asks for the item's max-content contribution
            // before it has a track size. Its own height is not a wrapping limit.
            let intrinsic_row =
                in_grid && own.available_space.width == AvailableSpace::MaxContent && own.parent_size.width.is_none();
            if !shortest
                && !intrinsic_row
                && (auto_block || !matches!(own.available_space.width, AvailableSpace::Definite(_)))
            {
                let available = own
                    .parent_size
                    .width
                    .filter(|_| !auto_block)
                    .unwrap_or_else(|| self.boxes.orthogonal_room(n));
                // This is room for the border box. The holder hasn't subtracted these margins from
                // an indefinite allowance. Their percentages still use its inline size, before the turn.
                let margin = self.boxes.style(n).margin;
                let calc = |v, b| self.boxes.resolve_calc(v, b);
                let before = margin.top.resolve_or_zero(inputs.parent_size.width, calc);
                let after = margin.bottom.resolve_or_zero(inputs.parent_size.width, calc);
                let room = available - before - after;
                own.available_space.width = AvailableSpace::Definite(room.max(0.0));
            }
        }
        self.boxes.inside.push(n);
        let mut output = self.flat_layout(n, own, None, false);
        self.boxes.inside.pop();
        if inputs.run_mode == RunMode::PerformLayout {
            self.boxes.keep_held(n, &output);
        }
        if across {
            output = output.transpose();
        } else {
            output.top_margin = CollapsibleMarginSet::ZERO;
            output.bottom_margin = CollapsibleMarginSet::ZERO;
            output.margins_can_collapse_through = false;
        }
        output
    }
}
