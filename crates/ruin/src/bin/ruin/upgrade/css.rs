//! Old names in CSS: in a style sheet, a `style` attribute, or a string in code.

use std::ops::Range;

use ruin::style::token::{Tok, Token, tokenize};

use super::controls::{Controls, Kinds};
use super::rules::{Kind, Rule};

/// Something found in a file, at its bytes there.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub span: Range<usize>,
    pub what: What,
}

#[derive(Clone, Debug, PartialEq)]
pub enum What {
    /// What goes there instead.
    Change(String),
    /// What to look at in a change that was made.
    Note(String),
    /// Why it's left to a person, and what to do.
    Left(String),
}

pub struct Css<'a> {
    pub rules: &'a [Rule],
    pub controls: &'a Controls,
    /// Where the text starts in its file.
    pub at: usize,
    /// Whether it's a string in code, which may be a selector or a property's name alone.
    pub in_code: bool,
}

/// What a selector with a part in it becomes.
enum Rewrite {
    Same,
    New { text: String, note: Option<String> },
    Left(Range<usize>, String),
}

impl Css<'_> {
    /// Finds the old names in `text`.
    pub fn find(&self, text: &str, out: &mut Vec<Found>) {
        if !self.rules.iter().any(|r| text.contains(r.old)) {
            return;
        }
        let toks = tokenize(text);
        for (i, t) in toks.iter().enumerate() {
            if let Tok::Ident(name) = t.tok
                // Not a class of that name.
                && (i == 0 || toks[i - 1].tok != Tok::Delim('.'))
                && let Some(r) = self.rule(Kind::Property, name)
            {
                self.found(span(t), What::Change(r.new.into()), out);
            }
        }
        // The kinds of element each open block is for, innermost last.
        let mut open: Vec<Option<Kinds>> = Vec::new();
        // Whether each is for the page itself.
        let mut pages: Vec<bool> = Vec::new();
        let (mut start, mut depth) = (0, 0);
        for i in 0..=toks.len() {
            match toks.get(i).map(|t| t.tok) {
                Some(Tok::LParen | Tok::Function(_) | Tok::LBracket) => depth += 1,
                Some(Tok::RParen | Tok::RBracket) => depth -= 1,
                Some(Tok::LBrace) => {
                    let parent = open.last().copied().flatten();
                    let rule = &toks[start..i];
                    let at_rule = matches!(
                        trim(rule).first(),
                        Some(Token {
                            tok: Tok::AtKeyword(_),
                            ..
                        })
                    );
                    pages.push(if at_rule {
                        pages.last() == Some(&true)
                    } else {
                        split(rule).iter().any(|s| is_page(s))
                    });
                    open.push(self.selectors(text, rule, parent, out));
                    (start, depth) = (i + 1, 0);
                }
                end @ (Some(Tok::RBrace | Tok::Semicolon) | None) if depth <= 0 || end.is_none() => {
                    self.declaration(trim(&toks[start..i]), pages.last() == Some(&true), out);
                    if end == Some(Tok::RBrace) {
                        open.pop();
                        pages.pop();
                    }
                    (start, depth) = (i + 1, 0);
                }
                _ => {}
            }
        }
    }

    fn rule(&self, kind: Kind, name: &str) -> Option<&Rule> {
        self.rules
            .iter()
            .find(|r| r.kind == kind && r.old.eq_ignore_ascii_case(name))
    }

    fn found(&self, span: Range<usize>, what: What, out: &mut Vec<Found>) {
        out.push(Found {
            span: span.start + self.at..span.end + self.at,
            what,
        });
    }

    /// What isn't before a `{`: a declaration, or a string in code that says anything.
    /// `page` is whether it's the page's own.
    fn declaration(&self, toks: &[Token<'_>], page: bool, out: &mut Vec<Found>) {
        let property = match toks {
            [
                Token {
                    tok: Tok::Ident(name), ..
                },
                rest @ ..,
            ] if trim(rest).first().is_some_and(|t| t.tok == Tok::Colon) => *name,
            _ => "",
        };
        for r in self
            .rules
            .iter()
            .filter(|r| page && r.kind == Kind::About && r.old.eq_ignore_ascii_case(property))
        {
            self.found(span(&toks[0]), What::Left(r.new.into()), out);
        }
        for (i, t) in toks.iter().enumerate() {
            match t.tok {
                Tok::Function(name) if property.eq_ignore_ascii_case("display") => {
                    if let Some(r) = self.rule(Kind::Display, name) {
                        self.found(name_span(t), What::Change(r.new.into()), out);
                    }
                }
                Tok::Ident(name) if self.in_code => {
                    let after_colon = i > 0 && toks[i - 1].tok == Tok::Colon;
                    if let Some(r) = self.rule(Kind::Part, name) {
                        let why = format!(
                            "`{}` is `::{}` now. This looks like a selector on its own: see what uses it",
                            r.old, r.new
                        );
                        self.found(span(t), What::Left(why), out);
                    } else if after_colon
                        && i > 1
                        && property.is_empty()
                        && let Some(r) = self.rule(Kind::State, name)
                    {
                        let why = format!("`:{}` is `:{}` now, if this is a selector", r.old, r.new);
                        self.found(span(t), What::Left(why), out);
                    }
                }
                _ => {}
            }
        }
    }

    /// Finds the old names in what's before a `{`, in a block for `parent`, and returns what its own block is for.
    fn selectors(&self, text: &str, toks: &[Token<'_>], parent: Option<Kinds>, out: &mut Vec<Found>) -> Option<Kinds> {
        let toks = trim(toks);
        if let Some(Token {
            tok: Tok::AtKeyword(_), ..
        }) = toks.first()
        {
            for t in toks {
                if let Tok::Ident(name) = t.tok
                    && let Some(r) = self.rule(Kind::Part, name)
                {
                    self.found(
                        span(t),
                        What::Left(format!("write `::{}` for `{}` in this condition", r.new, r.old)),
                        out,
                    );
                }
            }
            return parent;
        }
        let mut kinds = Kinds::NONE;
        for one in split(toks) {
            kinds = kinds | self.controls.kinds(one, parent);
            match self.rewrite(text, one, parent) {
                Rewrite::Same => self.states(one, out),
                Rewrite::New { text: new, note } => {
                    let whole = span(&one[0]).start..span(&one[one.len() - 1]).end;
                    // The other old names in it, which the change would write over.
                    let mut states = Vec::new();
                    Css { at: 0, ..*self }.states(&tokenize(&new), &mut states);
                    self.found(whole.clone(), What::Change(crate::upgrade::apply(&new, &states)), out);
                    if let Some(note) = note {
                        self.found(whole, What::Note(note), out);
                    }
                }
                Rewrite::Left(at, why) => {
                    self.found(at, What::Left(why), out);
                    self.states(one, out);
                }
            }
        }
        Some(kinds)
    }

    /// Pseudo-classes that have another name.
    fn states(&self, toks: &[Token<'_>], out: &mut Vec<Found>) {
        for w in toks.windows(2) {
            if let (Tok::Colon, Tok::Ident(name) | Tok::Function(name)) = (w[0].tok, w[1].tok)
                && let Some(r) = self.rule(Kind::State, name)
            {
                self.found(name_span(&w[1]), What::Change(r.new.into()), out);
            }
        }
    }

    /// One selector of a list, with a part of a control as the pseudo-element it became.
    fn rewrite(&self, text: &str, toks: &[Token<'_>], parent: Option<Kinds>) -> Rewrite {
        let mut depth = 0;
        let mut parts = Vec::new();
        for (i, t) in toks.iter().enumerate() {
            match t.tok {
                Tok::LParen | Tok::Function(_) | Tok::LBracket => depth += 1,
                Tok::RParen | Tok::RBracket => depth -= 1,
                // Not a class of that name, or a pseudo-element.
                Tok::Ident(name) if i == 0 || !matches!(toks[i - 1].tok, Tok::Delim('.') | Tok::Colon) => {
                    parts.extend(self.rule(Kind::Part, name).map(|r| (i, r, depth > 0)));
                }
                _ => {}
            }
        }
        let Some(&(i, r, inside)) = parts.first() else {
            return Rewrite::Same;
        };
        let left = |why: &str| Rewrite::Left(span(&toks[i]), format!("`{}` is `::{}` now, {why}", r.old, r.new));
        if inside {
            return match self.out_of_is(text, toks, parent) {
                Some(new) => new,
                None => left("which CSS doesn't allow in these parentheses: give it a rule of its own"),
            };
        }
        if parts.len() > 1 {
            return left("which can't be in or around another part: name the control instead");
        }
        let tail = &toks[i + 1..];
        // What's in a picker isn't renamed, and only states and other pseudo-elements may follow a pseudo-element.
        let inside = match (tail, trim(tail)) {
            (
                _,
                [
                    Token {
                        tok: Tok::Delim('>'), ..
                    },
                    inside @ ..,
                ],
            ) => trim(inside),
            (
                _,
                [
                    Token {
                        tok: Tok::Delim('+' | '~'),
                        ..
                    },
                    ..,
                ],
            ) => &[],
            (
                [
                    Token {
                        tok: Tok::Whitespace, ..
                    },
                    ..,
                ],
                inside,
            ) => inside,
            _ => &[],
        };
        let holds = r
            .new
            .strip_prefix("picker(")
            .and_then(|n| n.strip_suffix(')'))
            .filter(|_| !inside.is_empty());
        let mut depth = 0;
        let ends = tail.iter().any(|t| {
            match t.tok {
                Tok::LParen | Tok::Function(_) | Tok::LBracket => depth += 1,
                Tok::RParen | Tok::RBracket => depth -= 1,
                Tok::Colon | Tok::Ident(_) => {}
                _ => return depth == 0,
            }
            false
        });
        if holds.is_none() && !tail.is_empty() && (tail[0].tok != Tok::Colon || ends) {
            return left(
                "and only states and `::before` or the like may follow that: select what's in it from the control instead",
            );
        }
        let mut before = trim(&toks[..i]);
        let mut child = false;
        match before.last().map(|t| t.tok) {
            Some(Tok::Delim('>')) => {
                before = trim(&before[..before.len() - 1]);
                child = true;
            }
            Some(Tok::Delim('+' | '~')) => return left("which has nothing beside it"),
            _ => {}
        }
        let head = match before {
            [] => "",
            [first, .., last] => &text[span(first).start..span(last).end],
            [one] => &text[span(one)],
        };
        let tail = tail.last().map_or("", |last| &text[span(&toks[i]).end..span(last).end]);
        let host = match before {
            [] => parent.unwrap_or(Kinds::OTHER),
            _ => self.controls.kinds(before, parent),
        };
        if let Some(tag) = holds {
            let inside = &text[span(&inside[0]).start..span(&inside[inside.len() - 1]).end];
            return match self.in_picker(tag, r, head, host, child, inside) {
                Some(new) => new,
                None => left("on a control, and this is for something else: does it do anything?"),
            };
        }
        let forms = self.forms(r.old, head, host, child);
        if forms.is_empty() {
            return left("on a control, and this is for something else: does it do anything?");
        }
        let text = forms
            .iter()
            .map(|f| format!("{f}{tail}"))
            .collect::<Vec<_>>()
            .join(", ");
        Rewrite::New { text, note: None }
    }

    /// The selectors that are for the same part `old` as `head old` was (`head > old` when it's a `child`), where the last
    /// element `head` names is one of `host`.
    fn forms(&self, old: &str, head: &str, host: Kinds, child: bool) -> Vec<String> {
        let rules: Vec<&Rule> = self
            .rules
            .iter()
            .filter(|r| r.kind == Kind::Part && r.old == old)
            .collect();
        let every = rules.iter().fold(Kinds::NONE, |k, r| k | r.of);
        let ours = self.controls.seen_of(every);
        let form = |at: &str, r: &Rule, among: Kinds| {
            // Another control has a part of the same name now: say whose this is.
            let others = (self.rules.iter()).filter(|o| o.kind == Kind::Part && o.new == r.new && o.of != r.of);
            let others = others.fold(Kinds::NONE, |k, o| k | self.controls.seen_or_unknown(o.of));
            let which = if (others & among).is_empty() {
                ""
            } else {
                r.of.selector()
            };
            // A switch is a checkbox too, but it has no tick, so a tick's rule needs no more.
            format!("{at}{which}::{}", r.new)
        };
        let mut out = Vec::new();
        // On the control itself.
        let itself = if head.is_empty() { "&" } else { head };
        // What the selector itself says goes first: `[role="switch"]` is a switch, also where no page shows one.
        let on = self.controls.seen_of(host & every);
        for r in &rules {
            if !(on & r.of).is_empty() {
                out.push(form(itself, r, host));
            }
        }
        // Somewhere inside.
        if !(host & Kinds::OTHER).is_empty() && !child {
            let around = if head.is_empty() {
                String::new()
            } else {
                format!("{head} ")
            };
            for r in rules.iter().filter(|r| !(r.of & ours).is_empty()) {
                out.push(form(&around, r, Kinds::ALL));
            }
        }
        out
    }

    /// `head picker > inside` (`head > picker > inside` when it's a `child`) from the control, named `tag`, that the
    /// picker of rule `r` is in: `head tag inside`, which counts for as much.
    fn in_picker(&self, tag: &str, r: &Rule, head: &str, host: Kinds, child: bool, inside: &str) -> Option<Rewrite> {
        // A list box has options too, and no picker: it never opens.
        let open = if self.controls.list_boxes() {
            ":where(:open)"
        } else {
            ""
        };
        let around = !(host & Kinds::OTHER).is_empty() && !child;
        let mut out = Vec::new();
        let mut note = None;
        if !(host & r.of).is_empty() {
            let head = if head.is_empty() { "&" } else { head };
            // Where it may be something around the control, or one: here it's the control.
            let is = if around { format!(":is({tag})") } else { String::new() };
            if !around {
                note = Some("this counts for one element less than it did: check that this rule still wins".to_owned());
            }
            out.push(format!("{head}{is}{open} {inside}"));
        }
        if around {
            let space = if head.is_empty() { "" } else { " " };
            out.push(format!("{head}{space}{tag}{open} {inside}"));
        }
        (!out.is_empty()).then(|| Rewrite::New {
            text: out.join(", "),
            note,
        })
    }

    /// `:is(a, part)` as `:is(a), ::part`, when that's the whole selector. What names no pseudo-element stays in it.
    fn out_of_is(&self, text: &str, toks: &[Token<'_>], parent: Option<Kinds>) -> Option<Rewrite> {
        let [Token { tok: Tok::Colon, .. }, is, inside @ .., last] = toks else {
            return None;
        };
        let mut depth = 0;
        let whole = inside.iter().all(|t| {
            match t.tok {
                Tok::LParen | Tok::Function(_) | Tok::LBracket => depth += 1,
                Tok::RParen | Tok::RBracket => depth -= 1,
                _ => {}
            }
            depth >= 0
        });
        if !matches!(is.tok, Tok::Function("is")) || last.tok != Tok::RParen || !whole {
            return None;
        }
        let (mut stay, mut go) = (Vec::new(), Vec::new());
        for one in split(inside) {
            match self.rewrite(text, one, parent) {
                Rewrite::Same => stay.push(text[span(&one[0]).start..span(&one[one.len() - 1]).end].to_owned()),
                Rewrite::New { text, note: None } if !text.contains("::") => stay.push(text),
                Rewrite::New { text, note: None } => go.push(text),
                _ => return None,
            }
        }
        if go.is_empty() {
            return Some(Rewrite::New {
                text: format!(":is({})", stay.join(", ")),
                note: None,
            });
        }
        if !stay.is_empty() {
            go.insert(0, format!(":is({})", stay.join(", ")));
        }
        let note = "a part can't be in `:is()`, so it's beside it now. There it counts for less than the other selectors in it may have lent it: check that this rule still wins";
        Some(Rewrite::New {
            text: go.join(", "),
            note: Some(note.into()),
        })
    }
}

/// Whether a selector is for the page itself: `body`, `html.dark` or `:root`, and nothing in them.
fn is_page(toks: &[Token<'_>]) -> bool {
    let compound = toks
        .rsplit(|t| matches!(t.tok, Tok::Whitespace | Tok::Delim('>' | '+' | '~')))
        .next()
        .unwrap_or(&[]);
    match compound {
        [
            Token {
                tok: Tok::Ident(name), ..
            },
            ..,
        ] => name.eq_ignore_ascii_case("body") || name.eq_ignore_ascii_case("html"),
        [
            Token { tok: Tok::Colon, .. },
            Token {
                tok: Tok::Ident(name), ..
            },
            ..,
        ] => name.eq_ignore_ascii_case("root"),
        _ => false,
    }
}

fn span(t: &Token<'_>) -> Range<usize> {
    t.span.start as usize..t.span.end as usize
}

/// Where a name is, without the `(` of a function.
fn name_span(t: &Token<'_>) -> Range<usize> {
    let s = span(t);
    s.start..s.end - usize::from(matches!(t.tok, Tok::Function(_)))
}

pub fn trim<'t, 'a>(mut toks: &'t [Token<'a>]) -> &'t [Token<'a>] {
    while let [
        Token {
            tok: Tok::Whitespace, ..
        },
        rest @ ..,
    ] = toks
    {
        toks = rest;
    }
    while let [
        rest @ ..,
        Token {
            tok: Tok::Whitespace, ..
        },
    ] = toks
    {
        toks = rest;
    }
    toks
}

/// The parts of a list between its commas, without the empty ones.
pub fn split<'t, 'a>(toks: &'t [Token<'a>]) -> Vec<&'t [Token<'a>]> {
    let mut depth = 0;
    let parts = toks.split(|t| {
        match t.tok {
            Tok::LParen | Tok::Function(_) | Tok::LBracket => depth += 1,
            Tok::RParen | Tok::RBracket => depth -= 1,
            _ => {}
        }
        depth == 0 && t.tok == Tok::Comma
    });
    parts.map(trim).filter(|t| !t.is_empty()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::upgrade::{apply, markup, rules::rules};

    /// `text` with its old names replaced, in a project with the markup `page`, and how many were left.
    fn up(page: &str, text: &str, in_code: bool) -> (String, usize) {
        let rules = rules(crate::upgrade::rules::TESTS, None).unwrap();
        let mut controls = Controls::default();
        markup::controls(page, &mut controls);
        let mut out = Vec::new();
        Css {
            rules: &rules,
            controls: &controls,
            at: 0,
            in_code,
        }
        .find(text, &mut out);
        let left = out.iter().filter(|f| matches!(f.what, What::Left(_))).count();
        (apply(text, &out), left)
    }

    fn all(page: &str, cases: &[(&str, &str)]) {
        for (old, new) in cases {
            assert_eq!(up(page, old, false), (new.to_string(), 0), "{old}");
            assert_eq!(up(page, new, false).0, *new, "again: {new}");
        }
    }

    #[test]
    fn names() {
        all(
            "",
            &[
                // Properties, wherever they're named. Comments and spacing stay.
                (
                    "a { -ruin-curve : 4px; /* -ruin-curve */ color:red }",
                    "a { -ruin-bend : 4px; /* -ruin-curve */ color:red }",
                ),
                (
                    "a { transition: top 1s, -ruin-curve 1s; will-change: -ruin-curve }",
                    "a { transition: top 1s, -ruin-bend 1s; will-change: -ruin-bend }",
                ),
                (
                    "@keyframes k { from { -ruin-curve: 1px } 50% { -ruin-curve: 2px } }",
                    "@keyframes k { from { -ruin-bend: 1px } 50% { -ruin-bend: 2px } }",
                ),
                (".-ruin-curve {}", ".-ruin-curve {}"),
                ("@supports (-ruin-curve: 1px) {}", "@supports (-ruin-bend: 1px) {}"),
                (
                    "a { --my-ruin-curve: 1px; content: \"-ruin-curve\" }",
                    "a { --my-ruin-curve: 1px; content: \"-ruin-curve\" }",
                ),
                // Pseudo-classes, and not what else has their name.
                (
                    ".a:drop, .b:drop(active) .drop {}",
                    ".a:-ruin-drop, .b:-ruin-drop(active) .drop {}",
                ),
                (
                    ".a { &:is(:dragging) { animation: drop 1s } }",
                    ".a { &:is(:-ruin-drag) { animation: drop 1s } }",
                ),
                (
                    "a { display: layout(x); width: layout(x) }",
                    "a { display: -ruin-layout(x); width: layout(x) }",
                ),
            ],
        );
    }

    #[test]
    fn parts_of_controls() {
        all(
            "<div class=row><input class=tick type=checkbox><input class=vol type=range></div>",
            &[
                ("ruin-thumb { width: 1px }", "::-ruin-slider-thumb { width: 1px }"),
                (".tick > ruin-check { width: 1px }", ".tick::checkmark { width: 1px }"),
                (".who > ruin-check { width: 1px }", ".who::checkmark { width: 1px }"),
                ("a, input:focus ruin-thumb {}", "a, input:focus::-ruin-slider-thumb {}"),
                (
                    "[type=\"range\"] ruin-track {}",
                    "[type=\"range\"]::-ruin-slider-track {}",
                ),
                (".row ruin-track:hover {}", ".row ::-ruin-slider-track:hover {}"),
                (".row .tick ruin-check {}", ".row .tick::checkmark {}"),
                (
                    ".vol ruin-thumb:not(:hover, :active)::before {}",
                    ".vol::-ruin-slider-thumb:not(:hover, :active)::before {}",
                ),
                (
                    ".who ruin-track:hover {}",
                    ".who::-ruin-slider-track:hover, .who ::-ruin-slider-track:hover {}",
                ),
                (
                    ".who:drop ruin-check {}",
                    ".who:-ruin-drop::checkmark, .who:-ruin-drop ::checkmark {}",
                ),
                ("select ruin-picker {}", "select::picker(select) {}"),
                // Nested in the rule of one.
                (
                    "input { color: red; > ruin-check { width: 1px } }",
                    "input { color: red; &::checkmark { width: 1px } }",
                ),
                (
                    "input { @media (width > 9px) { ruin-check {} } }",
                    "input { @media (width > 9px) { &::checkmark {} } }",
                ),
                (".row { ruin-check {} }", ".row { ::checkmark {} }"),
                (".tick { &:checked ruin-check {} }", ".tick { &:checked::checkmark {} }"),
                (":is(button, ruin-check, .a b) {}", ":is(button, .a b), ::checkmark {}"),
                // Not the part.
                (".ruin-check {}", ".ruin-check {}"),
                // For something on the page to turn in.
                (
                    "body .stage { perspective: 1px } .body { perspective: 1px }",
                    "body .stage { perspective: 1px } .body { perspective: 1px }",
                ),
            ],
        );
    }

    #[test]
    fn a_switch_has_a_thumb() {
        all(
            "<input class=sw type=checkbox role=switch>",
            &[
                (".sw > ruin-check {}", ".sw::-ruin-slider-thumb {}"),
                (
                    "input[role=\"switch\"]:checked > ruin-check {}",
                    "input[role=\"switch\"]:checked::-ruin-slider-thumb {}",
                ),
            ],
        );
        all(
            "<input class=sw type=checkbox role=switch><input type=checkbox class=tick><input type=range>",
            &[
                (".sw > ruin-check {}", ".sw::-ruin-slider-thumb {}"),
                (".tick > ruin-check {}", ".tick::checkmark {}"),
                (
                    "input[type=checkbox]:not([role=\"switch\"]) > ruin-check {}",
                    "input[type=checkbox]:not([role=\"switch\"])::checkmark {}",
                ),
                // A checkbox that is no switch has no thumb, and a switch no tick, so neither needs more to tell them apart.
                (
                    "input:checked > ruin-check {}",
                    "input:checked::checkmark, input:checked::-ruin-slider-thumb {}",
                ),
                (
                    "input > ruin-check {}",
                    "input::checkmark, input:where([role=\"switch\"])::-ruin-slider-thumb {}",
                ),
                // A slider's thumb, and not a switch's.
                ("ruin-thumb {}", ":where([type=\"range\"])::-ruin-slider-thumb {}"),
                (
                    "input[type=range] ruin-thumb {}",
                    "input[type=range]::-ruin-slider-thumb {}",
                ),
            ],
        );
    }

    /// A page that isn't in the project may have what a selector names.
    #[test]
    fn a_selector_says_more_than_the_pages() {
        all(
            "<input type=checkbox class=tick>",
            &[
                (
                    "input[role=\"switch\"] > ruin-check {}",
                    "input[role=\"switch\"]::-ruin-slider-thumb {}",
                ),
                (
                    "input[role=\"switch\"] { > ruin-check {} }",
                    "input[role=\"switch\"] { &::-ruin-slider-thumb {} }",
                ),
                (
                    "input[type=range] ruin-thumb {}",
                    "input[type=range]::-ruin-slider-thumb {}",
                ),
                ("select > ruin-picker {}", "select::picker(select) {}"),
            ],
        );
    }

    /// Naming one control or several in `:is()`, and top-level rules, as Ruin's own native looks have them.
    #[test]
    fn a_list_of_controls() {
        all(
            "",
            &[
                (
                    ":is(input[role=\"switch\"]:hover, .a > input[role=\"switch\"]) > ruin-check {}",
                    ":is(input[role=\"switch\"]:hover, .a > input[role=\"switch\"])::-ruin-slider-thumb {}",
                ),
                (
                    "@media print { :is(input, ruin-check) {} }",
                    "@media print { :is(input), ::checkmark, :where([role=\"switch\"])::-ruin-slider-thumb {} }",
                ),
            ],
        );
    }

    /// The options keep their names, and are the control's.
    #[test]
    fn what_a_picker_holds() {
        all(
            "<div class=row><select class=size><option>1</select></div>",
            &[
                ("ruin-picker > ruin-option.active {}", "select ruin-option.active {}"),
                (
                    "ruin-picker ruin-option:hover::before {}",
                    "select ruin-option:hover::before {}",
                ),
                (".row ruin-picker>ruin-option {}", ".row select ruin-option {}"),
                (
                    ".who ruin-picker > ruin-option {}",
                    ".who:is(select) ruin-option, .who select ruin-option {}",
                ),
                (".row { ruin-picker > ruin-group {} }", ".row { select ruin-group {} }"),
                (".size > ruin-picker > ruin-option {}", ".size ruin-option {}"),
                ("select { ruin-picker > ruin-option {} }", "select { & ruin-option {} }"),
                (
                    ":is(ruin-option:hover, ruin-picker > ruin-option.active) {}",
                    ":is(ruin-option:hover, select ruin-option.active) {}",
                ),
            ],
        );
        // Not a list box's options, where there is one.
        for page in [
            "<select multiple></select>",
            "<select size=3></select>",
            "<select size=1></select><select size=2></select>",
            "",
        ] {
            all(
                page,
                &[(
                    "ruin-picker > ruin-option.active {}",
                    "select:where(:open) ruin-option.active {}",
                )],
            );
        }
        all(
            "<select size=1></select>",
            &[("ruin-picker > ruin-option {}", "select ruin-option {}")],
        );
    }

    #[test]
    fn leaves_what_it_cant_tell() {
        for (text, in_code) in [
            // No control has it there.
            ("p > ruin-check {}", false),
            ("a :is(button, ruin-check) {}", false),
            ("ruin-check + a {}", false),
            ("a + ruin-check {}", false),
            ("ruin-check.big {}", false),
            ("ruin-picker + ruin-option {}", false),
            ("ruin-picker:hover > ruin-option {}", false),
            ("p > ruin-picker > ruin-option {}", false),
            ("ruin-track > ruin-thumb {}", false),
            ("@supports selector(ruin-check) {}", false),
            ("html, body.dark { margin: 0; perspective: 1px }", false),
            (":root { @media (width > 9px) { perspective: 1px } }", false),
            ("ruin-check", true),
            (".a:drop", true),
        ] {
            assert_eq!(up("", text, in_code), (text.to_string(), 1), "{text}");
        }
    }
}
