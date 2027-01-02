//! What an editor offers as someone types.

mod list;
mod score;

use std::ops::Range;

pub(super) use list::{Asked, Item, List, More, Source, sort, units};

use super::{Command, Edit, Place};

/// What something that's offered is, which its icon says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SuggestionKind {
    Method,
    Function,
    Constructor,
    Field,
    Variable,
    Class,
    Struct,
    Interface,
    Module,
    #[default]
    Property,
    Event,
    Operator,
    Unit,
    Value,
    Constant,
    Enum,
    EnumMember,
    Keyword,
    Text,
    Color,
    File,
    Reference,
    Folder,
    TypeParameter,
    Snippet,
}

/// Something to put in the text for someone who's typing, as VS Code's `CompletionItem`.
///
/// ```
/// use ruin::code::{Suggestion, SuggestionKind};
///
/// let print = Suggestion {
///     detail: "fn print(text: &str)".into(),
///     text: Some("print(${1:text})$0".into()),
///     is_snippet: true,
///     ..Suggestion::new("print", SuggestionKind::Function)
/// };
/// # let _ = print;
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Suggestion {
    /// A number of the app's own for it, which [`Ask::Suggestion`](super::Ask::Suggestion) has. The editor doesn't look at it.
    pub id: u64,
    /// What the list shows, and what's put in when there's no [`text`](Self::text). One without a label isn't offered.
    pub label: String,
    /// What's right after the label in the list and isn't looked at, such as a function's parameters.
    pub label_detail: String,
    /// What's at the other end of the list's row, such as the file it's from.
    pub description: String,
    pub kind: SuggestionKind,
    /// A line about it, such as its type.
    pub detail: String,
    /// More about it, as plain text or as [Markdown](Self::documentation_is_markdown).
    pub documentation: String,
    /// The documentation is written in Markdown, as language servers' is.
    pub documentation_is_markdown: bool,
    /// What's put in, when that isn't the label.
    pub text: Option<String>,
    /// The text is a snippet, as in VS Code's files: `$1` is a place to go to with Tab.
    pub is_snippet: bool,
    /// The text's lines are put in as they are, and not indented as the line they're put in.
    pub keeps_indentation: bool,
    /// What it's sorted by when it fits what's typed as well as others do, when that isn't the label.
    pub sort: Option<String>,
    /// What's compared with what's typed, when that isn't the label.
    pub filter: Option<String>,
    /// What's replaced, which is on the cursor's line and has the cursor in it or at its edge, or the suggestion isn't
    /// offered. With none, it's the word before the cursor.
    pub range: Option<Range<Place>>,
    /// What Shift and Enter replaces, which begins where `range` does. With none, it's `range` or the whole word.
    pub wide_range: Option<Range<Place>>,
    /// Typing one of these takes it, and then types the character.
    pub commit_characters: String,
    /// What else changes in the text, such as a line at its top that brings a name in.
    pub edits: Vec<Edit>,
    /// It's the one that's chosen first of those that fit best.
    pub preselect: bool,
    /// It's crossed out.
    pub deprecated: bool,
    /// What's done once it's in the text.
    pub then: Option<Command>,
}

impl Suggestion {
    pub fn new(label: impl Into<String>, kind: SuggestionKind) -> Suggestion {
        Suggestion {
            label: label.into(),
            kind,
            ..Suggestion::default()
        }
    }
}
