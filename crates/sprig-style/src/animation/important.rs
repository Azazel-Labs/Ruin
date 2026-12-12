//! Animation priority by longhand. Border sides and radius corners remain independent.
use crate::props::Decl;
use crate::transition::Animatable;

/// The animatable longhands protected by important declarations. One bit per property,
/// plus four corner bits while radius tracks remain grouped. No allocation or inherited priority.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Important(u32);

const _: () = assert!(Animatable::ALL.len() + 4 <= u32::BITS as usize);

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

fn target(decl: &Decl) -> Option<u32> {
    let property = Animatable::of_decl(decl)?;
    let mask = match property {
        Animatable::BorderRadius => {
            (match decl.longhand_name() {
                "border-top-left-radius" => 1,
                "border-top-right-radius" => 2,
                "border-bottom-right-radius" => 4,
                "border-bottom-left-radius" => 8,
                _ => 15,
            }) << Animatable::ALL.len()
        }
        _ => 1 << property as u32,
    };
    Some(mask)
}
