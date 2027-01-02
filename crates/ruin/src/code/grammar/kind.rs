//! What a piece of code is as far as typing goes: whether brackets and quotes in it mean anything.

use std::collections::HashMap;

use super::scopes::{Kept, Scopes};
use super::selector::{self, Selector};
use crate::code::json::Json;

/// What a piece of code is, as far as brackets and quotes in it go.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(in crate::code) enum Kind {
    #[default]
    Code,
    Comment,
    Text,
    Pattern,
}

impl Kind {
    /// By VS Code's word for it.
    pub(in crate::code) fn named(name: &str) -> Option<Kind> {
        Some(match name {
            "other" => Kind::Code,
            "comment" => Kind::Comment,
            "string" => Kind::Text,
            "regex" => Kind::Pattern,
            _ => return None,
        })
    }

    /// What a scope's name says it is, by the first of these words in it.
    fn of_scope(name: &str) -> Option<Kind> {
        let words = [
            ("comment", Kind::Comment),
            ("string", Kind::Text),
            ("regex", Kind::Pattern),
            ("meta.embedded", Kind::Code),
        ];
        let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
        let found = words.iter().filter_map(|&(word, kind)| {
            let (at, _) = name
                .match_indices(word)
                .find(|(at, _)| !name[..*at].ends_with(is_word) && !name[at + word.len()..].starts_with(is_word))?;
            Some((at, kind))
        });
        found.min_by_key(|(at, _)| *at).map(|(_, kind)| kind)
    }
}

/// A piece of code to those who match brackets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::code) struct Piece {
    pub(in crate::code) kind: Kind,
    /// Each bracket in it has another that goes with it. `<` and `>` that compare numbers don't.
    pub(in crate::code) balanced: bool,
}

impl Piece {
    pub(in crate::code) const CODE: Piece = Piece {
        kind: Kind::Code,
        balanced: true,
    };
}

/// What an extension says about a grammar's scopes, beside what their names say.
#[derive(Default)]
pub(super) struct Kinds {
    named: Vec<(Selector, Kind)>,
    balanced: Option<Vec<Selector>>,
    unbalanced: Vec<Selector>,
}

impl Kinds {
    /// Reads it from what the extension's `package.json` has for the grammar.
    pub(super) fn read(json: &Json) -> Kinds {
        let all = |text: &str| selector::read(text).into_iter().map(|(_, selector)| selector);
        let listed = |name: &str| {
            let list = json.get(name)?.list();
            Some(list.iter().filter_map(Json::text).collect::<Vec<_>>())
        };
        let named = json.get("tokenTypes").map(Json::map).unwrap_or_default().iter();
        let named = named.filter_map(|(text, kind)| Some((text, Kind::named(kind.text()?)?)));
        Kinds {
            named: named
                .flat_map(|(text, kind)| all(text).map(move |s| (s, kind)))
                .collect(),
            // `*` is every scope, which is what it is when nothing's said.
            balanced: listed("balancedBracketScopes")
                .filter(|list| !list.contains(&"*"))
                .map(|list| list.into_iter().flat_map(all).collect()),
            unbalanced: listed("unbalancedBracketScopes")
                .unwrap_or_default()
                .into_iter()
                .flat_map(all)
                .collect(),
        }
    }

    fn piece(&self, scopes: &[&str]) -> Piece {
        let by_name = scopes
            .iter()
            .rev()
            .find_map(|name| Kind::of_scope(name))
            .unwrap_or_default();
        let any = |list: &[Selector]| list.iter().any(|s| s.matches(scopes));
        Piece {
            kind: self
                .named
                .iter()
                .rev()
                .find(|(s, _)| s.matches(scopes))
                .map_or(by_name, |(_, kind)| *kind),
            balanced: !any(&self.unbalanced) && self.balanced.as_ref().is_none_or(|list| any(list)),
        }
    }
}

/// The pieces that have been asked for.
#[derive(Default)]
pub(super) struct Known(HashMap<Scopes, Piece>);

impl Known {
    pub(super) fn piece(&mut self, of: Scopes, scopes: &Kept, kinds: &Kinds) -> Piece {
        *self.0.entry(of).or_insert_with(|| kinds.piece(&scopes.names(of)))
    }
}

#[cfg(test)]
mod tests {
    use super::{Kind, Kinds};
    use crate::code::json::Json;

    #[test]
    fn says_what_a_piece_is() {
        let json = Json::read(
            r#"{"tokenTypes": {"meta.tag string.quoted": "other"}, "unbalancedBracketScopes": ["keyword.operator"]}"#,
        );
        let kinds = Kinds::read(&json.unwrap());
        let kind = |scopes: &[&str]| kinds.piece(scopes).kind;
        assert_eq!(kind(&["source.a", "string.quoted.a", "punctuation.a"]), Kind::Text);
        assert_eq!(kind(&["source.a", "string.a", "meta.embedded.b"]), Kind::Code);
        assert_eq!(
            kind(&["source.a", "string.a", "meta.embedded.b", "comment.b"]),
            Kind::Comment
        );
        assert_eq!(kind(&["source.a", "strings.a", "string.regexp.a"]), Kind::Text);
        assert_eq!(kind(&["text.html", "meta.tag.x", "string.quoted.double"]), Kind::Code);
        assert!(kinds.piece(&["source.a"]).balanced && !kinds.piece(&["keyword.operator.less"]).balanced);
    }
}
