//! List marker types and placement, shared by cascade, generated content and layout.
pub(crate) mod hints;
use crate::style::{
    computed::{Content, ContentPart},
    counters::{Reference, Style},
};
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Type {
    Counter(Style),
    String(Arc<str>),
}
impl Default for Type {
    fn default() -> Self {
        Self::Counter(Style::Disc)
    }
}
impl Type {
    pub(crate) fn is_mark(&self) -> bool {
        matches!(self, Self::Counter(style) if style.is_mark())
    }
    pub fn content(&self) -> Content {
        match self {
            Self::String(s) => Content::Parts(Arc::from([ContentPart::Text(s.clone())])),
            Self::Counter(Style::None) => Content::None,
            Self::Counter(style) => Content::Parts(Arc::from([
                ContentPart::Text(style.prefix().into()),
                ContentPart::Counter(Reference {
                    name: "list-item".into(),
                    separator: None,
                    style: style.clone(),
                }),
                ContentPart::Text(style.suffix().into()),
            ])),
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Position {
    #[default]
    Outside,
    Inside,
}

/// Keep inherited text styling and its declaration boundaries when making a marker box.
/// Animation metadata applies to markers even though arbitrary box properties do not.
pub(crate) fn marker_style(source: crate::style::ComputedStyle) -> crate::style::ComputedStyle {
    let mut marker = crate::style::ComputedStyle::inherit(&source);
    marker.color_set = source.color_set;
    marker.text_fill_set = source.text_fill_set;
    marker.text_stroke_set = source.text_stroke_set;
    marker.text_stroke_width_set = source.text_stroke_width_set;
    marker.text_shadow_set = source.text_shadow_set;
    marker.unicode_bidi = source.unicode_bidi;
    marker.animations = source.animations;
    marker.transitions = source.transitions;
    marker.animation_origin = source.animation_origin;
    marker.important = source.important;
    marker
}

#[cfg(test)]
mod tests;
