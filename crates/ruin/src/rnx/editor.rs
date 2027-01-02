//! What an editor asks about `.rnx` files while they're written: what's wrong, what could come next, what a name is and
//! where else it's used. `ruin lsp` answers any editor with it. Nothing of the files runs for that.

use std::ops::Range;
use std::path::{Path, PathBuf};

mod complete;
mod css;
mod hover;
mod infer;
mod meaning;
mod outline;
mod problems;
mod project;
mod scan;
mod tags;
#[cfg(test)]
mod tests;
mod words;

use project::{Open, Project};

/// The files that an editor has open. Places in them are in bytes.
#[derive(Default)]
pub struct Editor {
    open: Open,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Error,
    Warning,
    /// It does no harm, and nothing uses it.
    Unused,
}

/// Something that's wrong with a file.
#[derive(Debug, Clone, PartialEq)]
pub struct Trouble {
    pub level: Level,
    pub code: &'static str,
    pub span: Range<usize>,
    pub message: String,
    pub help: Option<String>,
}

/// What kind of thing a [`Completion`] or a [`Symbol`] is, for the picture beside it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    Component,
    Element,
    Property,
    Event,
    Function,
    Method,
    Field,
    Variable,
    Constant,
    Type,
    Module,
    Keyword,
    Value,
    Color,
    Class,
}

/// A piece of a file with other text in its place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edit {
    pub span: Range<usize>,
    pub text: String,
}

/// Something that could come next.
#[derive(Debug, Clone, PartialEq)]
pub struct Completion {
    pub label: String,
    pub sort: Sort,
    /// Its type, or how it's declared.
    pub detail: String,
    /// In Markdown.
    pub about: String,
    /// What to put in the place of `replace`. `$1` and `${2:name}` are where to type next, as in VS Code's snippets, and `$0`
    /// is the last.
    pub insert: String,
    pub replace: Range<usize>,
    /// What else changes: a `use` for it.
    pub also: Option<Edit>,
    /// The lower ones come first.
    pub order: u8,
    /// There's something to choose from where it's typed on.
    pub again: bool,
}

/// A piece of a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    pub path: PathBuf,
    pub span: Range<usize>,
}

impl Place {
    fn new(path: &Path, span: Range<usize>) -> Place {
        Place {
            path: path.to_owned(),
            span,
        }
    }
}

/// What's said of a name, in Markdown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hover {
    pub span: Range<usize>,
    pub text: String,
}

/// A call that's being written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    /// `add(a, b)`
    pub label: String,
    /// Where each argument is in that.
    pub arguments: Vec<Range<usize>>,
    /// Which comes now. It's past the last when there are too many.
    pub active: usize,
    pub about: String,
}

/// Something that a file has by a name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Symbol {
    pub name: String,
    pub sort: Sort,
    pub at: Range<usize>,
    /// With all of what it is.
    pub all: Range<usize>,
}

/// A change that mends something.
#[derive(Debug, Clone, PartialEq)]
pub struct Action {
    pub title: String,
    pub edits: Vec<(PathBuf, Edit)>,
    pub mends: Trouble,
}

impl Trouble {
    fn new(level: Level, code: &'static str, span: Range<usize>, message: String) -> Trouble {
        Trouble {
            level,
            code,
            span,
            message,
            help: None,
        }
    }
}

impl Editor {
    /// File `path` is open in the editor with this text, saved or not.
    pub fn set(&mut self, path: &Path, text: String) {
        self.open.insert(path.to_owned(), text);
    }

    /// It's closed: from now on it's what's on disk.
    pub fn close(&mut self, path: &Path) {
        self.open.remove(path);
    }

    pub fn text(&self, path: &Path) -> Option<String> {
        project::read(&self.open, path)
    }

    /// What's wrong with each file of the app that `path` is in, those with nothing wrong too.
    pub fn problems(&self, path: &Path) -> Vec<(PathBuf, Vec<Trouble>)> {
        let project = Project::of(path, &self.open);
        let all = project.problems();
        project.paths.into_iter().zip(all).collect()
    }

    /// What could come at `at` of file `path`, whatever is typed of it already.
    pub fn complete(&self, path: &Path, at: usize) -> Vec<Completion> {
        Project::of(path, &self.open).complete(at)
    }

    /// What's at `at`, for when the pointer rests there.
    pub fn hover(&self, path: &Path, at: usize) -> Option<Hover> {
        self.project(path, at)?.hover(at)
    }

    /// Where what's at `at` is declared.
    pub fn declared(&self, path: &Path, at: usize) -> Vec<Place> {
        let Some(project) = self.project(path, at) else {
            return vec![];
        };
        let found = project.meaning_at(project.here, at);
        found.map_or(vec![], |(meaning, _)| project.declared(&meaning))
    }

    /// Everywhere that what's at `at` is named, where it's declared too.
    pub fn uses(&self, path: &Path, at: usize) -> Vec<Place> {
        let Some(project) = self.project(path, at) else {
            return vec![];
        };
        let found = project.meaning_at(project.here, at);
        found.map_or(vec![], |(meaning, _)| {
            project.uses(&meaning).into_iter().map(|u| u.place).collect()
        })
    }

    /// The name at `at`, if it can be another. Otherwise why not.
    pub fn can_rename(&self, path: &Path, at: usize) -> Result<Range<usize>, String> {
        let project = self.project(path, at).ok_or("there's nothing here")?;
        project.renamed(at).map(|(_, span)| span)
    }

    /// The changes, in all files, that give what's at `at` another name.
    pub fn rename(&self, path: &Path, at: usize, name: &str) -> Result<Vec<(PathBuf, Edit)>, String> {
        self.project(path, at).ok_or("there's nothing here")?.rename(at, name)
    }

    /// The call that's being written at `at`.
    pub fn call(&self, path: &Path, at: usize) -> Option<Call> {
        self.project(path, at)?.call(at)
    }

    /// What file `path` has.
    pub fn symbols(&self, path: &Path) -> Vec<Symbol> {
        Project::of(path, &self.open).symbols()
    }

    /// The names in the `<Boat>` and `</Boat>` that `at` is in one of.
    pub fn tag_pair(&self, path: &Path, at: usize) -> Option<(Range<usize>, Range<usize>)> {
        self.project(path, at)?.tag_pair(at)
    }

    /// The `</Boat>` to put in at `at`, after the `>` of a `<Boat>` that was typed there.
    pub fn close_tag(&self, path: &Path, at: usize) -> Option<String> {
        self.project(path, at)?.close_tag(at)
    }

    /// What mends the mistakes that are in `span`.
    pub fn actions(&self, path: &Path, span: &Range<usize>) -> Vec<Action> {
        let project = Project::of(path, &self.open);
        let mut all = project.problems().swap_remove(project.here);
        all.retain(|t| t.span.start <= span.end && span.start <= t.span.end);
        project.actions(&all)
    }

    /// The project of `path`, if that has a place `at`.
    fn project(&self, path: &Path, at: usize) -> Option<Project> {
        let project = Project::of(path, &self.open);
        project.file().text.is_char_boundary(at).then_some(project)
    }
}
