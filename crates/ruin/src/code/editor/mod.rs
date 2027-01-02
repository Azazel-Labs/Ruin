//! The code editor without its looks: a text with cursors in it, and what keys do to it, as in VS Code.
//!
//! What it does follows VS Code's own editor closely, whose license is in this folder's LICENSE.

mod ask;
mod been;
mod brackets;
mod cases;
mod change;
mod collate;
mod colors;
mod command;
mod comments;
mod compose;
mod cursor;
mod delete;
mod find;
mod folding;
mod folds;
mod go;
mod headings;
mod indent;
mod lines;
mod matches;
mod motion;
mod operation;
mod own_words;
mod pairs;
mod paste;
mod problems;
mod rename;
mod reorder;
mod replacement;
mod rules;
mod search;
mod smart;
mod snippets;
mod suggest;
mod text;
mod typing;
mod variables;
mod words;

use std::sync::{Arc, OnceLock};

use ruin_css::{Change, SetError};

use super::{Extensions, Highlighter, Token};
use crate::history::History;
use ask::Asking;
pub use ask::{Answers, Ask, Hover, HoverPart, Question, Target};
use been::Been;
use colors::Colors;
pub use command::{Command, Press};
use compose::Composing;
use cursor::Cursor;
pub use cursor::SelectBy;
pub use find::Find;
use find::Finder;
pub use folding::{Fold, FoldWith};
use folds::Folds;
use go::Going;
pub(crate) use headings::Headings;
use matches::Finding;
use motion::Columns;
pub use motion::Tabs;
use operation::{After, Closed, Doing, Step};
pub use pairs::{BracketPair, NotYet};
pub use paste::Copied;
use problems::Problems;
pub use problems::{Problem, Severity};
pub use rename::RenamePlace;
pub(crate) use rename::Renaming;
pub(super) use rules::Rules;
use smart::Grown;
use snippets::Session;
pub use snippets::SnippetPlace;
use suggest::Suggestions;
pub(crate) use suggest::{Message, PAGE};
pub use suggest::{SuggestReason, Suggested, Suggesting, SuggestionsWanted};
use text::plain;
pub use text::{Edit, LineEnd, Place, Selection, Text};
use variables::Variables;

/// How many steps can be undone.
const STEPS: usize = 1000;

/// A text being edited: its cursors, its language, and what can be undone.
///
/// It draws nothing and knows no keys. Give it what's typed with [`type_text`](Self::type_text), and what other keys do
/// with [`run`](Self::run).
///
/// ```
/// use ruin::code::{Editor, Extensions, Place, Selection};
///
/// let mut extensions = Extensions::new();
/// extensions.add_grammar("c", r#"{"scopeName": "source.c", "patterns": []}"#)?;
/// extensions.add_rules("c", r#"{"brackets": [["{", "}"]], "autoClosingPairs": [["{", "}"]]}"#)?;
/// let mut editor = Editor::new("if (ready) ");
/// editor.set_language(&extensions, "c");
/// editor.set_selections([Selection::at(Place::new(0, 11))]);
/// editor.type_text("{\ngo();");
/// assert_eq!(editor.text().to_string(), "if (ready) {\n    go();\n}");
/// # Ok::<(), String>(())
/// ```
pub struct Editor {
    text: Text,
    /// The first is the main one. There's always one.
    cursors: Vec<Cursor>,
    /// The one added last.
    last: usize,
    history: History<Step>,
    language: Option<String>,
    rules: Arc<Rules>,
    colors: Colors,
    tabs: Tabs,
    /// How many lines a page is.
    page: usize,
    closed: Vec<Closed>,
    /// What was done last.
    doing: Doing,
    /// What's done next is undone by itself.
    apart: bool,
    /// The box that's being selected.
    columns: Option<Columns>,
    /// The text whose other places are being selected.
    finding: Option<Finding>,
    finder: Finder,
    folds: Folds,
    /// Lines that have only the indentation that the last edit put there.
    blank: Vec<usize>,
    composing: Option<Composing>,
    version: u64,
    /// How many texts were opened with `set_text`.
    opened: u64,
    /// Which text this is of those that were: undoing goes back to an earlier one.
    state: u64,
    snippet: Option<Session>,
    problems: Problems,
    asking: Asking,
    going: Going,
    renaming: Option<Renaming>,
    been: Been,
    grown: Option<Grown>,
    suggest: Suggestions,
    variables: Variables,
    /// The text as one string, once something asked for it. An edit takes it away.
    whole: OnceLock<String>,
}

impl Default for Editor {
    fn default() -> Editor {
        Editor::new("")
    }
}

impl Editor {
    /// An editor with a text in it, and its cursor at the start.
    pub fn new(text: &str) -> Editor {
        let text = Text::new(text);
        let mut colors = Colors::default();
        colors.set_language(None, Arc::default(), text.line_count());
        let mut folds = Folds::default();
        folds.start_over(&text, Tabs::default().width, &Default::default());
        Editor {
            text,
            cursors: vec![Cursor::new(Selection::default())],
            last: 0,
            history: History::new(STEPS),
            language: None,
            rules: Arc::default(),
            colors,
            tabs: Tabs::default(),
            page: 20,
            closed: Vec::new(),
            doing: Doing::Other,
            apart: false,
            columns: None,
            finding: None,
            finder: Finder::default(),
            folds,
            blank: Vec::new(),
            composing: None,
            version: 0,
            opened: 0,
            state: 0,
            snippet: None,
            problems: Problems::default(),
            asking: Asking::default(),
            going: Going::default(),
            renaming: None,
            been: Been::default(),
            grown: None,
            suggest: Suggestions::default(),
            variables: Variables::default(),
            whole: OnceLock::new(),
        }
    }

    pub fn text(&self) -> &Text {
        &self.text
    }

    /// Has another text in it, as a newly opened file: nothing of the old one can be undone.
    pub fn set_text(&mut self, text: &str) -> Change {
        if self.text.reads_as(text) {
            return Change::Unchanged;
        }
        let text = Text::new(text);
        let lines = text.line_count();
        self.opened += 1;
        self.colors.start_over(lines);
        self.text = text;
        self.cursors = vec![Cursor::new(Selection::default())];
        self.last = 0;
        self.history.clear();
        self.closed.clear();
        self.snippet = None;
        self.problems.start_over();
        self.forget_answers();
        self.forget_taken();
        self.suggest.choice = None;
        self.close_suggestions();
        self.doing = Doing::Other;
        self.columns = None;
        self.blank.clear();
        self.finder.start_over();
        self.folds.start_over(&self.text, self.tabs.width, &self.rules.folding);
        self.text_changed();
        self.been.start_over(self.version);
        self.grown = None;
        Change::Changed
    }

    /// Puts a text in the place of all there is, which can be undone.
    pub(crate) fn replace_text(&mut self, text: &str) -> Change {
        if self.text.reads_as(text) {
            return Change::Unchanged;
        }
        self.edit([Edit::new(Place::default()..self.text.end(), text)])
    }

    /// The text as one string, each line with its end, kept until the text changes.
    pub(crate) fn whole(&self) -> &str {
        self.whole.get_or_init(|| self.text.to_string())
    }

    fn text_changed(&mut self) {
        self.version += 1;
        self.state = self.version;
        self.whole.take();
    }

    /// Goes up with every change to the text.
    pub fn version(&self) -> u64 {
        self.version
    }

    /// Goes up when another text is opened in it, which has nothing of the one before.
    pub(crate) fn opened(&self) -> u64 {
        self.opened
    }

    /// What each cursor has selected, the main one first.
    pub fn selections(&self) -> Vec<Selection> {
        self.cursors.iter().map(Cursor::selection).collect()
    }

    /// Has these cursors, of which the first is the main one. Those that meet become one.
    pub fn set_selections(&mut self, selections: impl IntoIterator<Item = Selection>) -> Change {
        let before = self.selections();
        let near = |place| self.text.nearest(place);
        let cursors: Vec<Cursor> = selections
            .into_iter()
            .map(|s| Cursor::new(Selection::new(near(s.anchor), near(s.caret))))
            .collect();
        if cursors.is_empty() {
            return Change::Failed(SetError::Invalid);
        }
        self.move_cursors(cursors);
        Change::when(self.selections() != before)
    }

    /// Puts the cursors somewhere because someone did: what's done next is undone by itself.
    fn move_cursors(&mut self, cursors: Vec<Cursor>) {
        self.stop();
        let before = self.selections();
        self.put_cursors(cursors);
        if self.selections() != before {
            self.finding = None;
        }
        self.settle();
    }

    /// How wide tabs are and what indents.
    pub fn tabs(&self) -> Tabs {
        self.tabs
    }

    pub fn set_tabs(&mut self, tabs: Tabs) -> Change {
        if tabs.width == 0 || tabs.indent == 0 {
            return Change::Failed(SetError::Invalid);
        }
        let change = Change::set(&mut self.tabs, tabs);
        if change.changed() {
            self.read_folds_again();
        }
        change
    }

    /// How many lines Page Up and Page Down go.
    pub fn page(&self) -> usize {
        self.page
    }

    pub fn set_page(&mut self, lines: usize) -> Change {
        Change::set(&mut self.page, lines.max(1))
    }

    /// The language's id, when it has one.
    pub fn language(&self) -> Option<&str> {
        self.language.as_deref()
    }

    /// Goes by a language's files, by its id, such as `rust`. An empty one is plain text. It fails when there are none for it.
    pub fn set_language(&mut self, extensions: &Extensions, id: &str) -> Change {
        if self.language.as_deref().unwrap_or("") == id {
            return Change::Unchanged;
        }
        let (rules, highlighter) = (extensions.rules(id), extensions.highlighter(id));
        if !id.is_empty() && rules.is_none() && highlighter.is_none() {
            return Change::Failed(SetError::Invalid);
        }
        self.language = (!id.is_empty()).then(|| id.to_owned());
        self.rules = rules.unwrap_or_default();
        self.colors
            .set_language(highlighter, self.rules.clone(), self.text.line_count());
        self.closed.clear();
        self.suggest.snippets = extensions.snippets(id).cloned().collect();
        self.close_suggestions();
        self.read_folds_again();
        Change::Changed
    }

    /// Colors the lines before `end` that aren't yet, `most` of them at once, and says whether they're all colored now.
    pub fn color(&mut self, end: usize, most: usize) -> bool {
        self.colors.color(&self.text, end, most)
    }

    /// A line's pieces as [`color`](Self::color) last found them, or none when it hasn't come to it.
    pub fn tokens(&self, line: usize) -> &[Token] {
        self.colors.tokens(line)
    }

    /// What the tokens' scopes are, for a [`Theme`](super::Theme) to give their looks.
    pub fn highlighter(&self) -> Option<&Highlighter> {
        self.colors.highlighter()
    }

    /// Changes the text from outside, such as by a formatter: the cursors stay with the text that's around them. The edits
    /// are made at once, so each range is one of the text before. It fails when they're over each other.
    pub fn edit(&mut self, edits: impl IntoIterator<Item = Edit>) -> Change {
        let Some(edits) = self.ordered(edits) else {
            return Change::Failed(SetError::Invalid);
        };
        self.stop();
        let done = self.replace_all(edits, After::Grown);
        self.stop();
        self.settle();
        Change::when(done)
    }

    /// Edits as they're made: in the text, and in its order. None when they're over each other.
    fn ordered(&self, edits: impl IntoIterator<Item = Edit>) -> Option<Vec<Edit>> {
        let near = |place| self.text.nearest(place);
        let mut edits: Vec<Edit> = edits
            .into_iter()
            .map(|e| Edit::new(near(e.range.start)..near(e.range.end), plain(&e.text)))
            .collect();
        edits.sort_by_key(|edit| (edit.range.start, edit.range.end));
        let wrong = edits.iter().any(|edit| edit.range.start > edit.range.end)
            || edits.windows(2).any(|pair| pair[0].range.end > pair[1].range.start);
        (!wrong).then_some(edits)
    }

    /// Notes that the text is saved as it is, and says whether it wasn't.
    pub fn mark_saved(&mut self) -> bool {
        self.stop();
        self.history.mark_saved()
    }

    /// Whether the text is as it was last saved, or as it began.
    pub fn is_saved(&self) -> bool {
        self.history.is_saved()
    }

    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }
}
