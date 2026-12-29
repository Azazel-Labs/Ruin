//! How big a form control is where its style leaves it to the control, and where it sits on a line of text.

use super::*;

impl Replaced {
    /// The width a form control takes where its `width` is `auto`, as in browsers: a text field's 150px, a
    /// textarea's 180px, a slider's 129px, a button's, a file input's or a select's content. Like an `auto` width, it gives way
    /// where it would be stretched: in a column flex container or a grid (`item_stretches_auto_width`).
    /// A checkbox's or radio button's is its style's 13px, which it keeps. A field with `field-sizing: content` is
    /// as wide as its text, or its placeholder (`fits`).
    pub(crate) fn control_width(&self, tree: &Tree, node: NodeId, fits: bool) -> Option<crate::flow::Dimension> {
        let e = tree.element(node)?;
        let tag = Some(e.tag);
        if tag == self.button || tag == self.select {
            Some(crate::flow::Dimension::fit_content())
        } else if tag == self.textarea {
            Some(if fits {
                crate::flow::Dimension::fit_content()
            } else {
                crate::flow::Dimension::length(180.0)
            })
        } else if self.is_input(tree, node) {
            let kind = self
                .type_attr
                .and_then(|a| e.attr(a))
                .map(|t| t.value.as_str())
                .unwrap_or("");
            if kind.eq_ignore_ascii_case("checkbox") || kind.eq_ignore_ascii_case("radio") {
                Some(crate::flow::Dimension::length(13.0))
            } else if kind.eq_ignore_ascii_case("range") {
                Some(crate::flow::Dimension::length(129.0))
            } else if fits || is_button_type(kind) {
                Some(crate::flow::Dimension::fit_content())
            } else {
                Some(crate::flow::Dimension::length(150.0))
            }
        } else {
            None
        }
    }

    /// Whether `node` is a button or a select, whose own width is `fit-content` whatever its attributes.
    pub(crate) fn fits_content(&self, tree: &Tree, node: NodeId) -> bool {
        tree.element(node)
            .is_some_and(|e| Some(e.tag) == self.button || Some(e.tag) == self.select)
    }

    /// Gives a form control whose `width` is `auto` its own ([`Replaced::control_width`]), marked to stretch as an
    /// `auto` one would. Every box of an element, its own or a text leaf of a button's, is styled through it.
    pub(crate) fn control_size(&self, tree: &Tree, node: NodeId, style: &ComputedStyle, t: &mut crate::flow::Style) {
        if self.textarea.is_some() && tree.element(node).is_some_and(|e| Some(e.tag) == self.textarea) {
            t.line_baseline = crate::flow::LineBaseline::MarginBottom;
        }
        if style.field_fits && style.height == Size::TwoRows {
            t.size.height = crate::flow::Dimension::auto();
        } else if style.height == Size::TwoRows
            && let Some(rows) = self.rows.and_then(|a| tree.element(node)?.attr(a))
            && let Some(rows) = rows.value.trim().parse::<u16>().ok().filter(|&r| r > 0)
        {
            // Its lines, whatever `box-sizing` says a height is of.
            let around = match t.box_sizing {
                crate::flow::BoxSizing::ContentBox => 0.0,
                crate::flow::BoxSizing::BorderBox => [t.padding.top, t.padding.bottom, t.border.top, t.border.bottom]
                    .into_iter()
                    .filter_map(|l| match l.expand() {
                        crate::flow::ExpandedLengthPercentage::Length(px) => Some(px),
                        _ => None,
                    })
                    .sum(),
            };
            let lines = f32::from(rows) * style.line_height_px(1.2);
            t.size.height = crate::flow::Dimension::length(lines + around);
        }
        if t.size.width.is_auto()
            && let Some(width) = self.control_width(tree, node, style.field_fits)
        {
            t.size.width = width;
            // A checkbox or radio button keeps its 13px; any other control stretches as an `auto` width would.
            t.item_stretches_auto_width = !self.is_toggle(tree, node);
        }
    }

    /// Says where a form control sits on a line of text, as in browsers: a text field on its text's baseline, with
    /// text or not, and a checkbox, radio button or slider on its bottom border. The rest do as their boxes do: a
    /// button or a select on its label, a textarea on its bottom margin edge ([`Replaced::control_size`]).
    pub(crate) fn control_baseline(
        &self,
        tree: &Tree,
        node: NodeId,
        style: &ComputedStyle,
        engine: &mut TextEngine,
        t: &mut crate::flow::Style,
    ) {
        if !style.display.is_inline_box() || !self.is_input(tree, node) {
            return;
        }
        let kind = self.type_attr.and_then(|a| tree.element(node)?.attr(a));
        let slider = kind.is_some_and(|t| t.value.eq_ignore_ascii_case("range"));
        t.line_baseline = if slider || self.is_toggle(tree, node) {
            crate::flow::LineBaseline::BorderBottom
        } else {
            let font = engine.choose_for(style).font;
            let (ascent, descent, _) = engine.metrics(font);
            crate::flow::LineBaseline::BelowMiddle((ascent - descent) / 2.0 * style.font_size)
        };
    }
}

/// Whether an `input` of this `type` is one a user presses, which is as wide as what it says.
fn is_button_type(kind: &str) -> bool {
    ["submit", "reset", "button", "image", "file", "color"]
        .iter()
        .any(|t| kind.trim().eq_ignore_ascii_case(t))
}
