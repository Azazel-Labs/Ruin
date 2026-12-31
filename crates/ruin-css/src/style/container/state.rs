//! Scroll-state queries, `@container scroll-state(...)`: whether a scroll container can scroll further a way
//! (`scrollable`), which way it was last scrolled (`scrolled`), and whether an element is what its scroll container
//! snapped to (`snapped`). `stuck` asks of `position: sticky`, which Ruin doesn't have.

use crate::dom::Side;
use crate::style::token::{Tok, Token, name_eq};

/// The edges and axes `scrollable` and `scrolled` name, in the order of their bits.
const WAYS: [&str; 12] = [
    "top",
    "right",
    "bottom",
    "left",
    "block-start",
    "inline-start",
    "inline-end",
    "block-end",
    "x",
    "y",
    "block",
    "inline",
];
const SCROLLABLE: u32 = 0;
const SCROLLED: u32 = 12;
const SNAPPED: u32 = 24;
/// What `snapped` names, in the order of its bits.
const SNAPS: [&str; 5] = ["x", "y", "block", "inline", "both"];

/// What the scroll-state queries of a container answer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScrollState(u32);

impl ScrollState {
    /// The scroll container can scroll `side`'s way; `sides` are its block start, inline start, inline end and block
    /// end.
    pub fn scrollable(&mut self, side: Side, sides: [Side; 4]) {
        self.way(SCROLLABLE, side, sides);
    }

    /// The scroll container was last scrolled `side`'s way, on that axis.
    pub fn scrolled(&mut self, side: Side, sides: [Side; 4]) {
        self.way(SCROLLED, side, sides);
    }

    /// It's what its scroll container snapped to across (`x`) and down (`y`); `vertical` says that the scroll container's
    /// writing mode is.
    pub fn snapped(&mut self, x: bool, y: bool, vertical: bool) {
        let (block, inline) = if vertical { (x, y) } else { (y, x) };
        for (i, on) in [x, y, block, inline, x && y].into_iter().enumerate() {
            self.0 |= u32::from(on) << (SNAPPED + i as u32);
        }
    }

    fn way(&mut self, feature: u32, side: Side, sides: [Side; 4]) {
        let across = matches!(side, Side::Left | Side::Right);
        // The block axis's sides are the first and the last.
        let block = side == sides[0] || side == sides[3];
        let logical = sides.iter().position(|s| *s == side).map(|i| 4 + i as u32);
        let axes = [if across { 8 } else { 9 }, if block { 10 } else { 11 }];
        for bit in [Some(side as u32), logical, Some(axes[0]), Some(axes[1])]
            .into_iter()
            .flatten()
        {
            self.0 |= 1 << (feature + bit);
        }
    }
}

/// One feature of a scroll-state query: whether a container has any of its bits, or with `none`, has none.
#[derive(Clone, Copy, Debug)]
pub(in crate::style) struct StateFeature {
    bits: u32,
    none: bool,
}

impl StateFeature {
    /// `scrollable: right`, `snapped: none`, or `snapped` alone, which any value but `none` meets. `None` for one Ruin
    /// doesn't answer.
    pub(in crate::style) fn parse(toks: &[Token<'_>]) -> Option<StateFeature> {
        let mut toks = toks.iter().map(|t| t.tok).filter(|t| *t != Tok::Whitespace);
        let Some(Tok::Ident(name)) = toks.next() else {
            return None;
        };
        let (first, names): (u32, &[&str]) = match () {
            () if name_eq(name, "scrollable") => (SCROLLABLE, &WAYS),
            () if name_eq(name, "scrolled") => (SCROLLED, &WAYS),
            () if name_eq(name, "snapped") => (SNAPPED, &SNAPS),
            () => return None,
        };
        let all = ((1 << names.len()) - 1) << first;
        let any = |none| Some(StateFeature { bits: all, none });
        match (toks.next(), toks.next(), toks.next()) {
            (None, ..) => any(false),
            (Some(Tok::Colon), Some(Tok::Ident(value)), None) => {
                if name_eq(value, "none") {
                    return any(true);
                }
                let i = names.iter().position(|n| name_eq(value, n))?;
                Some(StateFeature {
                    bits: 1 << (first + i as u32),
                    none: false,
                })
            }
            _ => None,
        }
    }

    pub(in crate::style) fn matches(self, state: ScrollState) -> bool {
        (state.0 & self.bits != 0) != self.none
    }
}

crate::cook::wire::wire! { struct StateFeature { bits, none } }
