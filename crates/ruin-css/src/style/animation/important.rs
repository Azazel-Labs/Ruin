//! Animation priority by longhand. Border sides and radius corners remain independent.
use crate::style::props::Decl;
use crate::style::transition::Animatable;

/// The animatable longhands protected by important declarations. One bit per property,
/// with no allocation or inherited priority. Bytes, so that a style has no room between it and what's beside it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Important([u8; BYTES]);

/// A bit for each of [`Animatable::ALL`], and for [`Animatable::Place`], which isn't one of them.
const BYTES: usize = (Animatable::ALL.len() + 1).div_ceil(8);

impl Important {
    fn bits(self) -> u128 {
        let mut all = [0; 16];
        all[..BYTES].copy_from_slice(&self.0);
        u128::from_le_bytes(all)
    }

    /// Marks the declaration's longhand as important after shorthand/var expansion.
    pub(crate) fn mark(&mut self, decl: &Decl) {
        if let Some(mask) = target(decl) {
            let all = (self.bits() | mask).to_le_bytes();
            self.0.copy_from_slice(&all[..BYTES]);
        }
    }

    /// Whether every longhand written by this resolved declaration is important.
    pub fn blocks(&self, decl: &Decl) -> bool {
        target(decl).is_some_and(|mask| self.bits() & mask == mask)
    }

    /// Whether this resolved declaration can't set `property`, one of what it writes: a position is two, and one of
    /// them alone may be important.
    pub(super) fn keeps(&self, property: Animatable, decl: &Decl) -> bool {
        self.blocks(decl) || is_position(decl) && self.bits() & (1 << property as u32) != 0
    }
}

/// One declaration of two longhands that animate apart.
fn is_position(decl: &Decl) -> bool {
    matches!(decl, Decl::BackgroundPosition(_) | Decl::Wide("background-position", _))
}

fn target(decl: &Decl) -> Option<u128> {
    if let Decl::Logical(_, d) = decl {
        // Every side a flow-relative property can write, whichever the box's writing mode and direction pick.
        return crate::style::props::every_mapping(d)
            .filter_map(|d| target(&d))
            .reduce(|a, b| a | b);
    }
    if is_position(decl) {
        let axes = Animatable::shorthand("background-position").iter();
        return axes.map(|&p| 1 << p as u32).reduce(|a: u128, b| a | b);
    }
    Animatable::of_decl(decl).map(|property| 1 << property as u32)
}
