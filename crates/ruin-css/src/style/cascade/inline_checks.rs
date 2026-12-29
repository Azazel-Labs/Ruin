//! What a plain inline element (laid out in its parent's text, with no box of its own) doesn't use: properties
//! CSS doesn't apply to it (a transform, a size) and ones Ruin doesn't draw on it (a filter, a clip path). Each
//! one set is reported, at its declaration, rather than ignored.

use super::*;
use crate::style::computed::{BlendMode, ClipPathValue, Isolation, MaskValue, Position};
use crate::style::values::{LengthAuto, Size};

/// Whether `style` (its parent's `parent`) is a plain inline element: `display: inline`, not floated or
/// positioned out of flow, in a parent whose content is laid out as text (not a flex or grid container, whose
/// children are boxes).
pub(crate) fn plain_inline(style: &ComputedStyle, parent: &ComputedStyle) -> bool {
    style.display.is_inline()
        && style.float == Float::None
        && !style.position.out_of_flow()
        && parent.display.lays_out_text()
}

/// A property a plain inline element doesn't use, when its value isn't the one that does nothing.
struct Unused {
    set: fn(&ComputedStyle) -> bool,
    declares: fn(&Decl) -> bool,
    code: &'static str,
    message: &'static str,
    help: &'static str,
}

const APPLY: &str = "inapplicable-property";
const BOXED: &str = "make it `display: inline-block` to give it a box";

const UNUSED: &[Unused] = &[
    Unused {
        set: |s| s.text_box.trim != crate::style::computed::TextBoxTrim::None,
        declares: |d| matches!(d, Decl::TextBoxTrim(t) if *t != crate::style::computed::TextBoxTrim::None),
        code: "unsupported-value",
        message: "Ruin trims a block's lines, not an inline element's content box",
        help: "set `text-box` on the block holding the text",
    },
    Unused {
        set: |s| s.has_transform(),
        declares: |d| {
            matches!(
                d,
                Decl::Transform(_) | Decl::Translate(_) | Decl::Rotate(_) | Decl::Scale(_) | Decl::OffsetPath(..)
            )
        },
        code: APPLY,
        message: "a transform doesn't apply to an inline element",
        help: BOXED,
    },
    Unused {
        set: |s| s.width != Size::Auto || s.min_width != Size::Auto || s.max_width != Size::None,
        declares: |d| matches!(d, Decl::Width(_) | Decl::MinWidth(_) | Decl::MaxWidth(_)),
        code: APPLY,
        message: "a width doesn't apply to an inline element",
        help: BOXED,
    },
    Unused {
        set: |s| s.height != Size::Auto || s.min_height != Size::Auto || s.max_height != Size::None,
        declares: |d| matches!(d, Decl::Height(_) | Decl::MinHeight(_) | Decl::MaxHeight(_)),
        code: APPLY,
        message: "a height doesn't apply to an inline element",
        help: BOXED,
    },
    Unused {
        set: |s| s.aspect_ratio.is_some(),
        declares: |d| matches!(d, Decl::AspectRatio(Some(_))),
        code: APPLY,
        message: "`aspect-ratio` doesn't apply to an inline element",
        help: BOXED,
    },
    Unused {
        set: |s| s.position == Position::Relative && s.inset.iter().any(|i| matches!(i, LengthAuto::Length(_))),
        declares: |d| matches!(d, Decl::Inset(_, LengthAuto::Length(_))),
        code: "unsupported-value",
        message: "an inline element isn't moved by its `position: relative` insets",
        help: BOXED,
    },
    Unused {
        set: |s| !s.filter.is_empty(),
        declares: |d| matches!(d, Decl::Filter(f) if !f.is_empty()),
        code: "unsupported-value",
        message: "an inline element's `filter` isn't drawn",
        help: BOXED,
    },
    Unused {
        set: |s| !s.backdrop_filter.is_empty(),
        declares: |d| matches!(d, Decl::BackdropFilter(f) if !f.is_empty()),
        code: "unsupported-value",
        message: "an inline element's `backdrop-filter` isn't drawn",
        help: BOXED,
    },
    Unused {
        set: |s| s.effect.is_some(),
        declares: |d| matches!(d, Decl::Effect(Some(_))),
        code: "unsupported-value",
        message: "an inline element's `effect` isn't drawn",
        help: BOXED,
    },
    Unused {
        set: |s| s.look().is_some(),
        declares: |d| matches!(d, Decl::Appearance(Some(_))),
        code: "unsupported-value",
        message: "the app doesn't draw an inline element's `appearance: host()`",
        help: BOXED,
    },
    Unused {
        set: |s| !matches!(s.clip_path.path(), ClipPathValue::None),
        declares: |d| matches!(d, Decl::ClipPath(c) if !matches!(c, ClipPathValue::None)),
        code: "unsupported-value",
        message: "an inline element isn't clipped by its `clip-path`",
        help: BOXED,
    },
    Unused {
        set: |s| !matches!(s.mask, MaskValue::None),
        declares: |d| matches!(d, Decl::Mask(m) if !matches!(m, MaskValue::None)),
        code: "unsupported-value",
        message: "an inline element isn't masked by its `mask`",
        help: BOXED,
    },
    Unused {
        set: |s| s.isolation == Isolation::Isolate,
        declares: |d| matches!(d, Decl::Isolation(Isolation::Isolate)),
        code: "unsupported-value",
        message: "an inline element's `isolation` doesn't group what it draws: its opacity fades each part on its own",
        help: BOXED,
    },
    Unused {
        set: |s| s.mix_blend_mode != BlendMode::Normal,
        declares: |d| matches!(d, Decl::MixBlendMode(m) if *m != BlendMode::Normal),
        code: "unsupported-value",
        message: "an inline element isn't blended by its `mix-blend-mode`",
        help: BOXED,
    },
];

/// Reports through `report` (a declaration's test, and the diagnostic's code, message and help) each property
/// plain inline element `style` sets but doesn't use.
pub(crate) fn check(
    style: &ComputedStyle,
    mut report: impl FnMut(fn(&Decl) -> bool, &'static str, &'static str, &'static str),
) {
    for u in UNUSED {
        if (u.set)(style) {
            report(u.declares, u.code, u.message, u.help);
        }
    }
}
