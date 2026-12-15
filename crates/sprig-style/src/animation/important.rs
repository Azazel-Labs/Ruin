//! Animation priority by longhand. Border sides and radius corners remain independent.
use crate::props::Decl;
use crate::transition::Animatable;

/// The animatable longhands protected by important declarations. One bit per property,
/// with no allocation or inherited priority.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Important(u64);

const _: () = assert!(Animatable::ALL.len() <= u64::BITS as usize);

impl Important {
    /// Marks the declaration's longhand as important after shorthand/var expansion.
    pub(crate) fn mark(&mut self, decl: &Decl) {
        if let Some(mask) = target(decl) {
            self.0 |= mask;
        }
    }

    /// Whether every longhand written by this resolved declaration is important.
    pub fn blocks(&self, decl: &Decl) -> bool {
        target(decl).is_some_and(|mask| self.0 & mask == mask)
    }
}

fn target(decl: &Decl) -> Option<u64> {
    if let Decl::Logical(_, d) = decl {
        // Both sides an inline-side property can write, whichever the box's direction picks.
        let sides = [target(d), target(&crate::props::mirrored(d))];
        return sides.into_iter().flatten().reduce(|a, b| a | b);
    }
    Animatable::of_decl(decl).map(|property| 1 << property as u64)
}
