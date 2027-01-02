//! `position-try-fallbacks` in layout (see docs/anchor.md): the styles an anchored box can be placed with instead
//! of its own, which `ruin::flow` tries in turn while that one overflows, and which of them it's using.

use std::sync::atomic::{AtomicU8, Ordering};

use crate::flow::{AlignItemsKeyword, AlignSelf};
use crate::style::ComputedStyle;
use crate::style::anchor::{AnchorName, AnchorSize, AnchorWhat, Tactic};
use crate::style::values::LengthCtx;

use super::*;
use crate::layout::convert::{Relative, style_to_flow};

/// How a fallback's tactics move a box about its anchor: swapping its axes (`flip-start`), then mirroring it
/// across (`flip-inline`, `flip-x`) and down (`flip-block`, `flip-y`), whatever order they were written in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Flips {
    pub transpose: bool,
    pub x: bool,
    pub y: bool,
}

/// `position-area`'s cells across and down, each the first and last of the three it spans (0 to 2), if set.
pub(crate) type Cells = (Option<(u8, u8)>, Option<(u8, u8)>);
/// Whether a box is `anchor-center` across and down, where its alignment says.
pub(crate) type Centered = (Option<bool>, Option<bool>);

impl Flips {
    /// What `tactics`, in order, come to, for a box that's right-to-left (`rtl`) or not.
    pub(crate) fn of(tactics: &[Tactic], rtl: bool) -> Flips {
        let mut f = Flips::default();
        for t in tactics {
            match t {
                Tactic::Block | Tactic::Y => f.y = !f.y,
                Tactic::Inline | Tactic::X => f.x = !f.x,
                // Block-start with inline-start: top with left, or with right when right-to-left, which is the
                // swap mirrored both ways.
                Tactic::Start => {
                    f = Flips {
                        transpose: !f.transpose,
                        x: f.y != rtl,
                        y: f.x != rtl,
                    }
                }
            }
        }
        f
    }

    /// Moves `s`'s insets, margins, sizes and self-alignment as the box moves.
    fn style(self, s: &mut Style) {
        fn mirror(a: &mut Option<AlignSelf>) {
            if let Some(a) = a {
                use AlignItemsKeyword::*;
                a.keyword = match a.keyword {
                    Start => End,
                    End => Start,
                    FlexStart => FlexEnd,
                    FlexEnd => FlexStart,
                    SelfStart => SelfEnd,
                    SelfEnd => SelfStart,
                    Baseline => End,
                    LastBaseline => Start,
                    k => k,
                };
            }
        }
        if self.transpose {
            for r in [&mut s.inset, &mut s.margin] {
                *r = crate::flow::Rect {
                    left: r.top,
                    right: r.bottom,
                    top: r.left,
                    bottom: r.right,
                };
            }
            std::mem::swap(&mut s.size.width, &mut s.size.height);
            std::mem::swap(&mut s.min_size.width, &mut s.min_size.height);
            std::mem::swap(&mut s.max_size.width, &mut s.max_size.height);
            std::mem::swap(&mut s.justify_self, &mut s.align_self);
        }
        if self.x {
            std::mem::swap(&mut s.inset.left, &mut s.inset.right);
            std::mem::swap(&mut s.margin.left, &mut s.margin.right);
            mirror(&mut s.justify_self);
        }
        if self.y {
            std::mem::swap(&mut s.inset.top, &mut s.inset.bottom);
            std::mem::swap(&mut s.margin.top, &mut s.margin.bottom);
            mirror(&mut s.align_self);
        }
    }

    /// Moves `position-area`'s cells across and down (counted from the left and top), and whether the box is
    /// `anchor-center` across and down, as the box moves.
    pub(crate) fn area(self, mut cells: Cells, mut center: Centered) -> (Cells, Centered) {
        let mirror = |c: Option<(u8, u8)>| c.map(|(a, b)| (2 - b, 2 - a));
        if self.transpose {
            cells = (cells.1, cells.0);
            center = (center.1, center.0);
        }
        if self.x {
            cells.0 = mirror(cells.0);
        }
        if self.y {
            cells.1 = mirror(cells.1);
        }
        (cells, center)
    }

    /// What an anchor function, settled for the inset or size it was written in, is in the one the box moved it to.
    pub(crate) fn what(self, w: AnchorWhat) -> AnchorWhat {
        match w {
            AnchorWhat::At { vertical, at, from_end } => {
                let vertical = vertical != self.transpose;
                let mirrored = if vertical { self.y } else { self.x };
                if mirrored {
                    AnchorWhat::At {
                        vertical,
                        at: 1.0 - at,
                        from_end: !from_end,
                    }
                } else {
                    AnchorWhat::At { vertical, at, from_end }
                }
            }
            AnchorWhat::Size(AnchorSize::Width) if self.transpose => AnchorWhat::Size(AnchorSize::Height),
            AnchorWhat::Size(AnchorSize::Height) if self.transpose => AnchorWhat::Size(AnchorSize::Width),
            w => w,
        }
    }
}

/// One fallback of a box's, as `ruin::flow` places it.
pub(crate) struct TryStyle {
    pub style: Style,
    pub area: Option<Area>,
    pub flips: Flips,
    /// Its `position-anchor`, which a `@position-try` rule can change.
    pub default: Option<AnchorName>,
}

/// The fallbacks of the positioned element at DOM index `dom`.
pub(crate) struct Tries {
    pub dom: usize,
    /// `position-try-order`: by the room across (`Some(true)`), down, or as written.
    pub order: Option<bool>,
    pub options: Vec<TryStyle>,
    /// Which `ruin::flow` is using: 0 for the box's own style, else the fallback before it.
    pub active: AtomicU8,
}

/// The fallbacks `style` gives the element `node`, whose own style is `own` in `ruin::flow`'s terms, with the math
/// functions in them added to `rel`'s.
pub(crate) fn tries_of(
    style: &ComputedStyle,
    own: &Style,
    ctx: &LengthCtx,
    node: crate::dom::NodeId,
    rel: &mut Relative,
) -> Option<Tries> {
    let fallbacks = style.position_try_fallbacks();
    if fallbacks.is_empty() {
        return None;
    }
    let rtl = style.direction == crate::style::computed::TextDirection::Rtl;
    let options = fallbacks
        .iter()
        .take(usize::from(u8::MAX))
        .enumerate()
        .map(|(i, f)| {
            let tried = style.tried_style(i);
            let from = tried.unwrap_or(style);
            let mut s = own.clone();
            if let Some(t) = tried {
                let t = style_to_flow(t, ctx, node, rel);
                s.inset = t.inset;
                s.margin = t.margin;
                s.size = t.size;
                s.min_size = t.min_size;
                s.max_size = t.max_size;
                s.justify_self = t.justify_self;
                s.align_self = t.align_self;
            }
            let flips = Flips::of(&f.tactics, rtl);
            flips.style(&mut s);
            TryStyle {
                style: s,
                area: match f.area {
                    Some(area) => Area::with(from, Some(area)),
                    None => Area::of(from),
                },
                flips,
                default: from.position_anchor(),
            }
        })
        .collect();
    Some(Tries {
        dom: node.index(),
        order: style.position_try_order().across(),
        options,
        active: AtomicU8::new(0),
    })
}

impl Boxes {
    /// Sets the fallbacks of the element at DOM index `dom`.
    pub(crate) fn set_tries(&mut self, dom: usize, tries: Option<Tries>) {
        let all = &mut self.anchors.tries;
        let at = all.iter().position(|t| t.dom == dom);
        match (at, tries) {
            (Some(i), Some(t)) => all[i] = t,
            (Some(i), None) => {
                all.swap_remove(i);
            }
            (None, Some(t)) => all.push(t),
            (None, None) => {}
        }
    }

    /// The fallbacks of the box `n`'s element, if it has any.
    pub(crate) fn tries_of(&self, n: NodeId) -> Option<&Tries> {
        if self.anchors.tries.is_empty() {
            return None;
        }
        let (Kind::Element(e) | Kind::TextBox(e, _)) = self.kind(n) else {
            return None;
        };
        self.tries_at(e.index())
    }

    /// The fallbacks of the element at DOM index `dom`, if it has any.
    pub(crate) fn tries_at(&self, dom: usize) -> Option<&Tries> {
        self.anchors.tries.iter().find(|t| t.dom == dom)
    }

    /// The fallback the element at DOM index `dom` is placed with, if it isn't placed with its own style.
    pub(crate) fn active_try(&self, dom: usize) -> Option<&TryStyle> {
        let t = self.tries_at(dom)?;
        let i = t.active.load(Ordering::Relaxed);
        t.options.get(usize::from(i).checked_sub(1)?)
    }

    /// Makes the box `n` placed with its fallback `i` (0 for its own style).
    pub(crate) fn use_try(&self, n: NodeId, i: usize) {
        if let Some(t) = self.tries_of(n) {
            t.active.store(i.min(t.options.len()) as u8, Ordering::Relaxed);
        }
    }

    /// The style box `n` is placed with: its own, or the fallback it's using.
    pub(crate) fn placed_style(&self, n: NodeId) -> &Style {
        match self.tries_of(n) {
            Some(t) => match usize::from(t.active.load(Ordering::Relaxed)).checked_sub(1) {
                Some(i) => &t.options[i].style,
                None => self.style_at(n),
            },
            None => self.style_at(n),
        }
    }
}
