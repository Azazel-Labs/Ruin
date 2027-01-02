//! What the code editor is made of: VS Code's own language and theme files, read and used as they are.
//!
//! [`Extensions`] reads VS Code's extensions, a [`Highlighter`] says what each piece of a line is, and a [`Theme`] how it
//! looks.
//!
//! ```
//! use ruin::code::{Base, Extensions, Theme};
//!
//! let mut extensions = Extensions::new();
//! extensions.add_grammar(
//!     "ini",
//!     r#"{"scopeName": "source.ini", "patterns": [{"match": "^\\s*\\w+(?=\\s*=)", "name": "keyword.other"}]}"#,
//! )?;
//! let theme = Theme::new(
//!     r##"{"tokenColors": [{"scope": "keyword", "settings": {"foreground": "#569cd6"}}]}"##,
//!     Base::Dark,
//!     |_| None,
//! )?;
//! let mut highlighter = extensions.highlighter("ini").ok_or("no such language")?;
//! let (pieces, _next) = highlighter.line("name = ruin", None);
//! assert_eq!(pieces[0].end, 4);
//! assert_eq!(theme.look(&highlighter, pieces[0].scopes).color, [0x56, 0x9c, 0xd6, 255]);
//! # Ok::<(), String>(())
//! ```

mod editor;
mod extensions;
mod grammar;
#[doc(hidden)]
pub mod json;
mod keys;
pub(crate) mod minimap;
mod pattern;
mod plist;
#[cfg(test)]
mod recorded;
mod snippet;
mod snippets;
mod suggest;
mod theme;

pub use editor::{
    Answers, Ask, BracketPair, Command, Copied, Edit, Editor, Find, Fold, FoldWith, Hover, HoverPart, LineEnd, NotYet,
    Place, Press, Problem, Question, RenamePlace, SelectBy, Selection, Severity, SnippetPlace, SuggestReason,
    Suggested, Suggesting, SuggestionsWanted, Tabs, Target, Text,
};
pub(crate) use editor::{Headings, Message, PAGE};
pub use extensions::{Extensions, Language};
pub use grammar::{Highlighter, Scopes, State, Token};
pub use keys::Keymap;
pub(crate) use keys::{Act, Chord, Context, Found, Scroll};
pub use snippets::NamedSnippet;
pub use suggest::{Suggestion, SuggestionKind};
pub use theme::{Base, Look, Theme};
