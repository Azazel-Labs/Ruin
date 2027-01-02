//! TextMate grammars, which say how a language is colored: read from VS Code's files as they are.

mod kind;
mod line;
mod rule;
mod scopes;
pub(super) mod selector;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::sync::Arc;

pub use line::{State, Token};
pub use scopes::Scopes;

use super::json::Json;
pub(super) use kind::{Kind, Piece};
use kind::{Kinds, Known};
use line::Lines;

/// Grammars by the scope each is for, and which of them go into others.
#[derive(Default)]
pub(super) struct Grammars {
    files: HashMap<String, Json>,
    /// For a scope, the grammars whose rules are looked for in it too.
    into: HashMap<String, Vec<String>>,
    /// What extensions say about the scopes of each.
    kinds: HashMap<String, Arc<Kinds>>,
}

impl Grammars {
    /// Adds a grammar's file, and says which scope it's for.
    pub(super) fn add(&mut self, text: &str) -> Result<String, String> {
        let json = Json::read(text)?;
        let scope = json.text_of("scopeName").ok_or("it has no `scopeName`")?.to_owned();
        self.files.insert(scope.clone(), json);
        Ok(scope)
    }

    /// Has the grammar `scope` looked for inside `into` too.
    pub(super) fn inject(&mut self, scope: &str, into: &str) {
        self.into.entry(into.to_owned()).or_default().push(scope.to_owned());
    }

    /// Takes what an extension says about the grammar `scope`, beside where its file is.
    pub(super) fn describe(&mut self, scope: &str, json: &Json) {
        self.kinds.insert(scope.to_owned(), Arc::new(Kinds::read(json)));
    }

    /// Colors text by the grammar for `scope`.
    pub(super) fn highlighter(&self, scope: &str) -> Option<Highlighter> {
        let ends = scope.match_indices('.').map(|(at, _)| at).chain([scope.len()]);
        let injected: Vec<String> = ends
            .filter_map(|end| self.into.get(&scope[..end]))
            .flatten()
            .cloned()
            .collect();
        let grammar = rule::build(&self.files, scope, &injected)?;
        Some(Highlighter {
            lines: Lines::new(Arc::new(grammar)),
            kinds: self.kinds.get(scope).cloned().unwrap_or_default(),
            known: Known::default(),
        })
    }
}

/// Says what each piece of a language's code is, a line at a time.
///
/// Make one for each document, or for each thread that colors one: it remembers what it has looked for.
pub struct Highlighter {
    lines: Lines,
    kinds: Arc<Kinds>,
    known: Known,
}

impl Highlighter {
    /// The pieces of a line, which has no line end, and what the next line needs to know. `before` is what the line
    /// before it left, and `None` for a document's first.
    pub fn line(&mut self, line: &str, before: Option<&State>) -> (Vec<Token>, State) {
        self.lines.line(line, before)
    }

    /// The names of a piece's scopes, the language's own first and the most exact last.
    pub fn scopes(&self, of: Scopes) -> Vec<&str> {
        self.lines.scopes.names(of)
    }

    /// What the grammar has that Ruin can't read, a sentence each. The rest of it works without.
    pub fn problems(&self) -> Vec<String> {
        self.lines.grammar.problems()
    }

    /// What a piece is to those who match brackets and quotes.
    pub(super) fn piece(&mut self, of: Scopes) -> Piece {
        self.known.piece(of, &self.lines.scopes, &self.kinds)
    }

    /// The scopes around a piece's most exact one, and that one's name.
    pub(super) fn innermost(&self, of: Scopes) -> Option<(Scopes, &str)> {
        self.lines.scopes.innermost(of)
    }
}
