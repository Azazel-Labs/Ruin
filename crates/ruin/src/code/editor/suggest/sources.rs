//! What's suggested when nobody is asked: the words in the text, the language's snippets, and the texts that a snippet's
//! place can have. The snippets are from VS Code's `snippetCompletionProvider.ts`.

use std::collections::HashSet;

use super::super::Editor;
use super::super::text::Place;
use super::{SuggestReason, is_number};
use crate::code::snippet::Snippet;
use crate::code::suggest::{Asked, Suggestion, SuggestionKind};
use crate::code::{Command, NamedSnippet};

/// As many words as are suggested.
const MOST_WORDS: usize = 10_000;
/// How far before a word it's looked for where a snippet's prefix could begin.
const FAR: usize = 1000;

/// A text as a snippet that puts it in as it is.
pub(super) fn escaped(text: &str) -> String {
    let mut all = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(c, '$' | '}' | '\\') {
            all.push('\\');
        }
        all.push(c);
    }
    all
}

fn lower(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

/// The line that snippets are for. Places in it count characters.
struct Line {
    text: Vec<char>,
    low: Vec<char>,
    /// The cursor, and the word it's in or at the edge of.
    at: usize,
    word: std::ops::Range<usize>,
}

impl Line {
    fn new(asked: &Asked) -> Line {
        let text: Vec<char> = asked.text.chars().collect();
        let count = |at: usize| asked.text[..at].chars().count();
        Line {
            low: text.iter().copied().map(lower).collect(),
            text,
            at: count(asked.at),
            word: count(asked.word.start)..count(asked.word.end),
        }
    }

    /// The leftmost that a prefix could begin, when some of its letters were left out.
    fn first_match(&self, prefix: &[char]) -> usize {
        let mut at = self.word.end;
        for &c in prefix.iter().rev() {
            if at == 0 {
                break;
            }
            at -= usize::from(self.low[at - 1] == c);
        }
        at
    }

    fn is_space(&self, at: usize) -> bool {
        self.text.get(at).is_some_and(|c| c.is_whitespace())
    }

    /// What a snippet replaces when it begins at a place: where that ends for the cursor, and with what's after it.
    fn replaced(&self, start: usize, prefix: &[char], editor: &Editor) -> Option<usize> {
        let typed = self.at - start;
        let rest = prefix.get(typed..)?;
        let follows = self.low[self.at..].starts_with(rest);
        let mut end = if follows { self.at + rest.len() } else { self.at };
        // What closes it may have been put in by itself.
        if let (Some(close), Some(open)) = (self.text.get(self.at), self.text.get(start)) {
            let is = |text: &str, c: &char| text.chars().eq([*c]);
            let closes = (editor.rules.closing.iter()).any(|pair| is(&pair.close, close) && is(&pair.open, open));
            let around = prefix.first() == Some(open) && prefix.last() == Some(close);
            end += usize::from(closes && around);
        }
        Some(end.min(self.text.len()))
    }
}

/// A snippet by one of its prefixes, and where it can begin.
struct Named<'a> {
    snippet: &'a NamedSnippet,
    prefix: &'a str,
    low: Vec<char>,
    first: usize,
}

impl Editor {
    /// Every word in the text but the one at the cursor.
    pub(super) fn words_for(&self, asked: &Asked) -> Vec<Suggestion> {
        profiling::scope!("ruin code words");
        let here = &asked.text[asked.word.clone()];
        let (mut seen, mut all) = (HashSet::new(), Vec::new());
        for line in 0..self.text.line_count() {
            let text = self.text.line(line);
            self.rules.words.each(text, |range| {
                let word = &text[range];
                if word != here && seen.insert(word) && !is_number(word) {
                    all.push(Suggestion::new(word, SuggestionKind::Text));
                }
                all.len() <= MOST_WORDS
            });
            if all.len() > MOST_WORDS {
                break;
            }
        }
        all
    }

    /// What the snippet's place can have.
    pub(super) fn choices(&self) -> Vec<Suggestion> {
        let Some(choice) = self.snippet_choice() else {
            return Vec::new();
        };
        let now = self.text.slice(choice.range.clone());
        let is_one = choice.options.contains(&now);
        let suggestion = |(i, option): (usize, &String)| Suggestion {
            sort: Some("a".repeat(i + 1)),
            range: Some(choice.range.clone()),
            filter: is_one.then(|| format!("{now}_{option}")),
            then: Some(Command::NextSnippetPlaceholder),
            ..Suggestion::new(option, SuggestionKind::Value)
        };
        choice.options.iter().enumerate().map(suggestion).collect()
    }

    /// The language's snippets that could be meant.
    pub(super) fn snippets_for(&self, asked: &Asked, reason: SuggestReason) -> Vec<Suggestion> {
        if self.suggest.snippets.is_empty() {
            return Vec::new();
        }
        let line = Line::new(asked);
        let character = match reason {
            SuggestReason::Character(c) => Some(lower(c)),
            _ => None,
        };
        let mut all = Vec::new();
        for snippet in &self.suggest.snippets {
            for prefix in &snippet.prefixes {
                let low: Vec<char> = prefix.chars().map(lower).collect();
                if character.is_none_or(|c| low.first() == Some(&c)) {
                    let first = line.first_match(&low);
                    all.push(Named {
                        snippet,
                        prefix,
                        low,
                        first,
                    });
                }
            }
        }
        let Some(first) = all.iter().map(|named| named.first).min() else {
            return Vec::new();
        };
        let starts = self.snippet_starts(asked, &line, first);
        let after_space = character.is_none() && (line.text.is_empty() || (line.at > 0 && line.is_space(line.at - 1)));
        let (mut found, mut left) = (Vec::new(), Vec::new());
        for named in &all {
            let spaced = named.low.first().is_some_and(|c| c.is_whitespace());
            let fits =
                |&&start: &&usize| start >= named.first && (start >= line.word.end || !line.is_space(start) || spaced);
            let Some(&start) = starts.iter().find(fits) else {
                left.push(named);
                continue;
            };
            if let Some(end) = line.replaced(start, &named.low, self) {
                found.push((named, start, end));
            }
        }
        if after_space {
            for named in left {
                let follows = line.low[line.at..].starts_with(&named.low);
                found.push((named, line.at, line.at + if follows { named.low.len() } else { 0 }));
            }
        }
        suggestions(asked, found)
    }

    /// Where a prefix can begin, from left to right: where words do, after them, and at what's between them.
    fn snippet_starts(&self, asked: &Asked, line: &Line, first: usize) -> Vec<usize> {
        // A word doesn't go over a space, so that's where to begin looking.
        let from = first.min(line.word.start);
        let back = (from.saturating_sub(FAR)..from).rev();
        let mut at = back.take_while(|&at| !line.is_space(at)).last().unwrap_or(from);
        let bytes: Vec<usize> = asked
            .text
            .char_indices()
            .map(|(byte, _)| byte)
            .chain([asked.text.len()])
            .collect();
        let mut starts = Vec::new();
        while at < line.word.start {
            let word = self.rules.words.at(&asked.text, bytes[at]);
            if at >= first {
                starts.push(at);
            }
            if let Some(word) = word {
                at = bytes.partition_point(|&byte| byte < word.end);
                if at >= first {
                    starts.push(at);
                }
            }
            at += 1;
        }
        if !line.word.is_empty() || line.word.start == 0 {
            starts.push(line.word.start);
        }
        starts
    }
}

fn suggestions(asked: &Asked, mut found: Vec<(&Named<'_>, usize, usize)>) -> Vec<Suggestion> {
    found.sort_by_key(|(named, ..)| named.prefix);
    let place = |at: usize| {
        let byte = asked
            .text
            .char_indices()
            .nth(at)
            .map_or(asked.text.len(), |(byte, _)| byte);
        Place::new(asked.line, byte)
    };
    let cursor = Place::new(asked.line, asked.at);
    let one = |(i, &(named, start, end)): (usize, &(&Named<'_>, usize, usize))| {
        let NamedSnippet {
            name,
            body,
            description,
            ..
        } = named.snippet;
        let same = |i: Option<usize>| {
            i.and_then(|i| found.get(i))
                .is_some_and(|other| other.0.prefix == named.prefix)
        };
        // Several with one prefix say which each is.
        let label = if same(i.checked_sub(1)) || same(Some(i + 1)) {
            format!("{}, {name}", named.prefix)
        } else {
            named.prefix.to_owned()
        };
        let about = if description.is_empty() { name } else { description };
        Suggestion {
            description: name.clone(),
            detail: about.clone(),
            documentation: Snippet::read(body).written().text,
            text: Some(body.clone()),
            is_snippet: true,
            sort: Some(format!("z-{}", named.prefix)),
            range: Some(place(start)..cursor),
            wide_range: Some(place(start)..place(end)),
            ..Suggestion::new(label, SuggestionKind::Snippet)
        }
    };
    found.iter().enumerate().map(one).collect()
}
