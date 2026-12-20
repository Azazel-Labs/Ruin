//! Animation priority by longhand. Border sides and radius corners remain independent.
use crate::style::props::Decl;
use crate::style::transition::Animatable;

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
        // Every side a flow-relative property can write, whichever the box's writing mode and direction pick.
        return crate::style::props::every_mapping(d)
            .filter_map(|d| target(&d))
            .reduce(|a, b| a | b);
    }
    Animatable::of_decl(decl).map(|property| 1 << property as u64)
}
