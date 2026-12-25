//! How highlighted text is drawn: `::selection`, `::highlight()`, `::target-text`, `::spelling-error` and
//! `::grammar-error`. Each inherits from its element's parent's highlight of the same kind, not from the element, so
//! `::selection` on an element is of all the text in it.

use super::{ComputedStyle, Decorations};
use crate::dom::Atom;
use crate::style::selector::PseudoElement;
use crate::style::values::{Color, Shadow};
use std::sync::Arc;

/// What one kind of highlight draws its text with.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HighlightStyle {
    /// The text's color; `None` where no rule sets it, for the text's own.
    pub color: Option<Color>,
    /// What's drawn behind it; `None` where no rule sets it.
    pub background: Option<Color>,
    /// The lines it adds to the text's own; `None` where no rule sets them.
    pub lines: Option<Decorations>,
    /// The shadows it adds under the text, their lengths in pixels.
    pub shadow: Arc<[Shadow]>,
}

impl HighlightStyle {
    /// Whether it sets either of the colors, and so takes the place of a selection's own.
    pub fn sets_colors(&self) -> bool {
        self.color.is_some() || self.background.is_some()
    }
}

/// An element's highlight styles, each `None` where no rule for it matched the element or one it's in.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Highlights {
    pub selection: Option<HighlightStyle>,
    pub target_text: Option<HighlightStyle>,
    pub spelling_error: Option<HighlightStyle>,
    pub grammar_error: Option<HighlightStyle>,
    /// Those of `::highlight(name)`, in order of name.
    pub named: Vec<(Atom, HighlightStyle)>,
}

impl Highlights {
    /// The style of `kind`.
    pub fn of(&self, kind: PseudoElement) -> Option<&HighlightStyle> {
        match kind {
            PseudoElement::Selection => self.selection.as_ref(),
            PseudoElement::TargetText => self.target_text.as_ref(),
            PseudoElement::SpellingError => self.spelling_error.as_ref(),
            PseudoElement::GrammarError => self.grammar_error.as_ref(),
            PseudoElement::Highlight(name) => {
                let at = self.named.binary_search_by_key(&name, |n| n.0).ok()?;
                Some(&self.named[at].1)
            }
            _ => None,
        }
    }

    /// Sets the style of `kind`.
    pub(crate) fn set(&mut self, kind: PseudoElement, style: HighlightStyle) {
        match kind {
            PseudoElement::Selection => self.selection = Some(style),
            PseudoElement::TargetText => self.target_text = Some(style),
            PseudoElement::SpellingError => self.spelling_error = Some(style),
            PseudoElement::GrammarError => self.grammar_error = Some(style),
            PseudoElement::Highlight(name) => match self.named.binary_search_by_key(&name, |n| n.0) {
                Ok(at) => self.named[at].1 = style,
                Err(at) => self.named.insert(at, (name, style)),
            },
            _ => {}
        }
    }
}

impl ComputedStyle {
    /// Its text's highlight of `kind`; `None` when no rule styles it.
    pub fn highlight(&self, kind: PseudoElement) -> Option<&HighlightStyle> {
        self.decor().highlights.as_deref()?.of(kind)
    }
}
