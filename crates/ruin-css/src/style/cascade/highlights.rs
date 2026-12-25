//! Cascading `::selection` and the other highlights: each from the parent's highlight of its kind.

use super::rollback::Scope;
use super::*;
use crate::style::computed::{ComputedStyle, Decorations, HighlightStyle, Highlights};
use crate::style::values::ColorValue;

/// Gives `style`, just cascaded, the highlights the rules in `matched` say, over those it inherited.
pub(crate) fn cascade<'d, I: Iterator<Item = (SourceId, &'d Declaration, bool, Scope)>>(
    style: &mut ComputedStyle,
    matched: &[(u32, u32)],
    names: &[Atom],
    decls_of: impl Fn(u32) -> I,
    root: Root,
    viewport: (f32, f32),
    work: &mut Work<'_, '_, '_>,
) {
    let mut own = style.decor().highlights.as_deref().cloned().unwrap_or_default();
    let first = PseudoElement::Selection.code();
    let mut kinds: Vec<u32> = matched.iter().map(|&(_, r)| r >> KIND_SHIFT).collect();
    kinds.retain(|&k| k >= first);
    kinds.sort_unstable();
    kinds.dedup();
    for kind in kinds {
        let element = PseudoElement::of_code(kind, names);
        #[cfg(feature = "inspect")]
        if let Some(trace) = work.trace.as_mut() {
            trace.kind = kind;
        }
        let inherited = own.of(element).cloned().unwrap_or_default();
        let made = one(style, &inherited, || decls_of(kind), root, viewport, work);
        own.set(element, made);
    }
    if style.decor().highlights.as_deref() != Some(&own) && own != Highlights::default() {
        style.set_decor(|d| d.highlights = Some(Arc::new(own)));
    }
}

/// The highlight of text styled `style` that declarations `decls` say, over the one it inherits.
fn one<'d, I: Iterator<Item = (SourceId, &'d Declaration, bool, Scope)>>(
    style: &ComputedStyle,
    inherited: &HighlightStyle,
    decls: impl Fn() -> I,
    root: Root,
    viewport: (f32, f32),
    work: &mut Work<'_, '_, '_>,
) -> HighlightStyle {
    // A highlight's properties are all inherited, from the highlight; what they're measured in is the element's.
    let mut parent = ComputedStyle::inherit(style);
    parent.color = inherited.color.unwrap_or(style.color);
    parent.background_color =
        ColorValue::Color(inherited.background.unwrap_or(crate::style::values::Color::TRANSPARENT));
    parent.text_shadow = inherited.shadow.clone();
    parent.decorations = inherited.lines.clone().unwrap_or_default();
    parent.text_fill_color = ColorValue::CurrentColor;
    let sets = |names: &[&str]| decls().any(|(_, d, _, _)| names.contains(&d.decl.longhand_name()));
    let mut made = parent.clone();
    cascade_into(&mut made, &parent, &decls, root, viewport, work);
    let lined = sets(&["text-decoration", "text-decoration-line"]);
    if lined {
        made.decorations = Decorations::default();
        made.finish_decorations(root, viewport);
    }
    let colored = sets(&["color", "-webkit-text-fill-color"]);
    let filled = sets(&["background", "background-color"]);
    HighlightStyle {
        color: if colored {
            Some(made.text_color())
        } else {
            inherited.color
        },
        background: if filled {
            Some(made.background_color.resolve(made.color))
        } else {
            inherited.background
        },
        lines: if lined {
            Some(made.decorations)
        } else {
            inherited.lines.clone()
        },
        shadow: made.text_shadow,
    }
}
