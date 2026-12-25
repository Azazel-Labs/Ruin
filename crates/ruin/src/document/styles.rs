//! Elements' own declarations as values, beside the `style` attribute's text.

use crate::document::Document;
use crate::dom::NodeId;
use crate::style::{Feature, InlineStyle};

impl Document {
    /// Gives an element declarations of its own, or takes them away: a [`InlineStyle`] that `ruin::style!` compiled,
    /// or that Rust made. Returns whether it changed what the element declares; a block that declares the same as
    /// the last does nothing, so an app can set one every frame.
    ///
    /// They're declared as a `style` attribute's are, after every rule of the page's sheets. An element that has
    /// both takes the attribute's where they set the same property. No selector sees them, and there's one block
    /// at a time: what several things turn on and off is a class.
    ///
    /// ```
    /// # #[cfg(feature = "components")] {
    /// use ruin::style::{InlineStyle, props::Decl, values::{Length, Size}};
    ///
    /// let mut doc = ruin::Document::from_html("app", "<div id=bar></div>");
    /// let bar = doc.element_by_id("bar").unwrap();
    /// doc.set_style(bar, ruin::style! { height: 4px; background: #ff8a3d; width: 50% });
    /// // A value that changes as the app runs, with no text to write or read.
    /// doc.set_style(bar, InlineStyle::of([Decl::Width(Size::Length(Length::Percent(62.5)))]));
    /// doc.set_style(bar, None);
    /// # }
    /// ```
    pub fn set_style(&mut self, node: NodeId, style: impl Into<Option<InlineStyle>>) -> bool {
        if !self.tree.set_inline_style(node, style.into()) {
            return false;
        }
        // As a changed `style` attribute restyles it, though no selector reads this.
        let style = self.atoms.intern("style");
        self.restyle_from(node, &[Feature::Attr(style)]);
        true
    }

    /// The declarations [`Document::set_style`] gave an element.
    pub fn inline_style(&self, node: NodeId) -> Option<&InlineStyle> {
        self.tree.inline_style(node)
    }
}
