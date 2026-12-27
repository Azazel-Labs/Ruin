//! Changing one CSS property of an element, in its `style` attribute.

use crate::document::Document;
use crate::dom::NodeId;

/// Why [`Document::set_style`] left an element as it was.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StyleError {
    /// The node is no longer in this document.
    StaleNode,
    /// A text node or the document's root has no style.
    NotAnElement,
    /// The property and its value aren't a declaration Ruin takes, with what's wrong and often how to fix it.
    Invalid(String),
}

impl std::fmt::Display for StyleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::StaleNode => "the node is no longer in the document",
            Self::NotAnElement => "only elements have a style",
            Self::Invalid(why) => why,
        })
    }
}

impl std::error::Error for StyleError {}

impl Document {
    /// Sets one CSS property in an element's `style` attribute, or takes it away with `None` or an empty value, and
    /// leaves what else is in there: a bar's `width`, a marker's `translate`, a custom property the page's CSS reads.
    /// `value` is as CSS writes it, `!important` too. Returns whether that changed the element.
    ///
    /// It wins over what the attribute said of the same before: `margin` takes a `margin-left` with it. A shorthand
    /// stays when only a part of it is taken away.
    ///
    /// ```
    /// use ruin::Document;
    ///
    /// let mut doc = Document::from_html("hud", r#"<body><div id="health" style="height: 8px"></div></body>"#);
    /// let bar = doc.element_by_id("health").unwrap();
    /// assert_eq!(doc.set_style(bar, "width", Some("40%")), Ok(true));
    /// assert_eq!(doc.attr(bar, "style"), Some("height: 8px; width: 40%"));
    /// assert!(doc.set_style(bar, "width", Some("40 %")).is_err());
    /// ```
    ///
    /// # Errors
    ///
    /// When `node` isn't an element of the page, or `property` and `value` aren't one declaration that Ruin takes: an
    /// unknown property, say. The element stays as it was.
    pub fn set_style(&mut self, node: NodeId, property: &str, value: Option<&str>) -> Result<bool, StyleError> {
        if self.tree.get(node).is_none() {
            return Err(StyleError::StaleNode);
        }
        if self.tree.element(node).is_none() {
            return Err(StyleError::NotAnElement);
        }
        let style = self.attr(node, "style").unwrap_or_default();
        match crate::style::with_declaration(style, property, value) {
            Ok(None) => Ok(false),
            Ok(Some(style)) => Ok(self.set_attr(node, "style", Some(style.as_str()).filter(|s| !s.is_empty()))),
            Err(problem) => Err(StyleError::Invalid(match problem.help {
                Some(help) => format!("{}: {help}", problem.message),
                None => problem.message,
            })),
        }
    }
}
