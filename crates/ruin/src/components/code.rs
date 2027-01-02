//! What a code editor is for, which each front end says the same way.

use crate::code::{Answers, Suggesting};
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
    /// What it suggests and when. With `None` that stays as the editor has it: the words in the text and the language's
    /// snippets, unless [`Editor::set_suggesting`](crate::code::Editor::set_suggesting) said otherwise.
    pub suggesting: Option<&'a Suggesting>,
    /// What the app answers about the text, such as where something is defined. With `None` that stays as the editor has it:
    /// nothing, unless [`Editor::set_answers`](crate::code::Editor::set_answers) said otherwise.
    pub answers: Option<Answers>,
    /// Whether there's a minimap beside the text: all of it, tiny.
    pub minimap: Minimap,
    /// How many of the lines that hold what's on screen can stay at the top, such as its function's first line: 20 at most,
    /// and with 0 none do. `None` is as in VS Code, which has 5.
    pub sticky_lines: Option<u32>,
}

/// Whether a code editor has a minimap.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Minimap {
    #[default]
    Shown,
    Hidden,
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

    /// These options, with what it suggests and when. An app that suggests is told what's wanted by
    /// [`Document::take_suggestions_wanted`].
    pub fn suggesting(self, suggesting: &'a Suggesting) -> CodeOptions<'a> {
        CodeOptions {
            suggesting: Some(suggesting),
            ..self
        }
    }

    /// These options, with what the app answers about the text. It's told what's asked by [`Document::take_code_question`].
    pub fn answers(self, answers: Answers) -> CodeOptions<'a> {
        CodeOptions {
            answers: Some(answers),
            ..self
        }
    }

    /// These options, with a minimap or without.
    pub fn minimap(self, minimap: Minimap) -> CodeOptions<'a> {
        CodeOptions { minimap, ..self }
    }

    /// These options, with this many lines at most that stay at the top.
    pub fn sticky_lines(self, lines: u32) -> CodeOptions<'a> {
        CodeOptions {
            sticky_lines: Some(lines),
            ..self
        }
    }

    /// Has the `code-editor` element `node` go by them, as its `language`, `theme`, `readonly`, `minimap` and
    /// `sticky-scroll` attributes and what its editor suggests and asks.
    pub fn apply(&self, doc: &mut Document, node: NodeId) {
        let named = |name: &'a str| (!name.is_empty()).then_some(name);
        doc.set_attr(node, "language", named(self.language));
        doc.set_attr(node, "theme", named(self.theme));
        doc.set_attr(node, "readonly", self.read_only.then_some(""));
        doc.set_attr(node, "minimap", (self.minimap == Minimap::Hidden).then_some("off"));
        let lines = self.sticky_lines.map(|lines| lines.to_string());
        doc.set_attr(node, "sticky-scroll", lines.as_deref());
        if self.suggesting.is_none() && self.answers.is_none() {
            return;
        }
        let Some(editor) = doc.code_editor_mut(node) else {
            return;
        };
        if let Some(suggesting) = self.suggesting.filter(|&s| editor.suggesting() != s) {
            editor.set_suggesting(suggesting.clone());
        }
        if let Some(answers) = self.answers {
            editor.set_answers(answers);
        }
    }
}
