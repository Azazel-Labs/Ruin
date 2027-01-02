//! What a code editor is for, which each front end says the same way.

use crate::document::{Document, NodeId};

/// What a code editor edits and how it looks: `CodeOptions::new("rust").theme("Default Dark Modern")`.
///
/// The names are those of the VS Code extensions that the page was given ([`Document::set_code_extensions`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CodeOptions<'a> {
    /// The language's id, such as `rust`. Empty for plain text.
    pub language: &'a str,
    /// The theme's name. Empty for colors that go with the page.
    pub theme: &'a str,
    /// The text can be read, selected and copied, but not changed.
    pub read_only: bool,
}

impl<'a> CodeOptions<'a> {
    /// An editor of `language`, or of plain text when it's empty.
    pub fn new(language: &'a str) -> CodeOptions<'a> {
        CodeOptions {
            language,
            ..CodeOptions::default()
        }
    }

    /// These options, with a theme.
    pub fn theme(self, theme: &'a str) -> CodeOptions<'a> {
        CodeOptions { theme, ..self }
    }

    /// These options, for a text that can be changed or not.
    pub fn read_only(self, read_only: bool) -> CodeOptions<'a> {
        CodeOptions { read_only, ..self }
    }

    /// Has the `code-editor` element `node` go by them, as its `language`, `theme` and `readonly` attributes.
    pub fn apply(&self, doc: &mut Document, node: NodeId) {
        let named = |name: &'a str| (!name.is_empty()).then_some(name);
        doc.set_attr(node, "language", named(self.language));
        doc.set_attr(node, "theme", named(self.theme));
        doc.set_attr(node, "readonly", self.read_only.then_some(""));
    }
}
