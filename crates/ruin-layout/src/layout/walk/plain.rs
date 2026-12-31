//! [`Walk::collect`] of ordinary boxes: those that read none of what few pages have. It gives just what the whole of it
//! would, so what's added there for a box goes here too, or in [`Boxes::read_plainly`] or [`Walk::reads_plainly`]
//! when few have it.

use super::*;
use crate::flow;

#[cfg(test)]
thread_local! {
    /// Has every box read the long way, for tests to compare with.
    pub(crate) static THE_LONG_WAY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// How many boxes' children were read the short way.
    pub(crate) static PLAIN: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

impl Boxes {
    /// Whether no box is in a table, floated, in columns, along vertical lines, part of a formula, or has lines in its
    /// gaps.
    pub(crate) fn read_plainly(&self) -> bool {
        self.only_placed() && self.no_table_marks()
    }
}

impl Walk<'_> {
    /// Whether [`Walk::collect_plain`] reads what's in `node`: nothing out of flow is read there.
    #[inline]
    pub(super) fn reads_plainly(&self, node: flow::NodeId) -> bool {
        #[cfg(test)]
        if THE_LONG_WAY.get() {
            return false;
        }
        self.plain
            && self.cols.is_none()
            && self.claims.is_empty()
            && self.boxes.hoisted_of(node).is_empty()
            && !matches!(self.boxes.kind(node), Kind::Document)
            && !(self.boxes.has_pulls() && self.pulls_in(node))
    }

    /// Whether what's in `node` is read in CSS's phases, or a box in it is one whose own is (see [`phases`]).
    fn pulls_in(&self, node: flow::NodeId) -> bool {
        let kids = |n| self.boxes.kids_of(n).iter();
        self.climbs
            || kids(node).any(|&k| match self.boxes.kind(k) {
                Kind::Text(_) => kids(k).any(|&k| self.pulled(k)),
                _ => self.pulled(k),
            })
    }

    /// [`Walk::collect`], when `node` [reads plainly](Walk::reads_plainly).
    pub(super) fn collect_plain(&mut self, node: flow::NodeId, origin: (f32, f32), holds: Holds) -> Range<u32> {
        #[cfg(test)]
        PLAIN.set(PLAIN.get() + 1);
        let from = (self.flow.len(), self.positioned.len(), self.lifted.len());
        let boxes = self.boxes;
        let kids = boxes.kids_of(node);
        let was_hoisted = self.hoisted;
        if !matches!(holds, Holds::Nothing | Holds::Through) {
            self.hoisted[0] = false;
        }
        if holds == Holds::All {
            self.hoisted[1] = false;
        }
        if !kids.is_empty() {
            let own = self.from;
            // A flex or grid item's `z-index` counts when it isn't positioned, too.
            let stack = matches!(
                boxes.style(node).display,
                flow::Display::Flex | flow::Display::Grid | flow::Display::GridLanes
            ) && !matches!(boxes.kind(node), Kind::Text(_));
            for &child in kids {
                self.read_plain(node, child, origin, own, stack);
            }
        }
        self.hoisted = was_hoisted;
        let start = self.out.items.len() as u32;
        if (self.positioned.len(), self.lifted.len()) == (from.1, from.2) {
            self.out.items.extend_from_slice(&self.flow[from.0..]);
            self.flow.truncate(from.0);
        } else {
            self.put_out(node, holds, from);
        }
        start..self.out.items.len() as u32
    }

    /// Reads `child` of `node`, whose border box starts at `origin` and which `own` says it's placed from, and what's
    /// in it. `stack`: `node`'s items stack by their `z-index`.
    fn read_plain(&mut self, node: flow::NodeId, child: flow::NodeId, origin: (f32, f32), own: u32, stack: bool) {
        let boxes = self.boxes;
        let position = boxes.style(child).position;
        if position.is_out_of_flow() {
            return;
        }
        let l = boxes.layout(child);
        let rect = Rect::new(
            origin.0 + l.location.x,
            origin.1 + l.location.y,
            l.size.width,
            l.size.height,
        );
        // What's left the page doesn't make it longer.
        if position != flow::Position::Held {
            self.reach(rect.bottom() + l.margin.bottom.max(0.0));
        }
        let kind = boxes.kind(child);
        let (dom, leaf) = match kind {
            Kind::Document => return,
            Kind::Anon => {
                self.part();
                let r = self.collect(child, (rect.x, rect.y), Holds::Nothing);
                self.take_up(r);
                return;
            }
            Kind::Text(i) => {
                let room = self.room_in(node);
                self.give_room(i as usize, room);
                self.note(child, own, !self.clipped);
                let index = self.text(i as usize, rect, false, None);
                self.flow.push(Item::Text(index));
                // Its inline boxes, over it, are the block's it's in, and so are the positioned ones among them.
                let inline = boxes.kids_of(child);
                if inline.is_empty() {
                    return;
                }
                let own = again::from_text(index);
                if boxes.hoisted_of(child).is_empty() {
                    for &boxed in inline {
                        self.read_plain(child, boxed, (rect.x, rect.y), own, stack);
                    }
                } else {
                    self.from = own;
                    let r = self.collect(child, (rect.x, rect.y), Holds::Through);
                    self.take_up(r);
                }
                return;
            }
            Kind::Element(dom) => (dom, None),
            Kind::TextBox(dom, leaf) => (dom, Some(leaf as usize)),
        };
        let index = self.out.boxes.len();
        let border = [l.border.top, l.border.right, l.border.bottom, l.border.left];
        let padding = [l.padding.top, l.padding.right, l.padding.bottom, l.padding.left];
        self.out.boxes.push(BoxLayout {
            node: dom,
            rect,
            border,
            padding,
            children: 0..0,
        });
        if let Some(slot) = self.out.by_node.get_mut(dom.index()) {
            *slot = Some(index as u32);
        }
        let style = self.styles.get(dom);
        let is_positioned = style.is_some_and(|s| s.position.positioned());
        let z = match style {
            Some(s) if is_positioned || stack => s.overlay.z(s.z_index.or(s.will_change.z_index().then_some(0))),
            _ => None,
        };
        let back = self.enter(dom);
        self.note(child, own, !back.1);
        self.from = again::from_box(index);
        let content = (rect.x, rect.y);
        let items = if let Some(leaf) = leaf {
            let inside = rect.inset(border).inset(padding);
            let text = match self.leaves[leaf].place {
                None => self.text(leaf, inside, true, None),
                Some(place) => self.flex_text(leaf, inside, place, None),
            };
            if boxes.kids_of(child).is_empty() {
                let at = self.out.items.len() as u32;
                self.out.items.push(Item::Text(text));
                at..at + 1
            } else {
                // The text, then its inline boxes over it.
                let r = self.collect(child, content, Holds::of(style, z.is_some()));
                self.out.items.insert(r.start as usize, Item::Text(text));
                r.start..r.end + 1
            }
        } else {
            self.collect(child, content, Holds::of(style, z.is_some()))
        };
        let items = if self.info[dom.index()].marker.is_some() {
            self.marker((dom, child), rect.inset(border).inset(padding), rect, items)
        } else {
            items
        };
        (self.depth, self.clipped) = back;
        self.out.boxes[index].children = items;
        let item = Item::Box(index);
        let lift = |hoisted| Lift {
            z,
            node: child,
            item,
            hoisted,
        };
        match z {
            Some(0) => self.positioned.push(lift(self.hoisted[0])),
            Some(_) => self.lifted.push(lift(self.hoisted[1])),
            None if is_positioned => self.positioned.push(lift(self.hoisted[0])),
            None => self.flow.push(item),
        }
    }

    /// Puts items `r`, the last there are, among those of the box being read.
    fn take_up(&mut self, r: Range<u32>) {
        let r = r.start as usize..r.end as usize;
        self.flow.extend_from_slice(&self.out.items[r.clone()]);
        self.out.items.truncate(r.start);
    }
}
