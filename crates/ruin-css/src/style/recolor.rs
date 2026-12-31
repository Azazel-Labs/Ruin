//! Telling a restyle that changes only colors from one that changes more.

use crate::style::computed::ComputedStyle;

/// Whether `a` and `b` differ in nothing but their colors: `color`, `background-color`, the border colors,
/// `outline-color`, whether it sets its color (which says only whose color transition its text follows) and
/// custom properties (which paint reads only through effects). Paint can then rewrite a box's colors in place.
/// Every field is named here, so a new one has to be sorted into one group or the other.
pub fn only_colors_differ(a: &ComputedStyle, b: &ComputedStyle) -> bool {
    let ComputedStyle {
        display,
        position,
        z_index,
        inset,
        width,
        height,
        min_width,
        min_height,
        max_width,
        max_height,
        aspect_ratio,
        aspect_ratio_auto,
        box_sizing,
        float,
        clear,
        contain,
        container,
        cq,
        measured,
        overflow_x,
        overflow_y,
        text_overflow,
        line_clamp,
        margin,
        padding,
        row_gap,
        column_gap,
        flex_direction,
        flex_wrap,
        flex_line_count,
        flex_grow,
        flex_shrink,
        flex_basis,
        order,
        justify_content,
        align_content,
        align_items,
        align_self,
        justify_items,
        justify_self,
        grid_template_columns,
        grid_template_rows,
        grid_template_areas,
        grid_auto_columns,
        grid_auto_rows,
        grid_column,
        grid_row,
        grid_auto_flow,
        background_color: _,
        background_image,
        background_position,
        background_size,
        background_repeat,
        background_layers,
        border_width,
        border_style,
        border_color: _,
        border_radius,
        border_radius_down,
        corner_shape,
        box_shadow,
        outline_width,
        outline_style,
        outline_color: _,
        outline_offset,
        opacity,
        isolation,
        mix_blend_mode,
        filter,
        backdrop_filter,
        effect,
        custom_layout,
        host_look,
        // The app's to read: nothing of the page is painted by it.
        host_bend: _,
        transform,
        individual_transforms,
        motion,
        anchoring,
        view_transition,
        scroll_snap,
        skipping,
        timelines,
        multicol,
        shape,
        transform_origin,
        perspective,
        perspective_origin,
        backface_visibility,
        transform_style,
        clip_path,
        mask_image,
        mask_type,
        mask_layers,
        border_image,
        transitions,
        animations,
        animation_origin,
        important,
        color: _,
        color_set: _,
        text_fill_color: _,
        text_fill_set: _,
        text_stroke_color: _,
        text_stroke_set: _,
        text_stroke_width,
        text_stroke_width_set,
        font_family,
        font_size,
        own: _,
        font_weight,
        font_style,
        line_height,
        text_align,
        direction,
        unicode_bidi,
        writing_mode,
        text_orientation,
        text_combine,
        white_space,
        overflow_wrap,
        word_break,
        text_transform,
        font_details,
        font_kerning,
        font_variant_ligatures,
        font_variant_caps,
        font_variant_position,
        font_variant_east_asian,
        font_variant_alternates,
        font_variant_numeric,
        text_fit,
        text_shadow,
        text_shadow_set,
        letter_spacing,
        vertical_align,
        text_decoration_line,
        text_decoration_color,
        text_decoration_style,
        text_decoration_thickness,
        decorations,
        text_decor,
        object_fit,
        object_position,
        image_rendering,
        crisp_edges,
        image_orientation,
        image_tint,
        visibility,
        cursor,
        pointer_events,
        navigation,
        navigation_inherit,
        user_select,
        window_drag,
        will_change,
        scrollbar_gutter,
        field_fits,
        ruby,
        table_style,
        math,
        spacing,
        text_box,
        touch_action,
        spatial,
        scrollbar_width,
        overlay,
        overscroll,
        scrollbar_color,
        color_adjust: _,
        svg,
        svg_geometry,
        custom: _,
        custom_base: _,
        content,
        list_style_type,
        list_style_position,
        list_style_image,
        marker_image,
        marker,
        quotes,
        counters,
        generated,
    } = a;
    *display == b.display
        && *position == b.position
        && *z_index == b.z_index
        && *inset == b.inset
        && *width == b.width
        && *height == b.height
        && *min_width == b.min_width
        && *min_height == b.min_height
        && *max_width == b.max_width
        && *max_height == b.max_height
        && *aspect_ratio == b.aspect_ratio
        && *aspect_ratio_auto == b.aspect_ratio_auto
        && *box_sizing == b.box_sizing
        && *float == b.float
        && *clear == b.clear
        && *contain == b.contain
        && *container == b.container
        && *cq == b.cq
        && *measured == b.measured
        && *overflow_x == b.overflow_x
        && *overflow_y == b.overflow_y
        && *text_overflow == b.text_overflow
        && *line_clamp == b.line_clamp
        && *margin == b.margin
        && *padding == b.padding
        && *row_gap == b.row_gap
        && *column_gap == b.column_gap
        && *flex_direction == b.flex_direction
        && *flex_wrap == b.flex_wrap
        && *flex_line_count == b.flex_line_count
        && *flex_grow == b.flex_grow
        && *flex_shrink == b.flex_shrink
        && *flex_basis == b.flex_basis
        && *order == b.order
        && *justify_content == b.justify_content
        && *align_content == b.align_content
        && *align_items == b.align_items
        && *align_self == b.align_self
        && *justify_items == b.justify_items
        && *justify_self == b.justify_self
        && *grid_template_columns == b.grid_template_columns
        && *grid_template_rows == b.grid_template_rows
        && *grid_template_areas == b.grid_template_areas
        && *grid_auto_columns == b.grid_auto_columns
        && *grid_auto_rows == b.grid_auto_rows
        && *grid_column == b.grid_column
        && *grid_row == b.grid_row
        && *grid_auto_flow == b.grid_auto_flow
        && *background_image == b.background_image
        && *background_position == b.background_position
        && *background_size == b.background_size
        && *background_repeat == b.background_repeat
        && *background_layers == b.background_layers
        && *border_width == b.border_width
        && *border_style == b.border_style
        && *border_radius == b.border_radius
        && *border_radius_down == b.border_radius_down
        && *corner_shape == b.corner_shape
        && *box_shadow == b.box_shadow
        && *outline_width == b.outline_width
        && *outline_style == b.outline_style
        && *outline_offset == b.outline_offset
        && *opacity == b.opacity
        && *isolation == b.isolation
        && *mix_blend_mode == b.mix_blend_mode
        && *filter == b.filter
        && *backdrop_filter == b.backdrop_filter
        && *effect == b.effect
        && *custom_layout == b.custom_layout
        && *host_look == b.host_look
        && *transform == b.transform
        && *individual_transforms == b.individual_transforms
        && *motion == b.motion
        && *anchoring == b.anchoring
        && *view_transition == b.view_transition
        && *scroll_snap == b.scroll_snap
        && *skipping == b.skipping
        && *timelines == b.timelines
        && *multicol == b.multicol
        && *shape == b.shape
        && (shape.is_none() || a.color.a == b.color.a)
        && *transform_origin == b.transform_origin
        && *perspective == b.perspective
        && *perspective_origin == b.perspective_origin
        && *backface_visibility == b.backface_visibility
        && *transform_style == b.transform_style
        && *clip_path == b.clip_path
        && *mask_image == b.mask_image
        && *mask_type == b.mask_type
        && *mask_layers == b.mask_layers
        && *border_image == b.border_image
        && *transitions == b.transitions
        && *animations == b.animations
        && *animation_origin == b.animation_origin
        && *important == b.important
        && *text_stroke_width == b.text_stroke_width
        && *text_stroke_width_set == b.text_stroke_width_set
        && *font_family == b.font_family
        && *font_size == b.font_size
        && *font_weight == b.font_weight
        && *font_style == b.font_style
        && *line_height == b.line_height
        && *text_align == b.text_align
        && *direction == b.direction
        && *unicode_bidi == b.unicode_bidi
        && *writing_mode == b.writing_mode
        && *text_orientation == b.text_orientation
        && *text_combine == b.text_combine
        && *white_space == b.white_space
        && *overflow_wrap == b.overflow_wrap
        && *word_break == b.word_break
        && *text_transform == b.text_transform
        && *font_details == b.font_details
        && *font_kerning == b.font_kerning
        && *font_variant_ligatures == b.font_variant_ligatures
        && *font_variant_caps == b.font_variant_caps
        && *font_variant_position == b.font_variant_position
        && *font_variant_east_asian == b.font_variant_east_asian
        && *font_variant_alternates == b.font_variant_alternates
        && *font_variant_numeric == b.font_variant_numeric
        && *text_fit == b.text_fit
        && *text_shadow == b.text_shadow
        && *text_shadow_set == b.text_shadow_set
        && *letter_spacing == b.letter_spacing
        && *vertical_align == b.vertical_align
        && *text_decoration_line == b.text_decoration_line
        && *text_decoration_color == b.text_decoration_color
        && *text_decoration_style == b.text_decoration_style
        && *text_decoration_thickness == b.text_decoration_thickness
        && *text_decor == b.text_decor
        && *decorations == b.decorations
        && *object_fit == b.object_fit
        && *object_position == b.object_position
        && *image_rendering == b.image_rendering
        && *crisp_edges == b.crisp_edges
        && *image_orientation == b.image_orientation
        && *image_tint == b.image_tint
        && *visibility == b.visibility
        && *cursor == b.cursor
        && *pointer_events == b.pointer_events
        && *navigation == b.navigation
        && *navigation_inherit == b.navigation_inherit
        && *user_select == b.user_select
        && *window_drag == b.window_drag
        && *will_change == b.will_change
        && *scrollbar_gutter == b.scrollbar_gutter
        && *field_fits == b.field_fits
        && *ruby == b.ruby
        && *table_style == b.table_style
        && *math == b.math
        && *spacing == b.spacing
        && *text_box == b.text_box
        && *touch_action == b.touch_action
        && *spatial == b.spatial
        && *scrollbar_width == b.scrollbar_width
        && *overlay == b.overlay
        && *overscroll == b.overscroll
        && *scrollbar_color == b.scrollbar_color
        && *svg == b.svg
        && *svg_geometry == b.svg_geometry
        && *content == b.content
        && *list_style_type == b.list_style_type
        && *list_style_position == b.list_style_position
        && *list_style_image == b.list_style_image
        && *marker_image == b.marker_image
        && *marker == b.marker
        && *quotes == b.quotes
        && *counters == b.counters
        && *generated == b.generated
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::values::{Color, ColorValue, Length};
    use std::sync::Arc;

    #[test]
    fn only_colors_and_custom_properties_may_differ() {
        let a = ComputedStyle::initial();
        let mut b = a.clone();
        b.color = Color::WHITE;
        b.background_color = ColorValue::Color(Color::BLACK);
        b.border_color = [ColorValue::Color(Color::WHITE); 4];
        b.outline_color = ColorValue::Color(Color::BLACK);
        b.custom = Arc::from([(Arc::from("--panel"), Arc::from("#123"))]);
        assert!(only_colors_differ(&a, &b));
        let mut c = b.clone();
        c.opacity = 0.5;
        assert!(!only_colors_differ(&a, &c), "opacity is more than a color");
        let mut c = b.clone();
        c.outline_width = Length::Px(5.0);
        assert!(!only_colors_differ(&a, &c));
        let mut c = b;
        c.color_set = !a.color_set;
        assert!(only_colors_differ(&a, &c), "a color set or inherited is still a color");
        c.font_size = 40.0;
        assert!(!only_colors_differ(&a, &c));
    }
}
