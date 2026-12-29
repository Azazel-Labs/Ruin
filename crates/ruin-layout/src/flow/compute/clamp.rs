//! Clamping a block container's content after a number of lines, or where it's as tall as the container may be (CSS
//! `continue: collapse`): what comes after isn't laid out at all.
//!
//! The container is laid out twice: once to find where to clamp it, counting the lines and measuring how tall it would be
//! cut at each place it may be, then with what's after that place left out.

use super::block::BlockContext;
use crate::flow::sys::Vec;
use crate::flow::tree::{CollapsibleMarginSet, NodeId};
use core::num::NonZeroU16;

/// How much taller than it may be a container may come out, for rounding.
const SLACK: f32 = 0.01;

/// What a block container's content is clamped to: a number of lines, what fits in its height, or the earlier of the two.
/// In two bytes, as every box's style has room for one: whether the height counts in the highest bit, the lines in the
/// others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clamp(NonZeroU16);

/// The bit of a [`Clamp`] that says its height counts.
const HEIGHT: u16 = 1 << 15;

impl Clamp {
    /// Keeps the first `lines` (32,767 at most), and with `height` only what fits in the container's height, or in the
    /// most it may be. `None` when neither says anything.
    pub fn new(lines: Option<u16>, height: bool) -> Option<Clamp> {
        let lines = lines.unwrap_or(0).min(HEIGHT - 1);
        NonZeroU16::new(lines | if height { HEIGHT } else { 0 }).map(Clamp)
    }

    /// How many lines are kept.
    pub fn lines(self) -> Option<u16> {
        Some(self.0.get() & !HEIGHT).filter(|&n| n > 0)
    }

    /// Whether only what fits in the container's height is.
    pub fn height(self) -> bool {
        self.0.get() & HEIGHT != 0
    }
}

/// Where content may be clamped.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum At {
    /// Before all of it.
    Start,
    /// After this many of a leaf's lines, with more after them.
    Line(NodeId, u16),
    /// After a box in flow, before the next in the same box.
    After(NodeId),
}

/// Where a container's content is clamped.
#[derive(Clone, Copy, Debug)]
struct Point {
    /// Which place that is.
    at: At,
    /// The leaf whose last line is the last thing before it, with only the ends of boxes between.
    line: Option<NodeId>,
}

/// A clamp in a block formatting context, as its content is laid out.
#[derive(Debug)]
pub(crate) enum Clamping {
    /// Still to be found.
    Finding(Finding),
    /// Where it was found to be, if anywhere, and whether what's laid out next comes after it.
    Found(Option<At>, Option<NodeId>, bool),
}

/// Looking for where to clamp.
#[derive(Debug)]
pub(crate) struct Finding {
    /// How many lines are still to come before it, when it's after a number of them.
    lines: Option<u16>,
    /// How tall the container may be, when that's what clamps it.
    room: Option<f32>,
    /// The boxes what's laid out next is in, the container first.
    open: Vec<Open>,
    /// The leaf whose last line is the last thing laid out.
    last: Option<NodeId>,
    /// The last place that left the container no taller than it may be.
    fits: Point,
    /// The place, once it's found.
    point: Option<Point>,
}

/// A box in the container's formatting context, being laid out. Its place is from the container's top.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Open {
    /// Where its top is without the margins that collapse through it.
    base: f32,
    /// Those margins, as far as they're known from outside it.
    pending: CollapsibleMarginSet,
    /// Its top.
    top: f32,
    /// Its bottom padding and border.
    end: f32,
    /// Its bottom margin.
    margin: f32,
    /// Its height, where that doesn't come from its content.
    height: Option<f32>,
    /// The least that may be.
    least: Option<f32>,
    /// The most that may be.
    most: Option<f32>,
}

/// What of a box in flow says how tall the boxes around it are when it's cut.
pub(crate) struct Ends {
    /// Its bottom padding and border.
    pub(crate) end: f32,
    /// Its bottom margin.
    pub(crate) margin: f32,
    /// Its height, where that doesn't come from its content.
    pub(crate) height: Option<f32>,
    /// The least that may be.
    pub(crate) least: Option<f32>,
    /// The most that may be.
    pub(crate) most: Option<f32>,
}

impl Clamping {
    /// Looks for where `clamp` cuts a container that may be `room` tall.
    pub(crate) fn find(clamp: Clamp, room: Option<f32>) -> Clamping {
        Clamping::Finding(Finding {
            lines: clamp.lines(),
            room: room.filter(|_| clamp.height()),
            open: Vec::new(),
            last: None,
            fits: Point {
                at: At::Start,
                line: None,
            },
            point: None,
        })
    }

    /// Cuts where `self` found, and says whether that's anywhere.
    pub(crate) fn found(self) -> (Clamping, bool) {
        let point = match self {
            Clamping::Finding(f) => f.point,
            Clamping::Found(..) => None,
        };
        let at = point.map(|p| p.at);
        let over = at == Some(At::Start);
        (Clamping::Found(at, point.and_then(|p| p.line), over), point.is_some())
    }
}

impl Finding {
    /// How tall the container is with its content cut `bottom` down from its top, with `margins` under that: `None` where
    /// that's past the end of a box whose height doesn't come from its content.
    fn height_at(&self, mut bottom: f32, mut margins: CollapsibleMarginSet) -> Option<f32> {
        for (i, b) in self.open.iter().enumerate().rev() {
            if i == 0 || b.end > 0.0 || b.height.is_some() {
                bottom += margins.resolve() + b.end;
                margins = CollapsibleMarginSet::ZERO;
            }
            let own = bottom - b.top;
            let most = b.most.unwrap_or(f32::INFINITY);
            let used = b.height.unwrap_or(own.min(most).max(b.least.unwrap_or(0.0)));
            if own > used + SLACK {
                return None;
            }
            bottom = b.top + used;
            margins = margins.collapse_with_margin(b.margin);
        }
        Some(bottom)
    }

    /// Takes a place to clamp at, with the container's content reaching `bottom` down from its top.
    fn place(&mut self, at: At, bottom: f32, margins: CollapsibleMarginSet) {
        if self.point.is_some() {
            return;
        }
        let line = match at {
            At::After(_) => self.last,
            _ => None,
        };
        let here = Point { at, line };
        if let Some(room) = self.room
            && let Some(height) = self.height_at(bottom, margins)
        {
            if height > room + SLACK {
                self.point = Some(self.fits);
                return;
            }
            self.fits = here;
        }
        if self.lines == Some(0) {
            self.point = Some(here);
        }
    }
}

impl BlockContext<'_> {
    /// Whether its formatting context is a clamp's.
    pub fn clamps(&self) -> bool {
        self.clamping().is_some()
    }

    /// Whether where to clamp was looked for, and is found: nothing more need be laid out.
    pub(crate) fn clamp_found(&self) -> bool {
        matches!(self.clamping(), Some(Clamping::Finding(f)) if f.point.is_some())
    }

    /// Whether what's laid out next comes after a clamp.
    pub(crate) fn past_clamp(&self) -> bool {
        matches!(self.clamping(), Some(Clamping::Found(_, _, true)))
    }

    /// What it goes by while where to clamp is looked for.
    fn finding(&mut self) -> Option<&mut Finding> {
        match self.clamping_mut() {
            Some(Clamping::Finding(f)) => Some(f),
            _ => None,
        }
    }

    /// Starts on a clamping container's content, itself what [`Ends`] says.
    pub(crate) fn clamp_from(&mut self, ends: Ends) {
        if let Some(f) = self.finding() {
            f.open.push(Open {
                base: 0.0,
                pending: CollapsibleMarginSet::ZERO,
                top: 0.0,
                end: ends.end,
                margin: ends.margin,
                height: ends.height,
                least: ends.least,
                most: ends.most,
            });
        }
    }

    /// Takes the margins of its content that collapse through its top, `through`, so far as they're known.
    pub(crate) fn clamp_moved(&mut self, through: CollapsibleMarginSet) {
        if let Some(b) = self.finding().and_then(|f| f.open.last_mut()) {
            b.top = b.base + b.pending.collapse_with_set(through).resolve();
        }
    }

    /// Meets a box in flow, or a clamp before it: after box `after` if there's one in flow before it here, the content
    /// reaching `bottom` down from this box's top, with `margins` under that.
    pub(crate) fn clamp_between(&mut self, after: Option<NodeId>, bottom: f32, margins: CollapsibleMarginSet) {
        let Some(f) = self.finding() else { return };
        if let (Some(after), Some(b)) = (after, f.open.last()) {
            let top = b.top;
            f.place(At::After(after), top + bottom, margins);
        }
        f.last = None;
    }

    /// Goes into a box in flow, `y` down from this one's top: with the margins `above` it if they collapse with its own,
    /// or, when they're through this box's top, those as well as this one's.
    pub(crate) fn clamp_into(&mut self, y: f32, above: CollapsibleMarginSet, through: bool, ends: Ends) {
        let Some(f) = self.finding() else { return };
        let Some(&b) = f.open.last() else { return };
        let (base, pending) = if through {
            (b.base, b.pending.collapse_with_set(above))
        } else {
            (b.top + y, above)
        };
        f.open.push(Open {
            base,
            pending,
            top: base + pending.resolve(),
            end: ends.end,
            margin: ends.margin,
            height: ends.height,
            least: ends.least,
            most: ends.most,
        });
    }

    /// Goes out of box `n`, which [`Self::clamp_into`] went into: with a clamp after it, what's next is past that.
    pub(crate) fn clamp_out(&mut self, n: NodeId) {
        match self.clamping_mut() {
            Some(Clamping::Finding(f)) => {
                f.open.pop();
            }
            Some(Clamping::Found(at, _, over)) => *over |= *at == Some(At::After(n)),
            None => {}
        }
    }

    /// The end of the container's content, which reaches `bottom` down from its top with `margins` under that.
    pub(crate) fn clamp_end(&mut self, bottom: f32, margins: CollapsibleMarginSet) {
        if let Some(f) = self.finding()
            && f.point.is_none()
            && let Some(room) = f.room
            && f.height_at(bottom, margins).is_some_and(|h| h > room + SLACK)
        {
            f.point = Some(f.fits);
        }
    }

    /// Takes leaf `n`'s lines, the bottom of each from its top in `bottoms`.
    pub fn clamp_lines(&mut self, n: NodeId, bottoms: &[f32]) {
        let Some(f) = self.finding() else { return };
        let top = f.open.last().map_or(0.0, |b| b.top);
        for (i, bottom) in bottoms.iter().enumerate() {
            f.lines = f.lines.map(|l| l.saturating_sub(1));
            if i + 1 < bottoms.len() {
                f.place(At::Line(n, (i + 1) as u16), top + bottom, CollapsibleMarginSet::ZERO);
            }
        }
        if !bottoms.is_empty() {
            f.last = Some(n);
        }
    }

    /// How many of leaf `n`'s lines are kept, if not all, and whether what comes after it is cut, right after its last
    /// line. `None` while that's being found.
    pub fn clamped_leaf(&mut self, n: NodeId) -> Option<(Option<u16>, bool)> {
        let Some(Clamping::Found(at, line, over)) = self.clamping_mut() else {
            return None;
        };
        let lines = match *at {
            Some(At::Line(l, lines)) if l == n => {
                *over = true;
                Some(lines)
            }
            _ => None,
        };
        Some((lines, *line == Some(n)))
    }
}
