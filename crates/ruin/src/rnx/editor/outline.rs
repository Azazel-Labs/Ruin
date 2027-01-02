//! What a file has: its functions and types, what it takes from others, and the variables of its code.

use std::ops::Range;
use std::sync::Arc;

use super::scan::{Scan, Token, What, scan};
use crate::rnx::markup::{Signature, alias_at, signature_at};
use crate::rnx::types::Type;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Kind {
    Function,
    Type,
    Const,
    Struct,
    Module,
}

/// Something that a file has by a name.
#[derive(Debug, Clone)]
pub(super) struct Item {
    pub kind: Kind,
    pub name: String,
    /// Whether other files can use it.
    pub is_pub: bool,
    /// Where its name is.
    pub at: Range<usize>,
    /// From its `pub` to its end.
    pub all: Range<usize>,
    /// The tokens of a function's arguments, and of its body: with the brackets.
    pub args: Range<usize>,
    pub body: Range<usize>,
    /// What the comment above it says.
    pub about: String,
    /// A component's props.
    pub props: Option<Signature>,
    /// What a `type` is.
    pub of: Option<Type>,
}

impl Item {
    pub fn is_component(&self) -> bool {
        self.kind == Kind::Function && self.name.starts_with(char::is_uppercase)
    }
}

/// `use parts::{Boat as Ship};`
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Import {
    /// `parts`, `Boat`
    pub path: Vec<String>,
    /// What it's called here: `*` for everything.
    pub name: String,
    /// Where the last of the path is.
    pub at: Range<usize>,
}

/// A variable.
#[derive(Debug, Clone)]
pub(super) struct Local {
    pub name: String,
    pub at: Range<usize>,
    /// Where it can be used.
    pub scope: Range<usize>,
    pub from: From,
}

/// Where a variable has its value from, as places in [`File::tokens`].
#[derive(Debug, Clone, PartialEq)]
pub(super) enum From {
    /// `let boat = …;`
    Let(Range<usize>),
    /// `if let Some(boat) = …`
    Inside(Range<usize>),
    /// `for boat in …`
    Loop(Range<usize>),
    /// The name of this number in `let (a, b) = …`, and in the others.
    Part(Box<From>, usize),
    /// The argument of this number of the closure that starts at this token.
    Closure(usize, usize),
    /// A prop of a component, which has this number among the items.
    Prop(usize),
    /// An argument, or one of several in a pattern.
    Other,
}

pub(super) struct File {
    /// Its modules from the main file: none for that, and `market`, `stall` for `market/stall.rnx`.
    pub module: Vec<String>,
    pub text: Arc<str>,
    pub tokens: Vec<Token>,
    pub pairs: Vec<(Range<usize>, Range<usize>)>,
    pub items: Vec<Item>,
    pub imports: Vec<Import>,
    pub locals: Vec<Local>,
}

impl File {
    pub fn new(module: Vec<String>, text: &str) -> File {
        let Scan { tokens, pairs, .. } = scan(text);
        let mut file = File {
            module,
            text: text.into(),
            tokens,
            pairs,
            items: vec![],
            imports: vec![],
            locals: vec![],
        };
        file.find_items();
        file.find_locals();
        file
    }

    pub fn str(&self, token: usize) -> &str {
        self.tokens.get(token).map_or("", |t| &self.text[t.at.clone()])
    }

    pub fn is(&self, token: usize, sign: char) -> bool {
        self.tokens.get(token).is_some_and(|t| t.what == What::Sign(sign))
    }

    pub fn args_text(&self, item: &Item) -> &str {
        let args = &self.tokens[item.args.clone()];
        let (Some(first), Some(last)) = (args.first(), args.last()) else {
            return "";
        };
        &self.text[first.at.start..last.at.end]
    }

    fn is_word(&self, token: usize) -> bool {
        self.tokens.get(token).is_some_and(|t| t.what == What::Word)
    }

    /// The token that closes the bracket `open`, or the last one.
    pub fn close_of(&self, open: usize) -> usize {
        let depth = self.tokens[open].depth;
        let after = self.tokens[open + 1..].iter().position(|t| t.depth <= depth);
        after.map_or(self.tokens.len() - 1, |i| open + 1 + i)
    }

    /// What goes to where token `token` is: the end of the brackets it's in.
    fn end_of_scope(&self, token: usize) -> usize {
        let depth = self.tokens[token].depth;
        let after = self.tokens[token..].iter().find(|t| t.depth < depth);
        after.map_or(self.text.len(), |t| t.at.start)
    }

    fn find_items(&mut self) {
        let mut i = 0;
        while i < self.tokens.len() {
            if self.tokens[i].depth > 0 || !self.is_word(i) {
                i += 1;
                continue;
            }
            let start = i;
            while matches!(self.str(i), "pub" | "async") {
                i += 1;
            }
            let kind = match self.str(i) {
                "fn" => Kind::Function,
                "type" => Kind::Type,
                "const" => Kind::Const,
                "struct" | "enum" => Kind::Struct,
                "mod" => Kind::Module,
                "use" => {
                    i = self.import(i + 1);
                    continue;
                }
                _ => {
                    i = start + 1;
                    continue;
                }
            };
            i += 1;
            if !self.is_word(i) {
                continue;
            }
            let item = self.item(kind, start, i);
            i = self.tokens.partition_point(|t| t.at.start < item.all.end);
            self.items.push(item);
        }
    }

    /// The one whose first token is `start`, and whose name is `name`.
    fn item(&self, kind: Kind, start: usize, name: usize) -> Item {
        let mut args = 0..0;
        let mut body = 0..0;
        let mut end = name;
        for i in name + 1..self.tokens.len() {
            let token = &self.tokens[i];
            if token.depth > 0 {
                continue;
            }
            // The next one starts, and this isn't finished.
            let is_next = matches!(self.str(i), "pub" | "fn" | "mod" | "use" | "type" | "const" | "struct");
            if is_next && token.what == What::Word {
                break;
            }
            end = i;
            match token.what {
                What::Sign('(') if kind == Kind::Function && args.is_empty() => args = i..self.close_of(i) + 1,
                What::Sign('{') if kind != Kind::Type && kind != Kind::Const => body = i..self.close_of(i) + 1,
                What::Sign('}') if body.end == i + 1 => break,
                What::Sign(';') => break,
                _ => {}
            }
        }
        let at = self.tokens[name].at.clone();
        let (props, of) = match kind {
            Kind::Function => (signature_at(&self.text, self.tokens[name - 1].at.end), None),
            Kind::Type => (None, alias_at(&self.text, self.tokens[name - 1].at.start)),
            _ => (None, None),
        };
        Item {
            kind,
            name: self.str(name).to_owned(),
            is_pub: self.str(start) == "pub",
            at,
            all: self.tokens[start].at.start..self.tokens[end].at.end,
            args,
            body,
            about: self.about(start),
            props,
            of,
        }
    }

    /// The comment right above token `start`.
    fn about(&self, start: usize) -> String {
        let mut lines = vec![];
        let mut below = self.tokens[start].at.start;
        for token in self.tokens[..start].iter().rev() {
            let between = &self.text[token.at.end..below];
            if token.what != What::Comment || between.matches('\n').count() > 1 {
                break;
            }
            let said = &self.text[token.at.clone()];
            // `//!` is about the file.
            let Some(said) = said.strip_prefix("//").filter(|s| !s.starts_with('!')) else {
                break;
            };
            lines.push(said.trim_start_matches('/').trim());
            below = token.at.start;
        }
        lines.reverse();
        lines.join("\n")
    }

    /// Reads what comes after a `use`, from token `i`. Returns the one after its `;`.
    fn import(&mut self, mut i: usize) -> usize {
        // The path before each `{` that's open.
        let mut outer: Vec<Vec<String>> = vec![];
        let mut path: Vec<String> = vec![];
        let mut at = 0..0;
        let mut name = None;
        while i < self.tokens.len() {
            let what = self.tokens[i].what;
            let word = self.str(i).to_owned();
            match what {
                What::Word if matches!(&*word, "pub" | "fn" | "mod" | "use" | "type" | "const") => return i,
                What::Word if word == "as" => {
                    i += 1;
                    name = Some(self.str(i).to_owned());
                }
                What::Word => {
                    at = self.tokens[i].at.clone();
                    path.push(word);
                }
                What::Sign('*') => name = Some("*".into()),
                What::Sign('{') => outer.push(path.clone()),
                What::Sign(',' | '}' | ';') => {
                    let base = outer.last().map_or(0, Vec::len);
                    if path.len() > base || name.is_some() {
                        // `use parts::{self}`
                        if path.last().is_some_and(|l| l == "self") && path.len() > 1 {
                            path.pop();
                        }
                        let name = name.take().or_else(|| path.last().cloned()).unwrap_or_default();
                        self.imports.push(Import {
                            path: path.clone(),
                            name,
                            at: at.clone(),
                        });
                    }
                    if what == What::Sign('}') {
                        outer.pop();
                    }
                    path = outer.last().cloned().unwrap_or_default();
                    if what == What::Sign(';') {
                        return i + 1;
                    }
                }
                _ => {}
            }
            i += 1;
        }
        i
    }

    fn find_locals(&mut self) {
        let mut found = vec![];
        for (number, item) in self.items.iter().enumerate() {
            let is_named = item.props.is_some() && self.is(item.args.start + 1, '{');
            let mut depth = 0;
            for i in item.args.clone().skip(1) {
                // `{ name: Type = default, other }`: the name is the first thing after a `{` or `,`.
                let is_first = matches!(self.tokens[i - 1].what, What::Sign('(' | '{' | ',' | '.'));
                let level = self.tokens[i].depth;
                if depth == 0 {
                    depth = level + usize::from(is_named);
                }
                if self.is_word(i) && is_first && level == depth {
                    found.push(Local {
                        name: self.str(i).to_owned(),
                        at: self.tokens[i].at.clone(),
                        scope: self.tokens[i].at.start..item.all.end,
                        from: if is_named { From::Prop(number) } else { From::Other },
                    });
                }
            }
        }
        for i in 0..self.tokens.len() {
            match self.tokens[i].what {
                What::Word if self.str(i) == "let" => self.pattern(i, &['='], &mut found),
                What::Word if self.str(i) == "for" => self.pattern(i, &[], &mut found),
                What::Sign('|') if self.starts_closure(i) => self.closure(i, &mut found),
                What::Sign('=') if self.is(i + 1, '>') && self.tokens[i].at.end == self.tokens[i + 1].at.start => {
                    self.arm(i, &mut found);
                }
                _ => {}
            }
        }
        self.locals = found;
    }

    /// Whether the `|` at token `i` starts a closure, as no value is before it that it would be an operator of.
    fn starts_closure(&self, i: usize) -> bool {
        let Some(before) = i.checked_sub(1) else { return true };
        match self.tokens[before].what {
            What::Word => matches!(self.str(before), "return" | "async" | "move" | "else" | "in"),
            What::Sign(c) => !matches!(c, ')' | ']' | '}' | '|'),
            _ => false,
        }
    }

    /// The names between `|` and `|`.
    fn closure(&self, open: usize, found: &mut Vec<Local>) {
        let depth = self.tokens[open].depth;
        // `|it| it, …`: up to what comes after its value.
        let close = (open + 1..self.tokens.len()).find(|&i| self.is(i, '|')).unwrap_or(open);
        let is_end = |t: &&Token| t.depth < depth || (t.depth == depth && matches!(t.what, What::Sign(',' | ';')));
        let end = self.tokens[close..]
            .iter()
            .find(is_end)
            .map_or(self.text.len(), |t| t.at.start);
        let mut number = 0;
        let mut part = 0;
        for i in open + 1..self.tokens.len().min(open + 40) {
            let token = &self.tokens[i];
            if token.what == What::Sign('|') || token.at.start >= end {
                return;
            }
            if token.depth == depth && token.what == What::Sign(',') {
                number += 1;
                part = 0;
            } else if token.depth == depth + 1 && token.what == What::Sign(',') {
                part += 1;
            } else if self.is_name(i) {
                let from = match token.depth == depth {
                    true => From::Closure(open, number),
                    false => From::Part(Box::new(From::Closure(open, number)), part),
                };
                found.push(self.local(i, end, from));
            }
        }
    }

    /// The names after the `let` or `for` at token `start`, up to one of `ends`, or to an `in`.
    fn pattern(&self, start: usize, ends: &[char], found: &mut Vec<Local>) {
        let depth = self.tokens[start].depth;
        let limit = self.tokens.len().min(start + 60);
        let end = (start + 1..limit).find(|&i| {
            let token = &self.tokens[i];
            token.depth <= depth
                && match token.what {
                    What::Sign(c) => ends.contains(&c) || c == ';',
                    What::Word => self.str(i) == "in",
                    _ => false,
                }
        });
        let Some(end) = end else { return };
        let names: Vec<usize> = (start + 1..end).filter(|&i| self.is_name(i)).collect();
        // Up to the block of a `for` or an `if let`, or the `;`.
        let has_block = self.str(start) == "for" || matches!(self.str(start.wrapping_sub(1)), "if" | "while");
        let stop = (end + 1..self.tokens.len()).find(|&i| {
            let t = &self.tokens[i];
            t.depth < depth
                || (t.depth == depth && t.what == What::Sign(';'))
                || (has_block && t.depth == depth && t.what == What::Sign('{') && !self.is(i - 1, '#'))
        });
        let stop = stop.unwrap_or(self.tokens.len());
        let scope = match has_block && self.is(stop, '{') {
            true => self.tokens[self.close_of(stop)].at.end,
            false => self.end_of_scope(start),
        };
        let is_one = names.len() == 1 && names[0] == end - 1 && matches!(names[0] - start, 1 | 2);
        let value = match self.str(start) {
            "for" => From::Loop(end + 1..stop),
            _ => From::Let(end + 1..stop),
        };
        let is_inside = matches!(self.str(start + 1), "Some" | "Ok") && names[..] == [start + 3] && end == start + 5;
        // `(a, b)`: the names, and nothing that's taken apart further.
        let is_tuple = self.is(start + 1, '(') && names.iter().all(|&i| self.tokens[i].depth == depth + 1);
        for name in names {
            let from = if is_one {
                value.clone()
            } else if is_inside {
                From::Inside(end + 1..stop)
            } else if is_tuple {
                let commas = (start..name).filter(|&i| self.is(i, ',')).count();
                From::Part(Box::new(value.clone()), commas)
            } else {
                From::Other
            };
            let mut local = self.local(name, scope, from);
            if !has_block {
                // `let n = n + 1;` has the one before it there.
                local.scope.start = self.tokens.get(stop).map_or(self.text.len(), |t| t.at.start);
            }
            found.push(local);
        }
    }

    /// The names before the `=>` at token `arrow`, in a `match`.
    fn arm(&self, arrow: usize, found: &mut Vec<Local>) {
        let depth = self.tokens[arrow].depth;
        let mut start = arrow;
        while let Some(before) = start.checked_sub(1) {
            let token = &self.tokens[before];
            let ends = match token.what {
                _ if token.depth < depth => true,
                What::Sign(',' | ';') => token.depth == depth,
                // The block of the arm before it, if it isn't `#{ name }` in this one.
                What::Sign('}') if token.depth == depth => {
                    let open = (0..before)
                        .rev()
                        .find(|&i| self.tokens[i].depth == depth && self.is(i, '{'));
                    !open.is_some_and(|i| i > 0 && self.is(i - 1, '#'))
                }
                _ => false,
            };
            if ends {
                break;
            }
            start = before;
        }
        let guard = (start..arrow).find(|&i| self.str(i) == "if").unwrap_or(arrow);
        let after = arrow + 2;
        let end = match self.is(after, '{') {
            true => self.tokens[self.close_of(after)].at.end,
            false => {
                let is_end = |t: &&Token| t.depth < depth || (t.depth == depth && t.what == What::Sign(','));
                let end = self.tokens.get(after..).unwrap_or_default().iter().find(is_end);
                end.map_or(self.text.len(), |t| t.at.start)
            }
        };
        // `Some(boat) => …`, of what's between the `match` and its `{`
        let open = (0..start).rev().find(|&i| self.tokens[i].depth < depth);
        let of = open.and_then(|open| {
            let start = (0..open)
                .rev()
                .take(60)
                .find(|&i| self.str(i) == "match" && self.tokens[i].depth == depth - 1)?;
            Some(start + 1..open)
        });
        let is_inside = matches!(self.str(start), "Some" | "Ok") && guard == start + 4;
        for i in (start..guard).filter(|&i| self.is_name(i)) {
            let from = match &of {
                Some(of) if is_inside => From::Inside(of.clone()),
                Some(of) if i == start && guard == start + 1 => From::Let(of.clone()),
                _ => From::Other,
            };
            found.push(self.local(i, end, from));
        }
    }

    fn local(&self, i: usize, end: usize, from: From) -> Local {
        let at = self.tokens[i].at.clone();
        Local {
            name: self.str(i).to_owned(),
            scope: at.start..end,
            at,
            from,
        }
    }

    /// Whether token `i` is a name that a pattern gives: not `Some` of `Some(boat)`, or `name` of `#{ name: n }`.
    fn is_name(&self, i: usize) -> bool {
        let word = self.str(i);
        self.is_word(i)
            && word.starts_with(|c: char| c.is_lowercase() || c == '_')
            && !matches!(word, "mut" | "ref" | "_" | "true" | "false")
            && !self.is(i + 1, ':')
            && !self.is(i + 1, '(')
    }

    /// The variable called `name` at `at`: the innermost one, or where it's declared.
    pub fn variable(&self, name: &str, at: usize) -> Option<&Local> {
        self.variables(at).find(|l| l.name == name)
    }

    /// Those that can be used at `at`, the innermost first.
    pub fn variables(&self, at: usize) -> impl Iterator<Item = &Local> {
        let is_here =
            move |l: &&Local| (l.scope.start <= at && at <= l.scope.end) || (l.at.start <= at && at <= l.at.end);
        self.locals.iter().rev().filter(is_here)
    }

    /// The `use …;` or the like around `at`, which isn't in a function.
    pub fn statement_of(&self, at: usize) -> Range<usize> {
        let here = self.tokens.partition_point(|t| t.at.end <= at);
        let is_end = |i: &usize| self.tokens[*i].depth == 0 && matches!(self.tokens[*i].what, What::Sign(';' | '}'));
        // The `}` of `{a, b}` is as deep as what it's in, and a `;` comes after that one.
        let is_end = |i: &usize| is_end(i) && !self.is(*i + 1, ';');
        let start = (0..here).rev().find(is_end).map_or(0, |i| i + 1);
        let start = (start..here)
            .find(|&i| self.tokens[i].what != What::Comment)
            .unwrap_or(here);
        let end = (here..self.tokens.len()).find(is_end);
        let start = self.tokens.get(start).map_or(at, |t| t.at.start);
        start..end.map_or(self.text.len(), |i| self.tokens[i].at.end)
    }
}
