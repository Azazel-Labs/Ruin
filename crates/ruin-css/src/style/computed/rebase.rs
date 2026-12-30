//! Moving a pseudo-element's style from the element whose rules made it to one deeper, which its text is in.

use super::ComputedStyle;

/// Every inherited property's field, as [`ComputedStyle::inherit`] has them.
macro_rules! inherited {
    ($each:ident) => {
        $each!(
            color,
            text_fill_color,
            text_stroke_color,
            text_stroke_width,
            font_family,
            measured,
            font_size,
            font_weight,
            font_style,
            line_height,
            text_align,
            direction,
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
            letter_spacing,
            decorations,
            text_decor,
            image_rendering,
            crisp_edges,
            image_orientation,
            visibility,
            cursor,
            pointer_events,
            user_select,
            window_drag,
            ruby,
            table_style,
            math,
            spacing,
            text_box,
            scrollbar_color,
            color_adjust,
            svg,
            custom,
            quotes,
            list_style_type,
            list_style_position,
            list_style_image,
            cq,
            multicol
        )
    };
}

impl ComputedStyle {
    /// This style, of a child of an element styled `from`, as a child of one styled `to` has it: what it inherited
    /// it inherits from there, and what its rules set stays. (A value set to just what `from` has counts as
    /// inherited, and lengths in `em` stay as they were measured.)
    pub fn rebased(&self, from: &ComputedStyle, to: &ComputedStyle) -> ComputedStyle {
        let (from, to) = (ComputedStyle::inherit(from), ComputedStyle::inherit(to));
        let mut s = self.clone();
        macro_rules! each {
            ($($field:ident),*) => {
                $(if s.$field == from.$field {
                    s.$field = to.$field;
                })*
            };
        }
        inherited!(each);
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::values::Color;

    /// Nothing set is as inheriting from the other element, and what's set stays.
    #[test]
    fn a_rebased_style_inherits_from_the_other_element() {
        let from = ComputedStyle::initial();
        let mut to = ComputedStyle::initial();
        (to.color, to.font_size, to.font_weight) = (Color::from_hex(0x12_34_56), 30.0, 700);
        (to.letter_spacing, to.opacity) = (2.0, 0.5);
        assert_eq!(
            ComputedStyle::inherit(&from).rebased(&from, &to),
            ComputedStyle::inherit(&to)
        );
        let mut own = ComputedStyle::inherit(&from);
        (own.font_size, own.opacity) = (40.0, 0.25);
        let s = own.rebased(&from, &to);
        assert_eq!((s.color, s.font_size, s.opacity), (to.color, 40.0, 0.25));
    }
}
