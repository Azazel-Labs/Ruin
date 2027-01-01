//! Reading the layout out into items, in paint order, and reading it again after an update.

use super::*;
use crate::hash::SlimMap;
use ruin_css::sort::Sort as _;

pub(crate) mod phases;
pub(crate) mod plain;

impl Boxes {
    /// Flex and grid items stack by `z-index` even when static. The inline boxes in a line of text aren't items.
    fn items_stack(&self, node: crate::flow::NodeId) -> bool {
        matches!(
            self.style(node).display,
            crate::flow::Display::Flex | crate::flow::Display::Grid | crate::flow::Display::GridLanes
        ) && !matches!(self.kind(node), Kind::Text(_))
    }

    /// An absolutely positioned child isn't an item. For painting it has order zero.
    fn paint_order(&self, node: crate::flow::NodeId) -> i32 {
        let style = self.style(node);
        if style.position.is_out_of_flow() {
            0
        } else {
            style.order
        }
    }

    /// Read each item and its descendants in order-modified document order, before lifting positioned
    /// descendants or sorting by z-index. Keep the original slice unless a sibling actually moves.
    fn paint_children<'a>(
        &self,
        kids: &'a [crate::flow::NodeId],
        stack: bool,
    ) -> std::borrow::Cow<'a, [crate::flow::NodeId]> {
        if stack
            && self.ordered_styles != 0
            && kids.len() > 1
            && !kids.iter().is_sorted_by_key(|&k| self.paint_order(k))
        {
            let mut sorted = kids.to_vec();
            sorted.order_by_key(|&k| self.paint_order(k));
            return std::borrow::Cow::Owned(sorted);
        }
        std::borrow::Cow::Borrowed(kids)
    }
}

/// Reads the computed `ruin::flow` tree back out into page coordinates.
pub(crate) struct Walk<'a> {
    pub(crate) boxes: &'a Boxes,
    pub(crate) info: &'a [NodeInfo],
    pub(crate) leaves: &'a mut [Leaf],
    pub(crate) engine: &'a mut TextEngine,
    pub(crate) styles: &'a Styles,
    pub(crate) out: &'a mut LayoutResult,
    /// In-flow and positioned children of the boxes being read, innermost last.
    pub(crate) flow: &'a mut Vec<Item>,
    /// Positioned boxes with no `z-index`, and boxes with one of 0, on their way up to the box they're drawn in, over
    /// what's in flow in it.
    pub(crate) positioned: &'a mut Vec<Lift>,
    /// Boxes with a `z-index` other than 0, on their way up to the stacking context they're drawn in.
    pub(crate) lifted: &'a mut Vec<Lift>,
    /// Whether what's being read is in an out-of-flow box that the box to hold the `positioned` read now holds,
    /// and the `lifted`: such a box is read after what's in flow, wherever it is in the tree.
    pub(crate) hoisted: [bool; 2],
    /// The lowest margin edge seen, for automatic page heights.
    pub(crate) bottom: f32,
    /// The lowest margin edge of what [`Walk::reread`] checked, as it was.
    pub(crate) was: f32,
    /// How deep the boxes being read are (the root element's at 0), and whether a box they're in clips them, so
    /// that they don't reach the page's bottom (see [`clips_page`]).
    pub(crate) depth: u32,
    pub(crate) clipped: bool,
    /// Whether a box around the one [`Walk::reread`] is at moved: what stayed on the page then didn't move with it, and
    /// is drawn from another corner.
    pub(crate) carried: bool,
    /// The multi-column box whose content is being moved into its columns, if one is (see [`Walk::place_in_columns`]).
    pub(crate) cols: Option<Cols>,
    /// Where the next text read out goes in the result's texts. A whole readout writes over the last one's,
    /// which it keeps until the end (see [`Walk::text`]).
    pub(crate) texts: usize,
    /// The out-of-flow boxes among those being read that go in a box between them and the one they're placed against
    /// (see [`Walk::claims_of`]).
    pub(crate) claims: Claims,
    /// The page's `body`, when the page holds boxes placed against it, and its overflow may so matter to them (see
    /// [`Walk::holds_of_body`]).
    pub(crate) body: Option<NodeId>,
    /// How many more cells there are between the gaps of the boxes [`Walk::reread`] checked than there were.
    pub(crate) grown: usize,
    /// The texts of the layout the last pass made, for a whole readout to take those that stay the same from
    /// (see [`Walk::text`]); empty otherwise.
    pub(crate) last: &'a mut [TextLayout],
    /// What the box being read is placed from, and where what's read is noted, to be read again by it (see
    /// [`Walk::again`]).
    pub(crate) from: u32,
    pub(crate) steps: Option<&'a mut Steps>,
    /// Whether no box has any of what few do (see [`Boxes::read_plainly`]).
    pub(crate) plain: bool,
    /// The document, for a whole readout to find which boxes the host moves.
    pub(crate) tree: Option<&'a Tree>,
    /// The box being read that holds what's drawn in each of CSS's phases, if there's one: all but the blocks in it goes up
    /// to it (see [`phases`]).
    pub(crate) phased: Option<crate::flow::NodeId>,
    /// Whether what's positioned goes up from the box being read, as it's in such a box and nothing between draws it.
    pub(crate) climbs: bool,
}

/// A box on its way up to the one it's drawn in (see [`Walk::collect`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Lift {
    /// Its `z-index`, if it has one that counts.
    /// One in the top layer has one over all those (see [`crate::style::computed::Overlay::z`]).
    pub(crate) z: Option<i64>,
    pub(crate) node: crate::flow::NodeId,
    pub(crate) item: Item,
    /// Read out of tree order (see [`Walk::hoisted`]).
    pub(crate) hoisted: bool,
}

/// The out-of-flow boxes that aren't drawn in the box they're in (see [`Walk::claims_of`]): in a stacking context that
/// they aren't placed against, or further out. What's empty, as most pages leave it, is never looked in.
#[derive(Debug, Default)]
pub(crate) struct Claims {
    /// Those each stacking context draws, until it's read, with where the border box each is placed against starts on
    /// the page.
    by: SlimMap<crate::flow::NodeId, Vec<Placed>>,
    /// Every one of those.
    boxes: SlimMap<crate::flow::NodeId, ()>,
    /// The stacking contexts they're in, up to what they're placed against.
    raised: SlimMap<crate::flow::NodeId, ()>,
    /// The out-of-flow boxes that fade with one they aren't drawn in (see [`LayoutResult::faded_with`]).
    apart: SlimMap<crate::flow::NodeId, ()>,
    /// The first box in each box that's drawn among the positioned ones of a box further out, and the box that one is
    /// placed against.
    left: SlimMap<crate::flow::NodeId, (crate::flow::NodeId, crate::flow::NodeId)>,
}

/// Why a box is read among those of another (see [`Walk::collect`]).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Read {
    /// It's in flow in it.
    Flow,
    /// It's out of flow, and placed against it.
    Hoisted,
    /// It's out of flow, in it but placed against a box further out, whose border box starts here on the page.
    Claimed((f32, f32)),
}

/// An out-of-flow box, and where the border box it's placed against starts on the page.
type Placed = (crate::flow::NodeId, (f32, f32));

impl Claims {
    /// Whether no box draws one it isn't placed against. There may still be some that are [`Claims::left`].
    fn is_empty(&self) -> bool {
        self.by.is_empty() && self.boxes.is_empty() && self.raised.is_empty() && self.apart.is_empty()
    }

    /// Whether a stacking context draws out-of-flow box `n`, and not the box it's placed against.
    fn claimed(&self, n: crate::flow::NodeId) -> bool {
        !self.boxes.is_empty() && self.boxes.contains_key(&n)
    }

    /// Whether box `n` is a stacking context that a box placed outside it is in.
    fn raised(&self, n: crate::flow::NodeId) -> bool {
        !self.raised.is_empty() && self.raised.contains_key(&n)
    }

    /// Whether out-of-flow box `n` fades with a stacking context it isn't drawn in.
    fn apart(&self, n: crate::flow::NodeId) -> bool {
        !self.apart.is_empty() && self.apart.contains_key(&n)
    }

    /// The first box in `n` that's drawn among the positioned ones of a box further out, if one is.
    fn left(&self, n: crate::flow::NodeId) -> Option<crate::flow::NodeId> {
        if self.left.is_empty() {
            return None;
        }
        self.left.get(&n).map(|l| l.0)
    }

    /// Takes the boxes that `n` draws, in the order they were found in.
    fn take(&mut self, n: crate::flow::NodeId) -> Vec<Placed> {
        if self.by.is_empty() {
            return Vec::new();
        }
        self.by.remove(&n).unwrap_or_default()
    }
}

/// Which of the boxes on their way up a box holds, to draw them among its own (see [`Walk::collect`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Holds {
    /// Positioned boxes up to the first that's drawn further out, which goes up with those after it: one with a
    /// `z-index` of 0, or one placed against a box further out. A box in flow that's no stacking context.
    Nothing,
    /// None: a run of text, whose positioned inline boxes are the block's that it's in, drawn among the block's
    /// positioned boxes in tree order, over what's in flow there; or a box they go up from, to be drawn over the
    /// blocks beside it too (see [`phases`]).
    Through,
    /// Those with no `z-index`, or one of 0: a positioned box, which draws them as a stacking context would.
    Positioned,
    /// Every one: a stacking context, or what Ruin treats as one ([`keeps_lifted`]).
    All,
    /// Every one, with those the page holds: when there are any, the root element's children stay where they're
    /// gathered, for the page to add its own to them and put them all in the root element.
    WithPage,
}

impl Holds {
    /// What a box with style `s` holds, whose `z-index` counts if `z`.
    fn of(s: Option<&ComputedStyle>, z: bool) -> Holds {
        match s {
            Some(s) if keeps_lifted(s, z) => Holds::All,
            Some(s) if s.position.positioned() => Holds::Positioned,
            _ => Holds::Nothing,
        }
    }
}

/// Whether a box with style `s` keeps the boxes with a `z-index` inside it, rather than letting them up to be
/// drawn with its siblings: it's a stacking context ([`stacking`]), or it clips them. A clip stopping them is Ruin's
/// own: in CSS a box above a scroll container's later siblings is still clipped by it, so it's kept inside.
pub(crate) fn keeps_lifted(s: &ComputedStyle, z: bool) -> bool {
    stacking(s, z) || s.clips()
}

/// Whether a box with style `s` is a stacking context: it has a `z-index` itself, `z`, or is drawn through a layer, a
/// transform, a clip path, a mask or an effect, or is fixed, or its containment makes it one.
fn stacking(s: &ComputedStyle, z: bool) -> bool {
    let contained = s.containment();
    z || s.position == Position::Fixed || contained.paint || contained.layout || stacks(s)
}

/// An outermost box [`Layouter::reread`] reads again: where the box holding it is, how deep it is, and whether a
/// box it's in clips it (see [`Walk`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Top {
    pub(crate) node: crate::flow::NodeId,
    pub(crate) origin: (f32, f32),
    pub(crate) depth: u32,
    pub(crate) clipped: bool,
}

/// Whether element `dom`, `depth` boxes deep, keeps what's in it from reaching an automatic page's bottom: it
/// clips its overflow downward, as a scroll container does, or by paint containment. The root element and its body, at depth 0 and 1, don't: their overflow is the viewport's. An absolute
/// or fixed box there is neither: it's read under the page as nothing nearer is positioned.
pub(crate) fn clips_page(styles: &Styles, dom: NodeId, depth: u32) -> bool {
    styles
        .get(dom)
        .is_some_and(|s| (depth >= 2 || matches!(s.position, Position::Absolute | Position::Fixed)) && s.clip_axes()[1])
}

impl Walk<'_> {
    /// Takes `y` as a bottom the page reaches, unless a box clips it.
    pub(crate) fn reach(&mut self, y: f32) {
        if !self.clipped {
            self.bottom = self.bottom.max(y);
        }
    }

    /// Notes box or text `node`, placed from `own`, and whether it may be the page's bottom (see [`Walk::steps`]).
    #[inline]
    fn note(&mut self, node: crate::flow::NodeId, own: u32, reaches: bool) {
        if let Some(steps) = &mut self.steps {
            steps.note(node, own, reaches, !self.clipped);
        }
    }

    /// Notes that what's read takes more than its steps say.
    #[inline]
    pub(crate) fn part(&mut self) {
        if let Some(steps) = &mut self.steps {
            steps.part();
        }
    }

    /// Enters element `dom`'s box, at the current depth: returns the depth and clipping to go back to.
    pub(crate) fn enter(&mut self, dom: NodeId) -> (u32, bool) {
        let was = (self.depth, self.clipped);
        self.clipped |= clips_page(self.styles, dom, self.depth);
        self.depth += 1;
        was
    }

    /// Records `node`'s descendants, and its children in paint order as a run of items, which it returns.
    ///
    /// The items are a tree for paint and hit testing, not the document's: an out-of-flow box is read under its
    /// containing block (`ruin::flow` places it against that box's border box), so it's clipped and scrolled by
    /// what holds it and not by the boxes between. A box with a `z-index` goes further up, to the nearest stacking
    /// context, where those below 0 are drawn under its in-flow content and those above over the rest; one of 0 goes
    /// no further than a positioned box, and is drawn among the positioned boxes there in tree order, as CSS 2.2's
    /// appendix E says (`holds` says which of them `node` holds). A positioned box with none stays in the box it's
    /// in, though CSS draws it over what comes after that one too: each would be drawn, and updated, apart from the
    /// row or card it's in. Not one that comes after an out-of-flow box there that's read further out: it goes up with
    /// that one, to be drawn over it. Nor where a negative margin has blocks overlap: what's drawn after them all goes up
    /// from them there, as floats do everywhere (see [`phases`]).
    ///
    /// A box between an out-of-flow one and its containing block may be a stacking context, faded say, and then
    /// draws it (see [`Walk::claims_of`]).
    pub(crate) fn collect(&mut self, node: crate::flow::NodeId, origin: (f32, f32), holds: Holds) -> Range<u32> {
        // The root element's children may go out with the page's own.
        if holds != Holds::WithPage && self.reads_plainly(node) {
            self.collect_plain(node, origin, holds)
        } else {
            self.collect_any(node, origin, holds)
        }
    }

    /// [`Walk::collect`], of any box.
    fn collect_any(&mut self, node: crate::flow::NodeId, origin: (f32, f32), holds: Holds) -> Range<u32> {
        let (flow, positioned, lifted) = (self.flow.len(), self.positioned.len(), self.lifted.len());
        let boxes = self.boxes;
        let items_stack = boxes.items_stack(node);
        let kids = boxes.paint_children(boxes.kids_of(node), items_stack);
        let room = self.room_in(node);
        // What its children are placed from, and the inline boxes of a line.
        let own = self.from;
        let mut line_own = own;
        let vertical = boxes.vertical();
        let in_flow = kids.iter().filter(|&&k| !boxes.out_of_flow(k));
        let was_hoisted = self.hoisted;
        if !matches!(holds, Holds::Nothing | Holds::Through) {
            self.hoisted[0] = false;
        }
        if matches!(holds, Holds::All | Holds::WithPage) {
            self.hoisted[1] = false;
        }
        // Those the boxes around it are the containing blocks of, which were read before it.
        let mine = self.claims.take(node);
        self.claims_of(node, origin);
        if !mine.is_empty() || !self.claims.boxes.is_empty() {
            self.part();
        }
        // The root element's box, once its children are read, when the page's own boxes go among them.
        let mut root = None;
        let in_flow = in_flow.map(|&k| (k, Read::Flow));
        let hoisted = boxes.hoisted_of(node).iter().map(|&k| (k, Read::Hoisted));
        let mine = mine.into_iter().map(|(k, at)| (k, Read::Claimed(at)));
        let mut kids = in_flow.chain(hoisted).chain(mine);
        // A line's inline boxes, read among the box's own after its text: each leaf's node, those left and where it is.
        let mut line: Option<(crate::flow::NodeId, std::slice::Iter<'_, _>, (f32, f32))> = None;
        loop {
            let next = match &mut line {
                Some((leaf, left, at)) => left.next().map(|&k| (*leaf, k, Read::Flow, *at, line_own)),
                None => None,
            };
            let (node, child, from, origin, own) = match next {
                Some(boxed) if boxes.out_of_flow(boxed.1) => continue,
                Some(boxed) => boxed,
                None => {
                    line = None;
                    let Some((child, from)) = kids.next() else { break };
                    (node, child, from, origin, own)
                }
            };
            // A cell of a collapsed column isn't there to be read.
            if boxes.unseen(child) {
                self.part();
                continue;
            }
            let origin = match from {
                Read::Flow | Read::Hoisted => origin,
                Read::Claimed(at) => at,
            };
            if from == Read::Hoisted && self.claims.claimed(child) {
                continue;
            }
            if from != Read::Flow {
                self.hoisted = [true; 2];
            }
            let turned;
            let l = if vertical {
                turned = boxes.physical(node, child);
                &turned
            } else {
                boxes.layout(child)
            };
            let rect = Rect::new(
                origin.0 + l.location.x,
                origin.1 + l.location.y,
                l.size.width,
                l.size.height,
            );
            // In a multi-column box, where its column puts it (see [`Walk::place_in_columns`]).
            let (flow_rect, outer) = (rect, self.cols);
            let placed = self.place_in_columns(node, child, rect);
            let (rect, inner) = (placed.rect, placed.origin);
            let fixed = boxes.style(child).position == crate::flow::Position::Fixed;
            // A fixed box is the viewport's, and doesn't make the page longer. Nor does what's left it.
            if !fixed && boxes.style(child).position != crate::flow::Position::Held {
                self.reach(rect.bottom() + l.margin.bottom.max(0.0));
            }
            let kind = boxes.kind(child);
            match kind {
                Kind::Document => {}
                // An anonymous cell or table draws nothing itself: what's in it is the box's it's in.
                Kind::Anon => {
                    self.part();
                    self.cols = placed.cols;
                    let holds = match self.climbs {
                        true => Holds::Through,
                        false => Holds::Nothing,
                    };
                    let r = self.collect(child, inner, holds);
                    for k in r.clone() {
                        let item = self.out.items[k as usize];
                        self.flow.push(item);
                    }
                    self.out.items.truncate(r.start as usize);
                    self.cols = outer;
                }
                Kind::Text(i) => {
                    self.give_room(i as usize, room);
                    self.note(child, own, !fixed && !self.clipped);
                    // Its lines go into the columns they're in, and its inline boxes into theirs.
                    let rect = if outer.is_some() { flow_rect } else { rect };
                    let index = self.text(i as usize, rect, false, None);
                    self.text_in_columns(index);
                    self.flow.push(Item::Text(index));
                    // Its inline boxes, over it, are the block's it's in, and so are the positioned ones among them.
                    match boxes.kids_of(child) {
                        [] => {}
                        inline if boxes.hoisted_of(child).is_empty() && !boxes.has_floats() => {
                            line = Some((child, inline.iter(), (rect.x, rect.y)));
                            line_own = again::from_text(index);
                        }
                        _ => {
                            self.from = again::from_text(index);
                            let r = self.collect(child, (rect.x, rect.y), Holds::Through);
                            for k in r.clone() {
                                let item = self.out.items[k as usize];
                                self.flow.push(item);
                            }
                            self.out.items.truncate(r.start as usize);
                        }
                    }
                }
                Kind::Element(dom) | Kind::TextBox(dom, _) => {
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
                        *slot = index as u32;
                    }
                    let style = self.styles.get(dom);
                    let is_positioned = style.is_some_and(|s| s.position.positioned());
                    let mut z = style
                        .and_then(|s| s.overlay.z(s.z_index.or(s.will_change.z_index().then_some(0))))
                        .filter(|_| is_positioned || (items_stack && !boxes.out_of_flow(child)));
                    // One that isn't positioned, but draws a box that is, goes where CSS has every stacking context:
                    // among the positioned boxes.
                    if z.is_none() && !is_positioned && self.claims.raised(child) {
                        z = Some(0);
                    }
                    let back = self.enter(dom);
                    self.clipped |= fixed;
                    self.note(child, own, !fixed && !back.1);
                    self.from = again::from_box(index);
                    self.cols = placed.cols;
                    self.enter_columns(child, rect, border[0] + padding[0]);
                    if let Some(gaps) = boxes.gaps(child, MOST_CELLS - self.out.cells) {
                        self.out.push_gaps(index as u32, gaps);
                    }
                    #[cfg(feature = "math")]
                    if let Some(marks) = boxes.math_marks(child) {
                        self.out.math.push((index as u32, marks.clone()));
                    }
                    if let Some(mark) = boxes.table_mark(child) {
                        self.part();
                        let mark = mark.on_page(boxes.frame(child), boxes.own_size(child));
                        self.out.tables.push((index as u32, mark));
                    }
                    let mut holds_page = false;
                    // What of it is drawn after the blocks beside it (see [`phases`]).
                    let (around, climbs) = (self.phased, self.climbs);
                    let climbing = climbs && style.is_some_and(|s| self.lets_up(child, s, z.is_some()));
                    let plain = (around.is_some() || boxes.has_floats())
                        && self.is_plain_block(node, child, style, z.is_some());
                    self.phased = match around {
                        Some(_) if plain => around,
                        _ => self.pulled(child).then_some(child),
                    };
                    self.climbs = climbing || self.phased.is_some();
                    let sheds = plain && (around.is_some() || self.phased.is_none());
                    let items = if let Kind::TextBox(_, leaf) = kind {
                        let leaf = leaf as usize;
                        // The text fills the content box's width, as an anonymous block child would, and is as
                        // tall as its lines (broken across columns, as it was laid out in one).
                        let content = match self.cols {
                            Some(_) => Rect::new(inner.0, inner.1, flow_rect.w, flow_rect.h),
                            None => rect,
                        }
                        .inset(border)
                        .inset(padding);
                        let text = match self.leaves[leaf].place {
                            None => self.text(leaf, content, true, None),
                            Some(place) => self.flex_text(leaf, content, place, None),
                        };
                        self.text_in_columns(text);
                        if boxes.kids_of(child).is_empty() {
                            let at = self.out.items.len() as u32;
                            self.out.items.push(Item::Text(text));
                            at..at + 1
                        } else {
                            // The text, then its inline boxes over it.
                            let holds = match climbing {
                                true => Holds::Through,
                                false => Holds::of(style, z.is_some()),
                            };
                            let r = self.collect(child, inner, holds);
                            let at = match self.phased == Some(child) {
                                true => self.text_place(r.clone()),
                                false => r.start as usize,
                            };
                            self.out.items.insert(at, Item::Text(text));
                            r.start..r.end + 1
                        }
                    } else {
                        // The root element is the page's stacking context.
                        let holds = match boxes.kind(node) {
                            Kind::Document if from == Read::Flow => match self.root_holds_page(child, style) {
                                true => Holds::WithPage,
                                false => Holds::All,
                            },
                            _ if climbing => Holds::Through,
                            // What's in it fades with it.
                            _ if self.claims.apart(child) => Holds::All,
                            _ if holds == Holds::WithPage && self.body == Some(dom) => {
                                self.holds_of_body(style, z.is_some())
                            }
                            _ => Holds::of(style, z.is_some()),
                        };
                        let r = self.collect(child, inner, holds);
                        holds_page = holds == Holds::WithPage
                            && (self.positioned.len() > positioned || self.lifted.len() > lifted);
                        r
                    };
                    let items = self.marker((dom, child), rect.inset(border).inset(padding), rect, items);
                    let items = match sheds {
                        true => self.shed(items, around.is_some()),
                        false => items,
                    };
                    (self.phased, self.climbs) = (around, climbs);
                    (self.depth, self.clipped) = back;
                    if holds_page {
                        self.cols = outer;
                        root = Some(index);
                        continue;
                    }
                    self.cols = outer;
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
            }
        }
        // Children are done (theirs went out first): this node's go out together.
        let start = self.out.items.len() as u32;
        self.hoisted = was_hoisted;
        if self.phased == Some(node) {
            self.order_phases(flow);
        }
        if boxes.is_table(node) {
            self.columns_first(flow);
        }
        if holds == Holds::WithPage && (self.positioned.len() > positioned || self.lifted.len() > lifted) {
            return start..start;
        }
        self.put_out(node, holds, (flow, positioned, lifted));
        let end = self.out.items.len() as u32;
        let Some(root) = root else { return start..end };
        self.out.boxes[root].children = start..end;
        self.out.items.push(Item::Box(root));
        end..end + 1
    }

    /// Puts out what was read of `node`, which `holds`, from `flow`, `positioned` and `lifted` on: its items in paint
    /// order.
    fn put_out(&mut self, node: crate::flow::NodeId, holds: Holds, (flow, positioned, lifted): (usize, usize, usize)) {
        let boxes = self.boxes;
        // Those lifted to it, by `z-index` and then in tree order, which they were read in but for those out of flow.
        let raised = if holds == Holds::All && self.lifted.len() > lifted {
            let lifts = &mut self.lifted[lifted..];
            lifts.order_by_key(|l| l.z);
            if lifts.iter().any(|l| l.hoisted) {
                let leaves = &*self.leaves;
                let mut near = 0;
                let mut sorted =
                    |a: &Lift, b: &Lift| a.z != b.z || in_tree_order(boxes, leaves, a.node, b.node, &mut near);
                if !lifts.windows(2).all(|w| sorted(&w[0], &w[1])) {
                    lifts.order_by(|a, b| {
                        a.z.cmp(&b.z)
                            .then_with(|| match in_tree_order(boxes, leaves, a.node, b.node, &mut near) {
                                _ if a.node == b.node => std::cmp::Ordering::Equal,
                                true => std::cmp::Ordering::Less,
                                false => std::cmp::Ordering::Greater,
                            })
                    });
                }
            }
            let below = lifts.partition_point(|l| l.z < Some(0));
            self.out.items.extend(lifts[..below].iter().map(|l| l.item));
            lifted + below
        } else {
            self.lifted.len()
        };
        if boxes.has_floats() && self.phased.is_none() {
            // Floats paint over the in-flow blocks beside them (CSS 2.2 appendix E), so they go after them, those that
            // came up from the blocks too.
            let out = &mut *self.out;
            let styles = self.styles;
            let floated = |item: &Item| match *item {
                Item::Box(b) => styles.get(out.boxes[b].node).is_some_and(|s| s.float != Float::None),
                Item::Text(_) => false,
            };
            let items = &self.flow[flow..];
            let order = items
                .iter()
                .filter(|i| !floated(i))
                .chain(items.iter().filter(|i| floated(i)));
            out.items.extend(order.copied());
            self.flow.truncate(flow);
        } else {
            self.out.items.extend(self.flow.drain(flow..));
        }
        // Then the boxes drawn over it that it holds, in tree order: those out of flow were read after the others, but may come
        // before them.
        if self.positioned.len() > positioned {
            let mut held = &self.positioned[positioned..];
            match holds {
                Holds::Nothing => {
                    held = &held[..held.iter().position(|l| l.z.is_some()).unwrap_or(held.len())];
                    if let Some(first) = self.claims.left(node) {
                        let mut near = 0;
                        let before = |l: &Lift| in_tree_order(boxes, self.leaves, l.node, first, &mut near);
                        held = &held[..held.partition_point(before)];
                    }
                }
                Holds::Through => held = &[],
                _ => {}
            }
            let count = held.len();
            let (flowing, out) = held.split_at(held.partition_point(|l| !l.hoisted));
            merge(boxes, self.leaves, flowing, out, &mut self.out.items);
            self.positioned.drain(positioned..positioned + count);
        }
        if holds == Holds::All {
            self.out.items.extend(self.lifted[raised..].iter().map(|l| l.item));
            self.lifted.truncate(lifted);
        }
    }

    /// Finds which of the out-of-flow boxes placed against `node`, whose border box starts at `origin`, are in a
    /// stacking context inside it: one that's faded, blended, isolated, clipped by a path or masked, which holds no
    /// such box in layout but draws those in it, so that they fade with it. The innermost one draws it. Not when a
    /// box from there up to `node` clips or scrolls what's in it: that isn't to happen to a box that isn't
    /// placed against it, so it's drawn in `node`, and fades by itself (see [`LayoutResult::faded_with`]). Nor in
    /// columns, whose boxes are moved into place.
    ///
    /// Also finds which boxes between each and the one that draws it have it first (see [`Claims::left`]).
    fn claims_of(&mut self, node: crate::flow::NodeId, origin: (f32, f32)) {
        let boxes = self.boxes;
        let mut fading = Vec::new();
        for &child in boxes.hoisted_of(node) {
            // What's in the top layer is out of everything it's in.
            if boxes.top_layer(child) {
                continue;
            }
            let mut by = None;
            // The boxes it's in that may fade, and how many of them are in the one that draws it.
            fading.clear();
            let (mut inside, mut faded) = (0, false);
            let mut up = boxes.parent(child);
            while let Some(n) = up.filter(|&n| n != node) {
                if let Kind::Element(dom) | Kind::TextBox(dom, _) = boxes.kind(n)
                    && let Some(s) = self.styles.get(dom)
                {
                    if by.is_none() && stacks(s) && self.cols.is_none() {
                        (by, inside) = (Some(n), fading.len());
                    }
                    if may_fade(s) {
                        fading.push((dom, stacks(s)));
                    }
                    if by.is_some() && (s.clips() || boxes.multicol(n).is_some()) {
                        by = None;
                    }
                }
                up = boxes.parent(n);
            }
            if by.is_some() {
                fading.truncate(inside);
            }
            if let Kind::Element(dom) | Kind::TextBox(dom, _) = boxes.kind(child) {
                for &(n, now) in &fading {
                    self.out.faded.push((dom, n));
                    faded |= now;
                }
            }
            if faded {
                self.claims.apart.insert(child, ());
            }
            self.leaves_boxes(child, node, by.unwrap_or(node));
            let Some(by) = by else { continue };
            self.claims.by.entry(by).or_default().push((child, origin));
            self.claims.boxes.insert(child, ());
            let mut up = Some(by);
            while let Some(n) = up.filter(|&n| n != node) {
                if let Kind::Element(dom) | Kind::TextBox(dom, _) = boxes.kind(n)
                    && self.styles.get(dom).is_some_and(stacks)
                {
                    self.claims.raised.insert(n, ());
                }
                up = boxes.parent(n);
            }
        }
    }

    /// Notes `child`, placed against `node`, as left by the boxes it's in up to `by`, which draws it: not when a
    /// `z-index` puts it over or under all the positioned boxes there.
    fn leaves_boxes(&mut self, child: crate::flow::NodeId, node: crate::flow::NodeId, by: crate::flow::NodeId) {
        use crate::hash::map::Entry;
        let boxes = self.boxes;
        let (Kind::Element(dom) | Kind::TextBox(dom, _)) = boxes.kind(child) else {
            return;
        };
        if self.styles.get(dom).is_some_and(|s| s.z_index.is_some_and(|z| z != 0)) {
            return;
        }
        let mut near = 0;
        let mut up = boxes.parent(child);
        while let Some(n) = up.filter(|&n| n != by) {
            match self.claims.left.entry(n) {
                Entry::Vacant(e) => _ = e.insert((child, node)),
                // One before it was found in this box, and so in those around it up to `by`: those placed against
                // one box are looked at in tree order, and the ones placed further out before them.
                Entry::Occupied(e) if e.get().1 == node => return,
                Entry::Occupied(mut e) => {
                    if in_tree_order(boxes, self.leaves, e.get().0, child, &mut near) {
                        return;
                    }
                    e.insert((child, node));
                }
            }
            up = boxes.parent(n);
        }
    }

    /// What the page's `body` holds, styled `s`, whose `z-index` counts if `z`, when the page's own boxes go among the
    /// root element's: its overflow is the viewport's, as the root element's is visible, so it isn't what keeps its
    /// boxes in it. But a `body` that scrolls does so itself here, and what it scrolls stays in it.
    fn holds_of_body(&self, s: Option<&ComputedStyle>, z: bool) -> Holds {
        match s {
            Some(s) if !stacking(s, z) && !s.overflow_x.scrolls() && !s.overflow_y.scrolls() => {
                match s.position.positioned() {
                    true => Holds::Positioned,
                    false => Holds::Nothing,
                }
            }
            s => Holds::of(s, z),
        }
    }

    /// Whether the boxes the page itself holds (those out of flow that nothing positioned is around) go among the
    /// root element's, box `root` styled `style`, in the order they're in the tree: not when it clips what's in it.
    fn root_holds_page(&self, root: crate::flow::NodeId, style: Option<&ComputedStyle>) -> bool {
        let page = self.boxes.parent(root);
        !self.boxes.out_of_flow(root)
            && page.is_some_and(|p| self.boxes.kids_of(p).len() == 1 && !self.boxes.hoisted_of(p).is_empty())
            && self.boxes.hoisted_of(root).is_empty()
            && matches!(self.boxes.kind(root), Kind::Element(dom) if self.info[dom.index()].marker.is_none())
            && style.is_some_and(|s| !s.clips())
    }

    /// Reads `node`, a child of the box whose border box is at `origin`, and what's under it into the result
    /// again, in place: the tree has the shape it had when the result was read, so every box and text has the
    /// index it had. With `check`, it only finds whether it can: each text has its index and is styled by the
    /// nodes it was. Otherwise it puts the boxes that moved in `moved` and the texts that changed in `texts`.
    pub(crate) fn reread(
        &mut self,
        node: crate::flow::NodeId,
        origin: (f32, f32),
        check: bool,
        moved: &mut Vec<NodeId>,
        texts: &mut Vec<usize>,
    ) -> bool {
        let boxes = self.boxes;
        let l = boxes.layout(node);
        let rect = Rect::new(
            origin.0 + l.location.x,
            origin.1 + l.location.y,
            l.size.width,
            l.size.height,
        );
        // Margins are as they were (see [`Layouter::reread`]).
        let margin = l.margin.bottom.max(0.0);
        let fixed = boxes.style(node).position == crate::flow::Position::Fixed;
        if !check && !fixed {
            self.reach(rect.bottom() + margin);
        }
        match boxes.kind(node) {
            Kind::Document | Kind::Anon => false,
            Kind::Text(i) => {
                let i = i as usize;
                let Some((index, _)) = self.leaves[i].walked.get() else {
                    return false;
                };
                let t = index as usize;
                if check
                    && !self.clipped
                    && let Some(old) = self.out.texts.get(t)
                {
                    self.was = self.was.max(old.rect.bottom() + margin);
                }
                self.retext_at(t, i, check, texts, |w| w.text(i, rect, false, Some(t)))
                    && self.reread_kids(node, rect, check, moved, texts)
            }
            Kind::Element(dom) | Kind::TextBox(dom, _) => {
                if self.info[dom.index()].marker.is_some()
                    || self.info[dom.index()].marker_position == Some(crate::style::lists::Position::Outside)
                {
                    return false;
                }
                let Some(index) = self.out.box_index(dom) else {
                    return false;
                };
                let border = [l.border.top, l.border.right, l.border.bottom, l.border.left];
                let padding = [l.padding.top, l.padding.right, l.padding.bottom, l.padding.left];
                let b = &mut self.out.boxes[index];
                if check && !self.clipped && !fixed {
                    self.was = self.was.max(b.rect.bottom() + margin);
                }
                let carried = self.carried;
                if !check {
                    let stays = (b.rect.x, b.rect.y) == (rect.x, rect.y);
                    if carried || b.rect != rect || b.border != border || b.padding != padding {
                        (b.rect, b.border, b.padding) = (rect, border, padding);
                        moved.push(dom);
                    }
                    self.carried |= !stays;
                }
                #[cfg(feature = "math")]
                match (boxes.math_marks(node), self.out.math_marks_mut(index)) {
                    (Some(new), Some(old)) => {
                        if !check && !old.same(new) {
                            *old = new.clone();
                            if moved.last() != Some(&dom) {
                                moved.push(dom);
                            }
                        }
                    }
                    (None, None) => {}
                    _ => return false,
                }
                match (boxes.table_mark(node), self.out.table_mark_mut(index)) {
                    (Some(new), Some(old)) => {
                        let frame = boxes.frame(node);
                        if check || (frame == Frame::Page && old == new) {
                            // It's as it was, or that isn't asked.
                        } else if let new = new.on_page(frame, boxes.own_size(node))
                            && *old != new
                        {
                            *old = new;
                            if moved.last() != Some(&dom) {
                                moved.push(dom);
                            }
                        }
                    }
                    (None, None) => {}
                    _ => return false,
                }
                let room = match self.out.gaps(index) {
                    Some(old) if old.left_out => 0,
                    _ => MOST_CELLS,
                };
                let gaps = boxes.gaps(node, room);
                if check
                    && let (Some(new), Some(old)) = (&gaps, self.out.gaps(index))
                    && !self.out.same_lines(old, new.cells, &mut self.grown)
                {
                    return false;
                }
                match (gaps, self.out.gaps_mut(index)) {
                    (Some(new), Some(old)) => {
                        if !check && *old != new {
                            let (was, is) = (old.cells, new.cells);
                            *old = new;
                            if was != is {
                                self.out.cells = self.out.cells - was + is;
                            }
                            if moved.last() != Some(&dom) {
                                moved.push(dom);
                            }
                        }
                    }
                    (None, None) => {}
                    _ => return false,
                }
                let back = self.enter(dom);
                self.clipped |= fixed;
                let ok = if let Kind::TextBox(_, leaf) = boxes.kind(node) {
                    let leaf = leaf as usize;
                    // A flex row's isn't walked: it's the first in its box.
                    let first = || {
                        let items = self.out.boxes[index].children.clone();
                        match self.out.items.get(items.start as usize) {
                            Some(&Item::Text(t)) if !items.is_empty() => Some(t),
                            _ => None,
                        }
                    };
                    let Some(t) = (self.leaves[leaf].walked.get().map(|(t, _)| t as usize)).or_else(first) else {
                        return false;
                    };
                    if check
                        && !self.clipped
                        && let Some(old) = self.out.texts.get(t)
                    {
                        self.was = self.was.max(old.rect.bottom());
                    }
                    let content = rect.inset(border).inset(padding);
                    let place = self.leaves[leaf].place;
                    self.retext_at(t, leaf, check, texts, |w| match place {
                        None => w.text(leaf, content, true, Some(t)),
                        Some(p) => w.flex_text(leaf, content, p, Some(t)),
                    }) && self.reread_kids(node, rect, check, moved, texts)
                } else {
                    self.reread_kids(node, rect, check, moved, texts)
                };
                (self.depth, self.clipped) = back;
                self.carried = carried;
                ok
            }
        }
    }

    /// [`Walk::reread`]s the boxes in `node`, whose border box is `rect`, as [`Walk::collect`] reads them: those in
    /// flow, then those it holds, which are placed against it. One out of flow that's held further out is read there.
    fn reread_kids(
        &mut self,
        node: crate::flow::NodeId,
        rect: Rect,
        check: bool,
        moved: &mut Vec<NodeId>,
        texts: &mut Vec<usize>,
    ) -> bool {
        let boxes = self.boxes;
        let kids = boxes.kids_of(node).iter().filter(|&&k| !boxes.out_of_flow(k));
        kids.chain(boxes.hoisted_of(node))
            .all(|&k| self.reread(k, (rect.x, rect.y), check, moved, texts))
    }

    /// Lays text `t`, leaf `leaf`'s, out again with `lay`, putting it in `texts` if it changed; with `check`, only
    /// finds whether it can (see [`Walk::reread`]).
    pub(crate) fn retext_at(
        &mut self,
        t: usize,
        leaf: usize,
        check: bool,
        texts: &mut Vec<usize>,
        lay: impl FnOnce(&mut Self) -> usize,
    ) -> bool {
        let Some(old) = self.out.texts.get(t) else {
            return false;
        };
        let leaf = &self.leaves[leaf];
        if check {
            return old.owner == leaf.owner
                && (old.content.is(&leaf.content) || same_nodes(&old.content, &leaf.content));
        }
        // The new content and paragraph were made while the old were held, so they're elsewhere if they're new.
        let was = (
            old.rect,
            old.content.as_ptr(),
            old.paragraph.as_ptr(),
            old.align,
            old.align_width,
        );
        lay(self);
        let new = &self.out.texts[t];
        let now = (
            new.rect,
            new.content.as_ptr(),
            new.paragraph.as_ptr(),
            new.align,
            new.align_width,
        );
        if now != was || self.carried {
            texts.push(t);
        }
        true
    }

    /// Lays out leaf `i`'s text where a flex row with content box `c` would put it as its one item, and records it
    /// (at index `at` of the texts, or after them).
    pub(crate) fn flex_text(&mut self, i: usize, c: Rect, place: Place, at: Option<usize>) -> usize {
        // Vertical text fills the row from its start.
        if self.boxes.frame(self.leaves[i].node).vertical() {
            let index = self.text(i, c, false, at);
            self.leaves[i].walked = Walked::NONE;
            return index;
        }
        let start = crate::text::TextAlign::Left;
        // Its max-content width, shrunk to the row but not past its min-content width (see `Leaf::flex_width`):
        // its unwrapped paragraph's, which it keeps (so a walk after the first needn't look it up), unless it has
        // right-to-left lines.
        let unwrapped = self.leaves[i].unwrapped_size(self.engine);
        let leaf = &self.leaves[i];
        let (text, runs) = (&leaf.content.text, &leaf.content.runs);
        let (max, max_h) = match unwrapped {
            Some(size) => size,
            None => self.engine.measure(text, runs, &leaf.params(None, start)),
        };
        let (w, h) = if leaf.wrap && c.w < max {
            let min = match leaf.min_content {
                Some(m) => m,
                None => min_content_width(self.engine, &leaf.content, leaf.metrics, leaf.words, leaf.base_rtl),
            };
            let w = c.w.max(min).min(max);
            (w, self.engine.measure(text, runs, &leaf.params(Some(w), start)).1)
        } else {
            (max, max_h)
        };
        let x = c.x + (c.w - w) * place.justify.share();
        let rect = match place.align {
            None => Rect::new(x, c.y, w, c.h),
            Some(a) => Rect::new(x, c.y + (c.h - h) * a.share(), w, h),
        };
        self.reach(rect.bottom());
        let index = self.text(i, rect, false, at);
        // It's placed by its widths, not where its box puts it.
        self.leaves[i].walked = Walked::NONE;
        index
    }

    /// Lays out leaf `i`'s text in `rect` and records it (at index `at` of the texts, or after them); with `fit`,
    /// the rect is as tall as the lines.
    pub(crate) fn text(&mut self, i: usize, mut rect: Rect, fit: bool, at: Option<usize>) -> usize {
        let frame = self.boxes.frame(self.leaves[i].node);
        if frame.vertical() {
            return self.vertical_text(i, rect, fit, at, frame);
        }
        let leaf = &mut self.leaves[i];
        let index = at.unwrap_or(self.texts);
        if at.is_none() {
            self.texts += 1;
        }
        let was = std::mem::replace(&mut leaf.read, index as u32);
        leaf.walked = Walked::text(index as u32, rect);
        // The same text there before, with the same lines (moved, or resized without wrapping differently): only
        // where it is changes, and what it shares stays shared without counting it again.
        if let Some(old) = self.out.texts.get_mut(index)
            && old.owner == leaf.owner
            && old.content.is(&leaf.content)
            && leaf.moves().is_none()
            && leaf
                .fitting(self.engine, Some(rect.w + 1e-3))
                .is_some_and(|p| old.paragraph.is(p))
        {
            if fit {
                rect.h = old.paragraph.height;
                if !self.clipped {
                    self.bottom = self.bottom.max(rect.bottom());
                }
            }
            old.rect = rect;
            old.align = leaf.align;
            old.align_width = rect.w + 1e-3;
            return index;
        }
        // The same text in the last pass's layout, with the same lines: handed on as it is, without counting
        // again who holds what it shares (that layout keeps where they were, to compare; see [`Held::Lent`]).
        if let Some(old) = self.last.get_mut(was as usize)
            && old.owner == leaf.owner
            && old.content.is(&leaf.content)
            && leaf.moves().is_none()
            && leaf
                .fitting(self.engine, Some(rect.w + 1e-3))
                .is_some_and(|p| old.paragraph.is(p))
        {
            let (content, paragraph) = (old.content.lend(), old.paragraph.lend());
            if fit {
                rect.h = paragraph.height;
                if !self.clipped {
                    self.bottom = self.bottom.max(rect.bottom());
                }
            }
            let t = TextLayout {
                owner: leaf.owner,
                rect,
                content,
                paragraph,
                align: leaf.align,
                align_width: rect.w + 1e-3,
                frame: Frame::Page,
                upright: Uprights::default(),
            };
            match self.out.texts.get_mut(index) {
                Some(old) => *old = t,
                None => self.out.texts.push(t),
            }
            return index;
        }
        let (paragraph, align) = leaf.paragraph(self.engine, rect);
        if fit {
            rect.h = paragraph.height;
            if !self.clipped {
                self.bottom = self.bottom.max(rect.bottom());
            }
        }
        let t = TextLayout {
            owner: leaf.owner,
            rect,
            content: leaf.content.clone().into(),
            paragraph: paragraph.into(),
            align,
            align_width: rect.w + 1e-3,
            frame: Frame::Page,
            upright: leaf.uprights(rect.w),
        };
        match self.out.texts.get_mut(index) {
            Some(old) => *old = t,
            None => self.out.texts.push(t),
        }
        index
    }
}

/// Whether two contents of texts with one owner are styled by the same nodes, in their runs and spans, so the paint can
/// be patched from one to the other.
pub fn same_nodes(a: &InlineText, b: &InlineText) -> bool {
    a.run_styles
        .iter()
        .map(|r| r.node)
        .eq(b.run_styles.iter().map(|r| r.node))
        && a.spans.iter().map(|s| s.node).eq(b.spans.iter().map(|s| s.node))
}

/// Whether an element with style `s` is inline content: `display: inline` or an inline box (`inline-block`,
/// `inline-flex`, `inline-grid`), not floated and not absolutely positioned (floating or positioning makes a box
/// block-level whatever its display).
#[inline]
pub(crate) fn joins_runs(s: &ComputedStyle) -> bool {
    (s.display.is_inline() || s.display.is_inline_box()) && s.float == Float::None && !s.position.out_of_flow()
}

/// What makes an element a box out of the text it's in, whatever its display.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum LiftedOut {
    #[default]
    No,
    Floated,
    /// It's inline or floated, but out of flow.
    Positioned,
    /// Nothing: it's inline, but a `br` like it goes on under the floats ([`Builder::clears`]).
    Clearing(Clear),
}

/// Whether an element with style `s` is block-level whatever its display, and so in no text.
pub(crate) fn lifted_out(s: &ComputedStyle) -> LiftedOut {
    let floated = s.float != Float::None;
    if s.position.out_of_flow() && (floated || s.display.is_inline() || s.display.is_inline_box()) {
        LiftedOut::Positioned
    } else if floated {
        LiftedOut::Floated
    } else if s.clear != Clear::None && s.display.is_inline() {
        LiftedOut::Clearing(s.clear)
    } else {
        LiftedOut::No
    }
}

impl Replaced {
    /// Whether element `node`, styled `s`, is inline content (see [`joins_runs`]): an image with a table part's
    /// `display` is inline too.
    #[inline]
    pub(crate) fn joins_runs(&self, tree: &Tree, styles: &Styles, node: NodeId, s: &ComputedStyle) -> bool {
        joins_runs(s)
            || (s.display.is_table_part()
                && s.float == Float::None
                && !s.position.out_of_flow()
                && self.is(tree, styles, node))
    }
}

/// Whether an element with style `s` is floated, in a box that lays its children out as text and blocks.
pub(crate) fn floats(s: &ComputedStyle) -> bool {
    s.float != Float::None && !s.position.out_of_flow() && s.display != Display::None
}

/// Whether an element with style `s` is absolutely positioned (or fixed), out of the lines it's written in: a box of
/// its own, which goes where it is in them unless its insets place it.
pub(crate) fn positioned(s: &ComputedStyle) -> bool {
    s.position.out_of_flow() && s.display != Display::None
}

/// Whether an element with style `s` is a box of its own in the text it's written in, apart from its lines: a
/// float or a positioned box. It doesn't break the line it's in.
pub(crate) fn beside_lines(s: &ComputedStyle) -> bool {
    floats(s) || positioned(s)
}

/// Marks the byte offset of a positioned box in a leaf's text (see [`Measure::floats`]) whose display was
/// block-level: placed where a block there would go, under the line, when nothing else places it.
///
/// [`Measure::floats`]: crate::layout::boxes::Measure::floats
pub(crate) const BLOCK_LEVEL: u32 = 1 << 31;

/// Marks one of those with an inline element's edge before it on its line: it goes under that line even with no text there.
pub(crate) const EDGED: u32 = 1 << 30;

/// Adds `a` and `b`, each in tree order, to `out` in tree order. Where the next of `b` goes in `a` is looked for from
/// where the last went, further each time, so a few among thousands compare with few of them.
fn merge(boxes: &Boxes, leaves: &[Leaf], a: &[Lift], b: &[Lift], out: &mut Vec<Item>) {
    let (mut done, mut near) = (0, 0);
    for l in b {
        let mut before = |k: usize| in_tree_order(boxes, leaves, a[k].node, l.node, &mut near);
        // `a[done..lo]` go before it, and `a[hi]`, if there is one, after it.
        let (mut lo, mut hi, mut step) = (done, done, 1);
        while hi < a.len() && before(hi) {
            lo = hi + 1;
            hi = (hi + step).min(a.len());
            step *= 2;
        }
        while lo < hi {
            let mid = (lo + hi) / 2;
            if before(mid) {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        out.extend(a[done..lo].iter().map(|l| l.item));
        out.push(l.item);
        done = lo;
    }
    out.extend(a[done..].iter().map(|l| l.item));
}

/// Whether box `a` comes before `b` in the tree, an ancestor before what's in it. Siblings are looked for
/// around `near`, which is left where one was found: those compared in turn are mostly near each other.
fn in_tree_order(
    boxes: &Boxes,
    leaves: &[Leaf],
    a: crate::flow::NodeId,
    b: crate::flow::NodeId,
    near: &mut usize,
) -> bool {
    let depth = |mut n| {
        let mut depth = 0;
        while let Some(p) = boxes.parent(n) {
            (n, depth) = (p, depth + 1);
        }
        depth
    };
    let up = |n| boxes.parent(n).unwrap_or(n);
    let (da, db) = (depth(a), depth(b));
    let (mut x, mut y) = (a, b);
    for _ in db..da {
        x = up(x);
    }
    for _ in da..db {
        y = up(y);
    }
    if x == y {
        return da < db;
    }
    while boxes.parent(x) != boxes.parent(y) {
        (x, y) = (up(x), up(y));
    }
    let Some(parent) = boxes.parent(x) else { return true };
    if boxes.ordered_styles != 0 && boxes.items_stack(parent) {
        let (a, b) = (boxes.paint_order(x), boxes.paint_order(y));
        if a != b {
            return a < b;
        }
    }
    let kids = boxes.kids_of(parent);
    let (Some(x), Some(y)) = (find_near(kids, x, *near), find_near(kids, y, *near)) else {
        return true;
    };
    *near = x;
    // In a text, those beside its lines are kept after the boxes in them, wherever they are in it.
    if let Kind::Text(l) | Kind::TextBox(_, l) = boxes.kind(parent)
        && let Some(leaf) = leaves.get(l as usize)
        && let Some(beside) = leaf.floats()
    {
        let first = kids.len() - beside.len();
        let at = |i: usize| (beside[i - first] & !(BLOCK_LEVEL | EDGED)) as usize;
        let boxes_before = |at: usize| {
            let boxes = leaf.content.runs.iter().filter(|r| r.inline_box.is_some());
            boxes.take_while(|r| r.range.start < at).count()
        };
        return match (x < first, y < first) {
            (true, false) => x < boxes_before(at(y)),
            (false, true) => y >= boxes_before(at(x)),
            _ => x < y,
        };
    }
    x < y
}

/// Where `k` is in `kids`, looked for from `near` out, both ways.
fn find_near(kids: &[crate::flow::NodeId], k: crate::flow::NodeId, near: usize) -> Option<usize> {
    let near = near.min(kids.len());
    (0..kids.len().max(1)).find_map(|d| {
        let at = |i: Option<usize>| i.filter(|&i| kids.get(i) == Some(&k));
        at(near.checked_add(d)).or_else(|| at(near.checked_sub(d + 1)))
    })
}
