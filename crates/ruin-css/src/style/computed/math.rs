//! MathML Core's properties: whether a formula is set in display style (`math-style`), how high its scripts go
//! (`math-shift`) and how deep in scripts an element is (`math-depth`), which `font-size: math` sizes it by.

/// The math properties an element has, all inherited, together in one byte: whether its `font-size` is `math`, its
/// style, its shift, and its depth in the five bits over them.
#[derive(Clone, Copy, Debug, Default)]
pub struct Math(u8);

impl PartialEq for Math {
    fn eq(&self, other: &Math) -> bool {
        // How it was sized isn't a value of its own.
        self.0 & !SIZED == other.0 & !SIZED
    }
}

impl Eq for Math {}

const SIZED: u8 = 1;
const COMPACT: u8 = 1 << 1;
const LOW: u8 = 1 << 2;
const DEPTH: u32 = 3;

/// `math-style`: how much height a formula takes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MathStyle {
    /// As on a line of its own: big sums with their limits over and under them, roomy fractions.
    #[default]
    Normal,
    /// As in a line of text.
    Compact,
}

/// `math-shift`: how high superscripts go.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MathShift {
    #[default]
    Normal,
    /// Lower, as under a root or a fraction's bar.
    Compact,
}

/// How a font sizes scripts: the first level of them, and the deeper ones. The built-in math font's, which most
/// math fonts are within a few percent of.
const SCRIPT: f32 = 0.7;
const SCRIPT_SCRIPT: f32 = 0.55;

impl Math {
    /// `math-style`.
    pub fn style(self) -> MathStyle {
        if self.0 & COMPACT != 0 {
            MathStyle::Compact
        } else {
            MathStyle::Normal
        }
    }

    /// `math-shift`.
    pub fn shift(self) -> MathShift {
        if self.0 & LOW != 0 {
            MathShift::Compact
        } else {
            MathShift::Normal
        }
    }

    /// `math-depth`: 0 in a formula's own row, one more in each script.
    pub fn depth(self) -> i8 {
        self.0 as i8 >> DEPTH
    }

    pub(crate) fn set_style(&mut self, style: MathStyle) {
        self.set(COMPACT, style == MathStyle::Compact);
    }

    pub(crate) fn set_shift(&mut self, shift: MathShift) {
        self.set(LOW, shift == MathShift::Compact);
    }

    /// Sets its depth to the nearest there's room for, -16 to 15: scripts 15 deep are under a hundredth of the
    /// formula's size.
    pub(crate) fn set_depth(&mut self, depth: i32) {
        let depth = depth.clamp(-16, 15) as i8;
        self.0 = (depth << DEPTH) as u8 | self.0 & (SIZED | COMPACT | LOW);
    }

    /// Whether the element's `font-size` is `math`, sized by its depth.
    pub(crate) fn sized(self) -> bool {
        self.0 & SIZED != 0
    }

    pub(crate) fn set_sized(&mut self, sized: bool) {
        self.set(SIZED, sized);
    }

    fn set(&mut self, bit: u8, on: bool) {
        self.0 = self.0 & !bit | if on { bit } else { 0 };
    }

    /// What a child starts from.
    pub(crate) fn inherited(mut self) -> Math {
        self.set_sized(false);
        self
    }

    /// The size `font-size: math` gives an element at `depth`, of its parent's `size` at depth `from`.
    pub(crate) fn size(size: f32, from: i8, depth: i8) -> f32 {
        let (mut a, b) = (i32::from(from.min(depth)), i32::from(from.max(depth)));
        let mut factor = 1.0;
        // The levels a font says the size of, then as much again for each one deeper.
        if a <= 0 && b >= 2 {
            factor *= SCRIPT_SCRIPT;
            a += 2;
        } else if a == 1 && b >= 2 {
            factor *= SCRIPT_SCRIPT / SCRIPT;
            a += 1;
        } else if a <= 0 && b == 1 {
            factor *= SCRIPT;
            a += 1;
        }
        factor *= 0.71f32.powi(b - a);
        if depth < from { size / factor } else { size * factor }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_value_is_kept_apart_from_the_others() {
        for depth in -16..=15 {
            for style in [MathStyle::Normal, MathStyle::Compact] {
                for shift in [MathShift::Normal, MathShift::Compact] {
                    let mut m = Math::default();
                    m.set_sized(true);
                    m.set_depth(-1);
                    m.set_style(style);
                    m.set_shift(shift);
                    m.set_depth(depth);
                    assert_eq!((m.style(), m.shift(), i32::from(m.depth())), (style, shift, depth));
                    assert!(m.sized() && !m.inherited().sized());
                    assert_eq!(m, m.inherited());
                }
            }
        }
        let mut m = Math::default();
        m.set_depth(i32::MAX);
        assert_eq!(m.depth(), 15);
        m.set_depth(i32::MIN);
        assert_eq!(m.depth(), -16);
    }
}
