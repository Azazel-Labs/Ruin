//! How far what's in a scroll container's flow goes past its content box. The container scrolls that far, so that its
//! end padding comes after what's in it (<https://drafts.csswg.org/css-overflow-3/#scrollable>). That counts the margin
//! boxes of its items and floats, a block container's last bottom margin and a grid's tracks, but neither how a relative
//! position moved them nor what overflows them.

use super::*;
use ruin_css::sort::Sort as _;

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
    /// Whether it was laid out since `past` was worked out.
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

    /// Reads how far what's in the flow of each scroll container goes past its content box, across and down the page,
    /// out into `out`, in the order of the elements. One it isn't known of is left out.
    pub(crate) fn read_overs(&mut self, out: &mut Vec<(crate::dom::NodeId, [f32; 2])>) {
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
                over.past = self.past_content(n, over.end);
            }
            if let (Kind::Element(dom) | Kind::TextBox(dom, _), Some([inline, block])) = (self.kind(n), over.past) {
                // Nothing scrolls to what overflows a side that it starts at.
                let inline = match self.own_style(n).direction {
                    crate::flow::Direction::Ltr => inline,
                    crate::flow::Direction::Rtl => 0.0,
                };
                let past = match self.frame(n) {
                    Frame::Page => [inline, block],
                    Frame::Lr => [block, inline],
                    Frame::Rl => [0.0, inline],
                    Frame::Up => [block, 0.0],
                };
                out.push((dom, past));
            }
        }
        self.overs.scrollers = scrollers;
        out.order_by_key(|&(dom, _)| dom);
    }

    /// How far what's in the flow of scroll container `n` goes past its content box, in the frame it lays it out in, with
    /// `end` what [`Boxes::note_content_end`] was told.
    fn past_content(&self, n: NodeId, end: Size<Option<f32>>) -> Option<[f32; 2]> {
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
        let style = self.own_style(n);
        // Bars are at the end of a line, or have half their room at each (see `CoreStyle::scrollbar_gutter`).
        let bar = match l.scrollbar_size.width {
            bars if style.contain.intersects(crate::flow::Contain::BOTH_GUTTERS) => bars / 2.0,
            _ if style.direction == crate::flow::Direction::Rtl => 0.0,
            bars => bars,
        };
        let content = Size {
            width: l.size.width - l.border.right - l.padding.right - bar,
            height: l.size.height - l.border.bottom - l.padding.bottom - l.scrollbar_size.height,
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
