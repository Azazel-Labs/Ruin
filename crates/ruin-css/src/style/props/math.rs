//! `math-style`, `math-shift` and `math-depth`.

use super::*;

/// A `math-depth`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MathDepth {
    /// One more than the parent's where that's set compactly, else the parent's.
    AutoAdd,
    Add(i32),
    Is(i32),
}

impl MathDepth {
    /// Sets the depth of `s`, whose parent is `parent`, and the size that goes with it.
    pub(super) fn apply(self, s: &mut ComputedStyle, parent: &ComputedStyle) {
        let of = i32::from(parent.math.depth());
        let depth = match self {
            MathDepth::AutoAdd => of + i32::from(parent.math.style() == MathStyle::Compact),
            MathDepth::Add(n) => of.saturating_add(n),
            MathDepth::Is(n) => n,
        };
        set_depth(s, parent, depth);
    }
}

/// Sets `s`'s depth to `depth`: with `font-size: math`, whichever of the two was declared last, its size is by it.
pub(super) fn set_depth(s: &mut ComputedStyle, parent: &ComputedStyle, depth: i32) {
    s.math.set_depth(depth);
    if s.math.sized() {
        s.font_size = Math::size(parent.font_size, parent.math.depth(), s.math.depth());
    }
}

pub(super) fn parse(name: &str, i: &mut Input<'_, '_>, out: &mut Vec<Decl>) -> Result<(), Option<DeclError>> {
    out.push(match name {
        "math-style" => Decl::MathStyle(match i.ident().map(lowercase).as_deref() {
            Some("normal") => MathStyle::Normal,
            Some("compact") => MathStyle::Compact,
            _ => return Err(None),
        }),
        "math-shift" => Decl::MathShift(match i.ident().map(lowercase).as_deref() {
            Some("normal") => MathShift::Normal,
            Some("compact") => MathShift::Compact,
            _ => return Err(None),
        }),
        "math-depth" => Decl::MathDepth(match i.peek() {
            Some(Tok::Function(f)) if f.eq_ignore_ascii_case("add") => {
                i.next();
                let mut args = i.args().ok_or(None)?;
                let n = args.integer().ok_or(None)?;
                if !args.at_end() {
                    return Err(None);
                }
                MathDepth::Add(n)
            }
            Some(Tok::Ident(v)) if v.eq_ignore_ascii_case("auto-add") => {
                i.next();
                MathDepth::AutoAdd
            }
            _ => MathDepth::Is(i.integer().ok_or(None)?),
        }),
        _ => return Err(None),
    });
    Ok(())
}
