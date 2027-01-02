//! Which style changes reach layout, and which make a box a stacking context for paint.

use super::*;

/// Whether a box with this style is a stacking context for paint alone, its z-index aside: what it draws is
/// drawn through something it pushes first (a layer, a clip path, a mask, an effect), so a descendant's
/// `z-index` can't lift it out. Layout keeps descendants under such a box (see `ruin::layout`'s paint order).
/// A box that animates is counted, as it may fade or move while its style stays as it is.
pub fn stacks(s: &ComputedStyle) -> bool {
    s.opacity < 1.0
        || s.isolation == Isolation::Isolate
        || s.mix_blend_mode != BlendMode::Normal
        || !s.filter.is_empty()
        || !s.backdrop_filter.is_empty()
        || s.has_transform()
        || s.perspective.is_some()
        || s.transform_style == TransformStyle::Preserve3d
        || s.effect.is_some()
        || clips(s)
        || s.mask_image.is_some()
        || s.animations.is_some()
        || s.will_change.stacks()
}

/// Whether a box with this style is clipped by its `clip-path` or its `clip`, which is for positioned boxes only.
/// DEBT(until a clip holds what a box above draws of it): in CSS a `clip` makes no stacking context, so a box in it with a
/// `z-index` can be over one that comes after it.
fn clips(s: &ComputedStyle) -> bool {
    match &s.clip_path {
        ClipPathValue::None => false,
        ClipPathValue::Clipped(c) => c.path != ClipPathValue::None || s.position.out_of_flow(),
        _ => true,
    }
}

/// Whether a box with this style is faded, or may come to be with its style as it is: its opacity is below 1, or
/// animates or transitions (once it's on its way back to 1, that's what its style says already).
pub fn may_fade(s: &ComputedStyle) -> bool {
    s.opacity < 1.0
        || s.animations.is_some()
        || (s.transitions.as_ref()).is_some_and(|t| t.covers(crate::style::transition::Animatable::Opacity))
}

/// Whether what's in a box with this style is drawn with it, or may come to be with its style as it is, though it's no
/// stacking context by it: it fades, or a transition moves, blurs or clips it, or its background shows through its text,
/// or the host draws it, or it has a name in a view transition.
pub fn drawn_whole(s: &ComputedStyle) -> bool {
    use crate::style::transition::Animatable::{ClipPath, Filter, OffsetDistance, Place, Transform};
    may_fade(s)
        || (s.transitions.as_ref()).is_some_and(|t| {
            [Transform, Filter, ClipPath, Place, OffsetDistance]
                .into_iter()
                .any(|a| t.covers(a))
        })
        || s.host_look.is_some()
        || (s.background_layers.as_ref())
            .is_some_and(|l| l.clip.iter().flat_map(|c| c.iter()).any(|&c| c == BgClip::Text))
        || *s.view_transition_name() != crate::style::view_transition::ViewName::None
}

/// Whether a box with this style, positioned or not, is the containing block of the absolute and fixed boxes in it: a
/// transform, a perspective, `transform-style: preserve-3d`, a filter, an effect, or layout or paint containment
/// makes it one, and so does a `will-change` that names one of these. A perspective and `preserve-3d` don't apply to
/// inline text.
pub fn holds_fixed(s: &ComputedStyle) -> bool {
    let contain = s.containment();
    let inline = s.display == Display::Inline;
    s.has_transform()
        || !s.filter.is_empty()
        || !s.backdrop_filter.is_empty()
        || s.effect.is_some()
        || (!inline && (s.perspective.is_some() || s.transform_style == TransformStyle::Preserve3d))
        || s.will_change.holds_fixed()
        || contain.layout
        || contain.paint
}

/// Whether a box with this style is the containing block of the absolute boxes in it: a positioned one, or one that
/// `will-change: position` says may be, or one that [holds fixed ones](holds_fixed) too.
pub fn holds_absolute(s: &ComputedStyle) -> bool {
    s.position.positioned() || s.will_change.position() || holds_fixed(s)
}

/// Whether the borders of a box with this style may be shared with the cells around it (`border-collapse: collapse`):
/// their styles then say which one is drawn, and so how wide it is.
fn collapses(s: &ComputedStyle) -> bool {
    s.table().collapse && (s.display.is_table_part() || s.display.inner() == Display::Table)
}

/// Whether a style change can move or resize anything, as opposed to only changing pixels: a box's geometry,
/// how its children flow, or how its text shapes. A change that doesn't can skip layout.
pub fn affects_layout(a: &ComputedStyle, b: &ComputedStyle) -> bool {
    let borders = |s: &ComputedStyle| s.border_style.map(|b| b != BorderStyle::None);
    a.display != b.display
        || a.custom_layout != b.custom_layout
        || a.custom_layout_inputs_differ(b)
        || a.marker != b.marker
        || a.list_style_type != b.list_style_type
        || a.list_style_position != b.list_style_position
        || a.list_style_image != b.list_style_image
        || a.marker_image != b.marker_image
        || a.position != b.position
        || a.z_index != b.z_index
        || a.overlay != b.overlay
        || stacks(a) != stacks(b)
        || may_fade(a) != may_fade(b)
        || (!a.position.positioned() && !stacks(a) && drawn_whole(a) != drawn_whole(b))
        || (a.has_transform() != b.has_transform())
        || (a.effect.is_some() != b.effect.is_some())
        || holds_fixed(a) != holds_fixed(b)
        || a.will_change != b.will_change
        || a.inset != b.inset
        || a.anchoring != b.anchoring
        || a.width != b.width
        || a.height != b.height
        || a.min_width != b.min_width
        || a.min_height != b.min_height
        || a.max_width != b.max_width
        || a.max_height != b.max_height
        || a.aspect_ratio != b.aspect_ratio
        || a.aspect_ratio_auto != b.aspect_ratio_auto
        || a.box_sizing != b.box_sizing
        || a.float != b.float
        || a.clear != b.clear
        || a.contain != b.contain
        || a.container != b.container
        || a.skipping != b.skipping
        || a.cq != b.cq
        || a.measured != b.measured
        || a.overflow_x != b.overflow_x
        || a.text_overflow != b.text_overflow
        || a.line_clamp != b.line_clamp
        || a.overflow_y != b.overflow_y
        || a.scrollbar_width != b.scrollbar_width
        || a.scrollbar_gutter != b.scrollbar_gutter
        || a.field_fits != b.field_fits
        || a.margin != b.margin
        || a.padding != b.padding
        || a.row_gap != b.row_gap
        || a.column_gap != b.column_gap
        || a.flex_direction != b.flex_direction
        || a.flex_wrap != b.flex_wrap
        || a.flex_line_count != b.flex_line_count
        || a.flex_grow != b.flex_grow
        || a.flex_shrink != b.flex_shrink
        || a.flex_basis != b.flex_basis
        || a.order != b.order
        || a.justify_content != b.justify_content
        || a.align_content != b.align_content
        || a.align_items != b.align_items
        || a.align_self != b.align_self
        || a.justify_items != b.justify_items
        || a.justify_self != b.justify_self
        || a.grid_template_columns != b.grid_template_columns
        || a.grid_template_rows != b.grid_template_rows
        || a.grid_template_areas != b.grid_template_areas
        || a.grid_auto_columns != b.grid_auto_columns
        || a.grid_auto_rows != b.grid_auto_rows
        || a.grid_column != b.grid_column
        || a.grid_row != b.grid_row
        || a.grid_auto_flow != b.grid_auto_flow
        || a.border_width != b.border_width
        || a.crisp_edges != b.crisp_edges
        || borders(a) != borders(b)
        || (collapses(a) && a.border_style != b.border_style)
        || a.font_family != b.font_family
        || a.font_size != b.font_size
        || a.font_weight != b.font_weight
        || a.font_style != b.font_style
        || a.line_height != b.line_height
        || a.text_align != b.text_align
        || a.direction != b.direction
        || a.unicode_bidi != b.unicode_bidi
        || a.writing_mode != b.writing_mode
        || a.text_orientation != b.text_orientation
        || a.text_combine != b.text_combine
        || a.white_space != b.white_space
        || a.overflow_wrap != b.overflow_wrap
        || a.word_break != b.word_break
        || a.text_transform != b.text_transform
        || a.font_details != b.font_details
        || a.font_kerning != b.font_kerning
        || a.font_variant_ligatures != b.font_variant_ligatures
        || a.font_variant_caps != b.font_variant_caps
        || a.font_variant_position != b.font_variant_position
        || a.font_variant_east_asian != b.font_variant_east_asian
        || a.font_variant_alternates != b.font_variant_alternates
        || a.font_variant_numeric != b.font_variant_numeric
        || a.text_fit != b.text_fit
        || a.ruby != b.ruby
        || a.table_style != b.table_style
        || (a.visibility == Visibility::Collapse) != (b.visibility == Visibility::Collapse)
        || a.math != b.math
        || a.spacing != b.spacing
        || a.text_box != b.text_box
        || !a.same_columns(b)
        || a.shape != b.shape
        // `currentcolor` in a gradient lines go around is as opaque as it is, and a box they go around as round as its
        // corners.
        || (a.shape.is_some()
            && (a.color.a != b.color.a
                || a.border_radius != b.border_radius
                || a.border_radius_down != b.border_radius_down))
        || a.letter_spacing != b.letter_spacing
        || a.vertical_align != b.vertical_align
        || a.baseline_source != b.baseline_source
        || a.image_orientation != b.image_orientation
        || a.content != b.content
        || a.quotes != b.quotes
        || a.counters != b.counters
        || !Generated::same_inside(a.generated.as_deref(), b.generated.as_deref())
}

/// Whether a change of style is one the page moves something by itself with, so that scroll anchoring isn't to move it back:
/// its "suppression triggers" (<https://drafts.csswg.org/css-scroll-anchoring/#suppression-triggers>).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Unanchors {
    /// It isn't.
    #[default]
    Nothing,
    /// It is where the element is the anchor, or holds it: its insets, margin, padding, sizes or transform changed.
    Held,
    /// It is in every scroll container the element is in: it left the flow, or joined it.
    Around,
}

impl Unanchors {
    /// What a change from `a` to `b` is.
    pub(crate) fn of(a: &ComputedStyle, b: &ComputedStyle) -> Unanchors {
        if a.position.out_of_flow() != b.position.out_of_flow() {
            return Unanchors::Around;
        }
        let held = a.position != b.position
            || a.inset != b.inset
            || a.margin != b.margin
            || a.padding != b.padding
            || (a.width, a.height) != (b.width, b.height)
            || (a.min_width, a.min_height) != (b.min_width, b.min_height)
            || (a.max_width, a.max_height) != (b.max_width, b.max_height)
            || a.transform != b.transform
            || a.individual_transforms != b.individual_transforms;
        if held { Unanchors::Held } else { Unanchors::Nothing }
    }
}
