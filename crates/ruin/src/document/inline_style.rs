//! Changing one CSS property of an element, in its `style` attribute.

use crate::Change;
use crate::document::Document;
use crate::dom::{Diagnostic, NodeId};
#[cfg(feature = "bind")]
use crate::style::{NumberValue, ReadStyle};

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

impl StyleError {
    /// A declaration that Ruin doesn't take, and why.
    pub(crate) fn from_problem(problem: Diagnostic) -> StyleError {
        StyleError::Invalid(match problem.help {
            Some(help) => format!("{}: {help}", problem.message),
            None => problem.message,
        })
    }
}

impl Document {
    /// Sets one CSS property in an element's `style` attribute, or takes it away with `None` or an empty value, and
    /// leaves what else is in there: a bar's `width`, a marker's `translate`, a custom property the page's CSS reads.
    /// `value` is as CSS writes it, `!important` too.
    ///
    /// It wins over what the attribute said of the same before: `margin` takes a `margin-left` with it. A shorthand
    /// stays when only a part of it is taken away.
    ///
    /// ```
    /// use ruin::{Change, Document};
    ///
    /// let mut doc = Document::from_html("hud", r#"<body><div id="health" style="height: 8px"></div></body>"#);
    /// let bar = doc.element_by_id("health").unwrap();
    /// assert_eq!(doc.set_style(bar, "width", Some("40%")), Change::Changed);
    /// assert_eq!(doc.attr(bar, "style"), Some("height: 8px; width: 40%"));
    /// assert!(doc.set_style(bar, "width", Some("40 %")).failed());
    /// ```
    ///
    /// Fails when `node` isn't an element of the page, or `property` and `value` aren't one declaration that Ruin takes: an
    /// unknown property, say. The element stays as it was.
    pub fn set_style(&mut self, node: NodeId, property: &str, value: Option<&str>) -> Change<StyleError> {
        if self.tree.get(node).is_none() {
            return Change::Failed(StyleError::StaleNode);
        }
        if self.tree.element(node).is_none() {
            return Change::Failed(StyleError::NotAnElement);
        }
        let style = self.attr(node, "style").unwrap_or_default();
        match crate::style::with_declaration(style, property, value) {
            Ok(None) => Change::Unchanged,
            Ok(Some(style)) => {
                let style = Some(style.as_str()).filter(|s| !s.is_empty());
                Change::when(self.set_attr(node, "style", style).changed())
            }
            Err(problem) => Change::Failed(StyleError::from_problem(problem)),
        }
    }

    /// [`Document::set_style`] with numbers for `value`'s places. The first time is as if its text were set. After that,
    /// for as long as nothing else changes the attribute, the numbers go to the style as they are: the attribute says
    /// them, and isn't read.
    #[cfg(feature = "bind")]
    pub(crate) fn set_style_numbers(
        &mut self,
        node: NodeId,
        value: &NumberValue,
        numbers: &[f32],
    ) -> Result<bool, StyleError> {
        let mut read = ReadStyle::default();
        if let Some((frame, _)) = &mut self.current
            && let Some(kept) = frame.styles.read_styles.get_mut(&node)
        {
            read = std::mem::take(kept);
            if self.attr(node, "style") == Some(read.text())
                && let Some(changed) = read.set(value, numbers, &mut Vec::new())
            {
                if changed {
                    self.set_attr(node, "style", Some(read.text()));
                }
                self.keep_read_style(node, read);
                return Ok(changed);
            }
        }
        let mut text = String::new();
        value.write(numbers, &mut text);
        let changed = self.set_style(node, value.property(), Some(&text)).result();
        if changed.is_ok()
            && let Some(e) = self.tree.element(node)
            && let Some(a) = self.atoms.get("style").and_then(|style| e.attr(style))
        {
            let source = self.tree.node(node).source.unwrap_or(self.page);
            if let Some(read) = ReadStyle::read(&a.value, source, a.value_span.start, value, read) {
                self.keep_read_style(node, read);
            }
        }
        changed
    }

    #[cfg(feature = "bind")]
    fn keep_read_style(&mut self, node: NodeId, read: ReadStyle) {
        let Some((frame, _)) = &mut self.current else { return };
        let kept = &mut frame.styles.read_styles;
        // Before it grows, those of elements that are gone make room.
        if kept.len() == kept.capacity() {
            kept.retain(|n, _| self.tree.get(*n).is_some());
        }
        kept.insert(node, read);
    }
}
