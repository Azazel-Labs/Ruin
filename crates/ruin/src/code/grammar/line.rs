//! Colors a line at a time, each from where the one before it left off. What it does is what VS Code's own
//! (vscode-textmate) does, down to what it does about rules that take nothing, as grammars are written against it.

use std::collections::HashMap;
use std::sync::Arc;

use ferroni::scanner::ScannerPatternCache;

use super::rule::{Capture, Grammar, Kind, Name, RuleId, Until};
use super::scopes::{Kept, NO_SCOPES, Scopes};
use crate::code::pattern::{From, Groups, Patterns};

const NOWHERE: usize = usize::MAX;

/// A rule that has begun and not ended.
#[derive(Clone, Debug)]
struct Open {
    rule: RuleId,
    /// Its second pattern, when that has what the first took in it.
    second: Option<Arc<str>>,
    /// The scopes of its name, and of what's inside it.
    name: Scopes,
    content: Scopes,
    /// The match that began it went to the end of the line.
    took_line: bool,
    /// Where it began, and `\G` was before that, if it's on this line.
    began: usize,
    anchor: usize,
}

impl PartialEq for Open {
    /// Where it began on its own line is nothing to the lines after.
    fn eq(&self, other: &Open) -> bool {
        (self.rule, self.name, self.content, self.took_line) == (other.rule, other.name, other.content, other.took_line)
            && self.second == other.second
    }
}

/// What a line leaves for the next: the strings, comments and blocks that are still open. When an edited line leaves
/// what it left before, the lines after it stay as they are.
#[derive(Clone, Debug)]
pub struct State(Arc<Vec<Open>>);

impl PartialEq for State {
    fn eq(&self, other: &State) -> bool {
        Arc::ptr_eq(&self.0, &other.0) || self.0 == other.0
    }
}

/// A piece of a line, and what it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Token {
    /// Where it ends, in bytes from the line's start. It starts where the one before it ends.
    pub end: usize,
    /// What it is.
    pub scopes: Scopes,
}

/// Colors a document's lines by a grammar.
pub(super) struct Lines {
    pub grammar: Arc<Grammar>,
    pub scopes: Kept,
    /// The patterns to look for inside each rule, once it's been looked in.
    inside: HashMap<RuleId, Option<Patterns>>,
    /// The second patterns, those with what was taken in them too.
    seconds: HashMap<Arc<str>, Option<Patterns>>,
    /// The patterns read so far: many are in several rules.
    read: ScannerPatternCache,
    /// Which injections go where these scopes are.
    injected: HashMap<Scopes, Arc<[usize]>>,
    /// Counts the texts looked through, so that what was found in one isn't used in another.
    texts: u64,
    tokens: Vec<Token>,
    end: usize,
}

/// A text being colored: a line, or a part of one that a group took.
#[derive(Clone, Copy)]
struct Text<'a> {
    text: &'a str,
    id: u64,
}

/// What a match begins or ends.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Matched {
    Second,
    Rule(RuleId),
}

/// Where the coloring of a text is.
#[derive(Clone, Copy)]
struct At {
    place: usize,
    /// Nothing of the document is before it.
    first: bool,
    /// Where `\G` is.
    anchor: usize,
}

impl At {
    fn from(self) -> From {
        From {
            place: self.place,
            here: self.anchor == self.place,
            first: self.first,
        }
    }

    fn go_to(&mut self, place: usize) {
        if place > self.place {
            self.place = place;
            self.first = false;
        }
    }
}

/// How deep parts of a line may be colored in parts of it.
const DEEPEST: usize = 50;

/// How many second patterns are kept: each new word that ends a text, such as a shell's `<<WORD`, is one more.
const MOST_SECONDS: usize = 1000;

impl Lines {
    pub(super) fn new(grammar: Arc<Grammar>) -> Lines {
        Lines {
            grammar,
            scopes: Kept::new(),
            inside: HashMap::new(),
            seconds: HashMap::new(),
            read: ScannerPatternCache::new(),
            injected: HashMap::new(),
            texts: 0,
            tokens: Vec::new(),
            end: 0,
        }
    }

    /// Colors a line, which has no line end, from what the one before it left: `None` for the first.
    pub(super) fn line(&mut self, line: &str, before: Option<&State>) -> (Vec<Token>, State) {
        let mut open = match before {
            Some(state) => state.0.as_ref().clone(),
            None => {
                let root = self.scopes.add(NO_SCOPES, &self.grammar.scope);
                vec![Open {
                    rule: self.grammar.root,
                    second: None,
                    name: root,
                    content: root,
                    took_line: false,
                    began: NOWHERE,
                    anchor: NOWHERE,
                }]
            }
        };
        for o in &mut open {
            (o.began, o.anchor) = (NOWHERE, NOWHERE);
        }
        let whole = format!("{line}\n");
        self.tokens.clear();
        self.end = 0;
        let mut at = At {
            place: 0,
            first: before.is_none(),
            anchor: NOWHERE,
        };
        let text = self.text(&whole);
        self.check_whiles(text, &mut at, &mut open);
        self.color(text, at, &mut open, 0);
        // The line's end isn't a piece of it.
        if let Some(last) = self.tokens.last_mut() {
            last.end = last.end.min(line.len());
        }
        let len = self.tokens.len();
        if len > 1 && self.tokens[len - 2].end == line.len() {
            self.tokens.pop();
        }
        let state = match before {
            Some(before) if *before.0 == open => before.clone(),
            _ => State(Arc::new(open)),
        };
        (std::mem::take(&mut self.tokens), state)
    }

    fn text<'a>(&mut self, text: &'a str) -> Text<'a> {
        self.texts += 1;
        Text { text, id: self.texts }
    }

    /// The text up to `end` is in `scopes`.
    fn put(&mut self, scopes: Scopes, end: usize) {
        if end <= self.end {
            return;
        }
        self.end = end;
        match self.tokens.last_mut() {
            Some(last) if last.scopes == scopes => last.end = end,
            _ => self.tokens.push(Token { end, scopes }),
        }
    }

    /// Ends the rules that go on only while each line matches, from the first that this one doesn't.
    fn check_whiles(&mut self, text: Text<'_>, at: &mut At, open: &mut Vec<Open>) {
        let grammar = Arc::clone(&self.grammar);
        if open.last().is_some_and(|o| o.took_line) {
            at.anchor = 0;
        }
        for i in 0..open.len() {
            let Kind::Begin {
                until: Until::While,
                second: plain,
                second_captures,
                ..
            } = &grammar.rules[open[i].rule as usize].kind
            else {
                continue;
            };
            let second = open[i].second.clone();
            let Some(groups) = self.find_second(text, *at, second.as_deref().unwrap_or(plain)) else {
                open.truncate(i);
                return;
            };
            let all = groups.all();
            self.put(open[i].content, all.start);
            self.captures(text, *at, &open[..=i], second_captures, &groups, 0);
            self.put(open[i].content, all.end);
            at.anchor = all.end;
            at.go_to(all.end);
        }
    }

    /// Colors `text` from `at` on.
    fn color(&mut self, text: Text<'_>, mut at: At, open: &mut Vec<Open>, depth: usize) {
        while self.next(text, &mut at, open, depth) {}
        if let Some(last) = open.last() {
            self.put(last.content, text.text.len());
        }
    }

    /// Takes the next match, unless it was the last: then what's left is in the innermost rule that's open.
    fn next(&mut self, text: Text<'_>, at: &mut At, open: &mut Vec<Open>, depth: usize) -> bool {
        let Some(last) = open.last() else { return false };
        let Some((matched, groups)) = self.find(text, *at, last) else {
            return false;
        };
        let all = groups.all();
        let moved = all.end > at.place;
        self.put(last.content, all.start);
        let grammar = Arc::clone(&self.grammar);
        match matched {
            Matched::Second => {
                let Some(mut ended) = open.pop() else { return false };
                ended.content = ended.name;
                let (content, began, anchor) = (ended.content, ended.began, ended.anchor);
                let rule = ended.rule;
                open.push(ended);
                if let Kind::Begin { second_captures, .. } = &grammar.rules[rule as usize].kind {
                    self.captures(text, *at, open, second_captures, &groups, depth);
                }
                self.put(content, all.end);
                at.anchor = anchor;
                // It began and ended here, and would again.
                if !moved && began == at.place {
                    return false;
                }
                open.pop();
            }
            Matched::Rule(id) => {
                let rule = &grammar.rules[id as usize];
                let name = self.named(last.content, rule.name.as_ref(), text, &groups);
                open.push(Open {
                    rule: id,
                    second: None,
                    name,
                    content: name,
                    took_line: all.end == text.text.len(),
                    began: at.place,
                    anchor: at.anchor,
                });
                match &rule.kind {
                    Kind::Begin {
                        captures,
                        second,
                        second_has_groups,
                        ..
                    } => {
                        self.captures(text, *at, open, captures, &groups, depth);
                        self.put(name, all.end);
                        at.anchor = all.end;
                        let content = self.named(name, rule.content.as_ref(), text, &groups);
                        if let Some(new) = open.last_mut() {
                            new.content = content;
                            new.second = second_has_groups.then(|| with_groups(second, text.text, &groups).into());
                        }
                        if !moved && begins_again(open) {
                            open.pop();
                            return false;
                        }
                    }
                    kind => {
                        if let Kind::Match { captures, .. } = kind {
                            self.captures(text, *at, open, captures, &groups, depth);
                        }
                        self.put(name, all.end);
                        open.pop();
                        if !moved {
                            if open.len() > 1 {
                                open.pop();
                            }
                            return false;
                        }
                    }
                }
            }
        }
        at.go_to(all.end);
        true
    }

    /// `to` with a rule's name added.
    fn named(&mut self, to: Scopes, name: Option<&Name>, text: Text<'_>, groups: &Groups) -> Scopes {
        match name {
            None => to,
            Some(name) if name.has_groups => {
                let name = name_with_groups(&name.text, text.text, groups);
                self.scopes.add(to, &name)
            }
            Some(name) => self.scopes.add(to, &name.text),
        }
    }

    /// Colors what each group of a match took.
    fn captures(
        &mut self,
        text: Text<'_>,
        at: At,
        open: &[Open],
        captures: &[Option<Capture>],
        groups: &Groups,
        depth: usize,
    ) {
        let Some(outer) = open.last().map(|o| o.content).filter(|_| !captures.is_empty()) else {
            return;
        };
        let end = groups.all().end;
        // The groups that the next may be in: their scopes, and where they end.
        let mut around: Vec<(Scopes, usize)> = Vec::new();
        for (n, capture) in captures.iter().enumerate().take(groups.len()) {
            let Some((capture, took)) = capture.as_ref().zip(groups.get(n)) else {
                continue;
            };
            if took.is_empty() {
                continue;
            }
            if took.start > end {
                break;
            }
            while let Some(&(scopes, end)) = around.last().filter(|(_, end)| *end <= took.start) {
                self.put(scopes, end);
                around.pop();
            }
            self.put(around.last().map_or(outer, |a| a.0), took.start);
            if let Some(inner) = capture.inner.filter(|_| depth < DEEPEST) {
                let name = self.named(outer, capture.name.as_ref(), text, groups);
                let content = self.named(name, capture.content.as_ref(), text, groups);
                let mut open = open.to_vec();
                open.push(Open {
                    rule: inner,
                    second: None,
                    name,
                    content,
                    took_line: false,
                    began: took.start,
                    anchor: NOWHERE,
                });
                let part = self.text(&text.text[..took.end]);
                let at = At {
                    place: took.start,
                    first: at.first && took.start == 0,
                    anchor: NOWHERE,
                };
                self.color(part, at, &mut open, depth + 1);
            } else if let Some(name) = &capture.name {
                let base = around.last().map_or(outer, |a| a.0);
                let scopes = self.named(base, Some(name), text, groups);
                around.push((scopes, took.end));
            }
        }
        while let Some((scopes, end)) = around.pop() {
            self.put(scopes, end);
        }
    }

    /// The first match of what can come next inside `last`.
    fn find(&mut self, text: Text<'_>, at: At, last: &Open) -> Option<(Matched, Groups)> {
        let grammar = Arc::clone(&self.grammar);
        let start = |found: &Option<(Matched, Groups)>| found.as_ref().map_or(usize::MAX, |(_, g)| g.all().start);
        let mut best;
        if let Kind::Begin {
            until: Until::End { last: second_last },
            second,
            ..
        } = &grammar.rules[last.rule as usize].kind
        {
            best = self
                .find_second(text, at, last.second.as_deref().unwrap_or(second))
                .map(|groups| (Matched::Second, groups));
            if start(&best) > at.place || *second_last {
                let inside = self.find_inside(text, at, last.rule);
                let (ends, begins) = (start(&best), start(&inside));
                if begins < ends || (begins == ends && *second_last) {
                    best = inside;
                }
            }
        } else {
            best = self.find_inside(text, at, last.rule);
        }
        if grammar.injections.is_empty() {
            return best;
        }
        let (mut injected, mut priority) = (None, 0);
        for &i in &*self.injected(last.content) {
            let injection = &grammar.injections[i];
            let found = self.find_inside(text, at, injection.rule);
            if start(&found) < start(&injected) {
                (injected, priority) = (found, injection.priority);
            }
            if start(&injected) == at.place {
                break;
            }
        }
        let (first, before) = (start(&injected), start(&best));
        match first < before || (first == before && priority < 0) {
            true => injected,
            false => best,
        }
    }

    /// Looks for the patterns inside a rule.
    fn find_inside(&mut self, text: Text<'_>, at: At, rule: RuleId) -> Option<(Matched, Groups)> {
        let Lines {
            grammar, inside, read, ..
        } = self;
        let patterns = inside.entry(rule).or_insert_with(|| {
            let texts: Vec<&str> = grammar.scan(rule).iter().map(|&(p, _)| grammar.pattern(p)).collect();
            (!texts.is_empty()).then(|| Patterns::new(&texts, read)).flatten()
        });
        let (which, groups) = patterns.as_mut()?.find(text.text, text.id, at.from())?;
        Some((Matched::Rule(grammar.scan(rule)[which].1), groups))
    }

    /// Looks for a rule's second pattern.
    fn find_second(&mut self, text: Text<'_>, at: At, second: &str) -> Option<Groups> {
        if !self.seconds.contains_key(second) {
            if self.seconds.len() >= MOST_SECONDS {
                self.seconds.clear();
            }
            // Not kept with the others, as most with what was taken in them are never seen again.
            let patterns = Patterns::new(&[second], &mut ScannerPatternCache::new());
            self.seconds.insert(second.into(), patterns);
        }
        let patterns = self.seconds.get_mut(second)?.as_mut()?;
        Some(patterns.find(text.text, text.id, at.from())?.1)
    }

    /// The injections that go where these scopes are, in order.
    fn injected(&mut self, scopes: Scopes) -> Arc<[usize]> {
        if let Some(known) = self.injected.get(&scopes) {
            return Arc::clone(known);
        }
        let names = self.scopes.names(scopes);
        let all: Arc<[usize]> = self
            .grammar
            .injections
            .iter()
            .enumerate()
            .filter(|(_, injection)| injection.selector.matches(&names))
            .map(|(i, _)| i)
            .collect();
        self.injected.insert(scopes, Arc::clone(&all));
        all
    }
}

/// Whether the innermost rule is open already, from the same place.
fn begins_again(open: &[Open]) -> bool {
    let Some((new, rest)) = open.split_last() else {
        return false;
    };
    rest.iter()
        .rev()
        .take_while(|o| o.began == new.began)
        .any(|o| o.rule == new.rule)
}

/// A scope's name with `$1` and `${1:/downcase}` made what the groups took.
fn name_with_groups(name: &str, text: &str, groups: &Groups) -> String {
    let mut out = String::new();
    let mut rest = name;
    while let Some(at) = rest.find('$') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let digits = |s: &str| s.bytes().take_while(u8::is_ascii_digit).count();
        let braced = rest[1..].strip_prefix('{').and_then(|inner| {
            let n = digits(inner);
            let change = ["downcase", "upcase"].into_iter().find(|c| {
                inner[n..]
                    .strip_prefix(":/")
                    .and_then(|r| r.strip_prefix(c))
                    .is_some_and(|r| r.starts_with('}'))
            })?;
            Some((&inner[..n], Some(change), 2 + n + 2 + change.len() + 1))
        });
        let plain = digits(&rest[1..]);
        let Some((number, change, len)) = braced.or((plain > 0).then(|| (&rest[1..=plain], None, 1 + plain))) else {
            out.push('$');
            rest = &rest[1..];
            continue;
        };
        // The number of a group that the pattern doesn't have stays, as in VS Code.
        match number.parse().ok().and_then(|n| groups.get(n)) {
            Some(took) => {
                let took = text[took].trim_start_matches('.');
                match change {
                    Some("downcase") => out.push_str(&took.to_lowercase()),
                    Some(_) => out.push_str(&took.to_uppercase()),
                    None => out.push_str(took),
                }
            }
            None => out.push_str(&rest[..len]),
        }
        rest = &rest[len..];
    }
    out.push_str(rest);
    out
}

/// A second pattern with `\1` made what the first's group took, as plain text.
fn with_groups(pattern: &str, text: &str, groups: &Groups) -> String {
    let mut out = String::new();
    let mut rest = pattern;
    while let Some(at) = rest.find('\\') {
        out.push_str(&rest[..at]);
        rest = &rest[at + 1..];
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        if digits == 0 {
            out.push('\\');
            continue;
        }
        let took = rest[..digits].parse().ok().and_then(|n| groups.get(n));
        for c in took.map_or("", |took| &text[took]).chars() {
            if c.is_whitespace() || r"-\{}*+?|^$.,[]()#".contains(c) {
                out.push('\\');
            }
            out.push(c);
        }
        rest = &rest[digits..];
    }
    out.push_str(rest);
    out
}
