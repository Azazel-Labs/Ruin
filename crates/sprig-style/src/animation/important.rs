//! Animation priority by longhand. Border sides and radius corners remain independent.
use crate::props::Decl;
use crate::transition::Animatable;

/// The animatable longhands protected by important declarations. One byte per property family,
/// with no allocation or inherited priority; adding an animatable grows the array.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Important([u8; Animatable::ALL.len()]);

impl Important {
    /// Marks the declaration's longhand as important after shorthand/var expansion.
    pub(crate) fn mark(&mut self, decl: &Decl) {
        if let Some((property, mask)) = target(decl) {
            self.0[property as usize] |= mask;
        }
    }

    /// Whether every longhand written by this resolved declaration is important.
    pub fn blocks(&self, decl: &Decl) -> bool {
        target(decl).is_some_and(|(property, mask)| self.0[property as usize] & mask == mask)
    }
}

fn target(decl: &Decl) -> Option<(Animatable, u8)> {
    let property = Animatable::of_decl(decl)?;
    let mask = match property {
        Animatable::BorderColor => match decl.longhand_name() {
            "border-top-color" => 1,
            "border-right-color" => 2,
            "border-bottom-color" => 4,
            "border-left-color" => 8,
            _ => 15,
        },
        Animatable::BorderRadius => match decl.longhand_name() {
            "border-top-left-radius" => 1,
            "border-top-right-radius" => 2,
            "border-bottom-right-radius" => 4,
            "border-bottom-left-radius" => 8,
            _ => 15,
        },
        _ => 1,
    };
    Some((property, mask))
}
