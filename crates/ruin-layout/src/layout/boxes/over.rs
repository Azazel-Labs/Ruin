//! How far what's in a scroll container's flow goes past its content box. The container scrolls that far, so that its
//! end padding comes after what's in it (<https://drafts.csswg.org/css-overflow-3/#scrollable>). That counts the margin
//! boxes of its items and floats, a block container's last bottom margin and a grid's tracks, but neither how a relative
//! position moved them nor what overflows them.

use super::*;
use ruin_css::sort::Sort as _;

/// What a scroll container scrolls to, across and down the page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Scrolled {
    /// How far what's in its flow goes past its content box, when that's known.
    pub(crate) past: Option<[f32; 2]>,
    /// The room its scrollbars have at the right and the bottom, which nothing scrolled to its end is under.
    pub(crate) bars: [f32; 2],
}

/// What [`Boxes`] keeps of its scroll containers.
#[derive(Default)]
pub(crate) struct Overs {
    /// Each scroll container laid out.
    scrollers: SlimMap<NodeId, Over>,
    /// How far each relatively positioned box that isn't where its flow put it was moved, in its holder's frame.
    moved: SlimMap<NodeId, Point<f32>>,
}

impl Overs {
    pub(crate) fn clear(&mut self) {
        self.scrollers.clear();
        self.moved.clear();
    }
}

/// One scroll container's, in the frame it lays its content out in.
#[derive(Default)]
struct Over {
    /// Where its tracks end, and down a block container, the last bottom margin in it: from its border box's top left.
    end: Size<Option<f32>>,
    /// How far past its content box what's in its flow goes, when that's known.
    past: Option<[f32; 2]>,
    /// The room of its scrollbars at its ends.
    bars: [f32; 2],
    /// Whether it was laid out since those were worked out.
    stale: bool,
}

impl Boxes {
    /// Notes that `n` is being laid out, if it's a scroll container.
    #[inline]
    pub(crate) fn lay_out_scroller(&mut self, n: NodeId) {
        let overflow = self.style_at(n).overflow;
        if overflow.x.is_scroll_container() || overflow.y.is_scroll_container() {
            self.overs.scrollers.entry(n).or_default().stale = true;
        }
    }

    /// Notes where the content of `n` ends, just laid out, if it's a scroll container.
    #[inline]
    pub(crate) fn note_content_end(&mut self, n: NodeId, end: Size<Option<f32>>) {
        if let Some(over) = self.overs.scrollers.get_mut(&n) {
            over.end = end;
        }
    }

    /// Notes how far `n`, which is relatively positioned, was moved from where its flow put it.
    pub(crate) fn note_relative_offset(&mut self, n: NodeId, by: Point<f32>) {
        if by != Point::ZERO {
            self.overs.moved.insert(n, by);
        } else if !self.overs.moved.is_empty() {
            self.overs.moved.remove(&n);
        }
    }

    /// Box `n` is no longer there.
    pub(crate) fn forget_over(&mut self, n: NodeId) {
        self.overs.scrollers.remove(&n);
        self.overs.moved.remove(&n);
    }

    /// Reads how far what's in the flow of each scroll container goes past its content box, and the room of its bars,
    /// across and down the page, out into `out`, in the order of the elements. One with neither is left out.
    pub(crate) fn read_overs(&mut self, out: &mut Vec<(crate::dom::NodeId, Scrolled)>) {
        out.clear();
        if self.overs.scrollers.is_empty() {
            return;
        }
        let mut scrollers = std::mem::take(&mut self.overs.scrollers);
        scrollers.retain(|&n, _| {
            let overflow = self.style(n).overflow;
            overflow.x.is_scroll_container() || overflow.y.is_scroll_container()
        });
        for (&n, over) in scrollers.iter_mut() {
            if std::mem::take(&mut over.stale) {
                over.bars = self.end_bars(n);
                over.past = self.past_content(n, over.end, over.bars);
            }
            let (Kind::Element(dom) | Kind::TextBox(dom, _)) = self.kind(n) else {
                continue;
            };
            if over.past.is_none() && over.bars == [0.0; 2] {
                continue;
            }
            let (frame, rtl) = (self.frame(n), self.own_style(n).direction.is_rtl());
            // Across and down the page. Nothing scrolls to what overflows a side that it starts at.
            let paged = |[inline, block]: [f32; 2]| {
                let inline = if rtl { 0.0 } else { inline };
                match frame {
                    Frame::Page => [inline, block],
                    Frame::Lr => [block, inline],
                    Frame::Rl => [0.0, inline],
                    Frame::Up => [block, 0.0],
                }
            };
            let (past, bars) = (over.past.map(paged), paged(over.bars));
            out.push((dom, Scrolled { past, bars }));
        }
        self.overs.scrollers = scrollers;
        out.order_by_key(|&(dom, _)| dom);
    }

    /// The room scroll container `n` keeps for its bars at the end of a line and after its content, in the frame it lays
    /// that out in. They're at the end of a line, or have half their room at each (see `CoreStyle::scrollbar_gutter`).
    fn end_bars(&self, n: NodeId) -> [f32; 2] {
        let (bars, style) = (self.own_layout(n).scrollbar_size, self.own_style(n));
        let inline = match bars.width {
            bar if style.contain.intersects(crate::flow::Contain::BOTH_GUTTERS) => bar / 2.0,
            _ if style.direction.is_rtl() => 0.0,
            bar => bar,
        };
        [inline, bars.height]
    }

    /// How far what's in the flow of scroll container `n` goes past its content box, in the frame it lays it out in, with
    /// `end` what [`Boxes::note_content_end`] was told and `bars` its [`Boxes::end_bars`].
    fn past_content(&self, n: NodeId, end: Size<Option<f32>>, bars: [f32; 2]) -> Option<[f32; 2]> {
        use crate::flow::Display;
        let empty = self.kids_of(n).is_empty();
        let mut reach = Size::ZERO;
        if matches!(self.kind(n), Kind::Text(_) | Kind::TextBox(..)) {
            // Its lines are read with the text.
            self.reach_of_kids(n, Point::ZERO, [false; 2], &mut reach);
        } else if self.custom(n).is_some() {
            self.reach_of_kids(n, Point::ZERO, [true; 2], &mut reach);
        } else {
            match self.style(n).display {
                Display::None => return None,
                _ if self.multicol(n).is_some() => return None,
                Display::Grid | Display::GridLanes if empty && !self.empty_tracks(n) => {}
                Display::Grid | Display::GridLanes => {
                    reach = Size {
                        width: end.width?,
                        height: end.height?,
                    };
                }
                _ if empty => {}
                Display::Flex => self.reach_of_kids(n, Point::ZERO, [true; 2], &mut reach),
                Display::Block | Display::FlowRoot => {
                    reach.height = end.height?;
                    self.reach_of_kids(n, Point::ZERO, [true, false], &mut reach);
                }
            }
        }
        let l = self.own_layout(n);
        let content = Size {
            width: l.size.width - l.border.right - l.padding.right - bars[0],
            height: l.size.height - l.border.bottom - l.padding.bottom - bars[1],
        };
        Some([
            (reach.width - content.width).max(0.0),
            (reach.height - content.height).max(0.0),
        ])
    }

    /// Whether `n` is a grid with nothing in it that has rows or columns all the same, which take their room.
    pub(crate) fn empty_tracks(&self, n: NodeId) -> bool {
        let style = self.style_at(n);
        matches!(
            style.display,
            crate::flow::Display::Grid | crate::flow::Display::GridLanes
        ) && self.kids_of(n).is_empty()
            && matches!(self.kind(n), Kind::Element(_))
            && !(style.grid_template_rows.is_empty() && style.grid_template_columns.is_empty())
    }

    /// Takes into `reach` where the margin boxes in the flow of `n`, which is at `at`, end: its floats', and on the `axes`
    /// that are set, those of the other boxes.
    fn reach_of_kids(&self, n: NodeId, at: Point<f32>, axes: [bool; 2], reach: &mut Size<f32>) {
        for &k in self.kids_of(n) {
            let style = self.style(k);
            if style.display == crate::flow::Display::None || style.position.is_out_of_flow() {
                continue;
            }
            let l = self.layout(k);
            let mut location = Point {
                x: at.x + l.location.x,
                y: at.y + l.location.y,
            };
            if style.position == crate::flow::Position::Relative
                && let Some(by) = self.overs.moved.get(&k)
            {
                location.x -= by.x;
                location.y -= by.y;
            }
            let [x, y] = match style.float {
                crate::flow::Float::None => axes,
                _ => [true; 2],
            };
            if x {
                reach.width = reach.width.max(location.x + l.size.width + l.margin.right);
            }
            if y {
                reach.height = reach.height.max(location.y + l.size.height + l.margin.bottom);
            }
            // What's in these is in `n`'s own flow: the blocks an inline element is split around, and text, whose
            // inline boxes are read with its lines.
            if self.split(k) {
                self.reach_of_kids(k, location, axes, reach);
            } else if matches!(self.kind(k), Kind::Text(_)) && self.floaters > 0 {
                self.reach_of_kids(k, location, [false; 2], reach);
            }
        }
    }
}
