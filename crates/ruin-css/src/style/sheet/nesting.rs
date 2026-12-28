//! CSS nesting: style rules inside style rules, and `@media`, `@container`, `@supports`, `@starting-style`, `@-ruin-exit-style` and `@layer` blocks in them,
//! rewritten as the flat rules a sheet without nesting would have before the sheet is read. A nested selector's
//! `&` is its parent's selector list as `:is()`, which gives it the specificity CSS gives it; a nested selector
//! without one is a descendant of the parent (`& .child`), or relative to it (`> .child` is `& > .child`).
//! Declarations after a nested rule stay after it, in a rule of their own.

use std::ops::Range;

use crate::dom::{Diagnostic, SourceId, Span};

use super::{at_rule_header_end, matching_brace, skip_statement, unclosed_rule};
use crate::style::token::{Tok, Token, lowercase};

/// How deep rules may nest: each level's selector holds its parent's, and `:is()` nests no deeper.
const DEPTH: u32 = 30;

/// How many tokens a nested rule's selector may grow to with its parents': each `&` copies them.
const SELECTOR_TOKENS: usize = 4096;

/// `toks` with nested rules flattened; `toks` itself when nothing nests.
pub(super) fn flatten<'a>(
    toks: Vec<Token<'a>>,
    source: SourceId,
    base: u32,
    diags: &mut Vec<Diagnostic>,
) -> Vec<Token<'a>> {
    if !nests(&toks) {
        return toks;
    }
    let mut out = Vec::with_capacity(toks.len() * 2);
    let mut flat = Flattener {
        toks: &toks,
        out: &mut out,
        source,
        base,
        diags,
    };
    flat.rule_list();
    out
}

/// What a block holds.
#[derive(Clone, Copy, PartialEq)]
enum Block {
    /// Rules: the sheet, and `@media`, `@container`, `@supports`, `@starting-style`, `@-ruin-exit-style` and `@layer` blocks.
    Rules,
    /// A style rule's declarations.
    Style,
    /// Anything else (`@keyframes`, `@font-face`), left as it is.
    Other,
}

/// Whether an at-rule's block holds rules.
fn groups(name: &str) -> bool {
    matches!(
        lowercase(name).as_str(),
        "media" | "container" | "supports" | "layer" | "starting-style" | "-ruin-exit-style"
    )
}

/// Whether any style rule of `toks` has a block inside it: a quick look before anything is rewritten.
fn nests(toks: &[Token<'_>]) -> bool {
    let mut blocks: Vec<Block> = Vec::new();
    let mut statement: Option<usize> = None;
    for (i, t) in toks.iter().enumerate() {
        match t.tok {
            Tok::LBrace => {
                let kind = match blocks.last().copied().unwrap_or(Block::Rules) {
                    Block::Style => return true,
                    Block::Other => Block::Other,
                    Block::Rules => match statement.map(|s| toks[s].tok) {
                        Some(Tok::AtKeyword(name)) if groups(name) => Block::Rules,
                        Some(Tok::AtKeyword(_)) => Block::Other,
                        _ => Block::Style,
                    },
                };
                blocks.push(kind);
                statement = None;
            }
            Tok::RBrace => {
                blocks.pop();
                statement = None;
            }
            Tok::Semicolon => statement = None,
            Tok::Whitespace => {}
            _ => {
                if statement.is_none() {
                    statement = Some(i);
                }
            }
        }
    }
    false
}

/// A style rule being flattened: its selector, resolved against its parents', the at-rules it's inside since the
/// outermost style rule, and the part of its block still to read.
struct Frame<'a> {
    selector: Vec<Token<'a>>,
    /// Each wrapping at-rule: its keyword, its `{` and its `}`, as indexes into the tokens.
    wrappers: Vec<(usize, usize, usize)>,
    at: usize,
    end: usize,
    depth: u32,
}

struct Flattener<'t, 'a> {
    toks: &'t [Token<'a>],
    out: &'t mut Vec<Token<'a>>,
    source: SourceId,
    base: u32,
    diags: &'t mut Vec<Diagnostic>,
}

impl<'a> Flattener<'_, 'a> {
    /// Copies the sheet's rule lists, flattening each style rule.
    fn rule_list(&mut self) {
        let toks = self.toks;
        // The `}` of each group block being copied, and the end of the list around it.
        let mut stack: Vec<(usize, usize)> = Vec::new();
        let mut limit = toks.len();
        let mut i = 0;
        loop {
            if i >= limit {
                let Some((close, outer)) = stack.pop() else {
                    break;
                };
                if close < toks.len() {
                    self.out.push(toks[close]);
                }
                i = close + 1;
                limit = outer;
                continue;
            }
            match toks[i].tok {
                Tok::Whitespace | Tok::Semicolon | Tok::RBrace => {
                    self.out.push(toks[i]);
                    i += 1;
                }
                Tok::AtKeyword(name) => {
                    let open = at_rule_header_end(&toks[..limit], i);
                    if groups(name) && open < limit && toks[open].tok == Tok::LBrace {
                        let close = matching_brace(&toks[..limit], open);
                        self.out.extend_from_slice(&toks[i..=open]);
                        stack.push((close, limit));
                        limit = close.min(limit);
                        i = open + 1;
                    } else {
                        let end = skip_statement(&toks[..limit], i).min(limit);
                        self.out.extend_from_slice(&toks[i..end]);
                        i = end;
                    }
                }
                _ => {
                    let Some(open) = (i..limit).find(|&k| toks[k].tok == Tok::LBrace) else {
                        self.out.extend_from_slice(&toks[i..limit]);
                        i = limit;
                        continue;
                    };
                    let close = matching_brace(&toks[..limit], open).min(limit);
                    if !toks[open + 1..close].iter().any(|t| t.tok == Tok::LBrace) {
                        // Nothing nests in it: as written, so the sheet reads it as it would without nesting.
                        let end = (close + 1).min(limit);
                        self.out.extend_from_slice(&toks[i..end]);
                        i = end;
                        continue;
                    }
                    if close == limit {
                        self.unclosed(open);
                    }
                    let selector = trim(&toks[i..open]).to_vec();
                    self.style_rule(Frame {
                        selector,
                        wrappers: Vec::new(),
                        at: open + 1,
                        end: close,
                        depth: 0,
                    });
                    i = close + 1;
                }
            }
        }
    }

    /// Writes a style rule and every rule nested in it, in order, as flat rules.
    fn style_rule(&mut self, top: Frame<'a>) {
        let toks = self.toks;
        let mut frames = vec![top];
        // The declarations of the innermost frame read since its last nested rule.
        let mut group: Option<Range<usize>> = None;
        while let Some(frame) = frames.last_mut() {
            if frame.at >= frame.end {
                let frame = frames.pop().unwrap();
                self.declarations(&frame, group.take());
                continue;
            }
            let (prelude, open, close) = match item(toks, frame.at, frame.end) {
                Item::Declaration(r) => {
                    frame.at = r.end;
                    group = Some(group.map_or(r.clone(), |g| g.start..r.end));
                    continue;
                }
                Item::Rule { prelude, open, close } => (prelude, open, close),
            };
            if close == frame.end {
                self.unclosed(open);
            }
            frame.at = close + 1;
            let frame = frames.last().unwrap();
            self.declarations(frame, group.take());
            if frame.depth >= DEPTH {
                self.diags.push(
                    Diagnostic::error(
                        "nesting-too-deep",
                        self.source,
                        toks[prelude.start].span.offset(self.base),
                        format!("rules nest {DEPTH} deep at most; this one is ignored"),
                    )
                    .with_help("move it out a level"),
                );
                continue;
            }
            let child = match toks[prelude.start].tok {
                Tok::AtKeyword(name) if groups(name) && !anonymous_layer(&toks[prelude.clone()]) => {
                    let mut wrappers = frame.wrappers.clone();
                    wrappers.push((prelude.start, open, close));
                    Frame {
                        selector: frame.selector.clone(),
                        wrappers,
                        at: open + 1,
                        end: close,
                        depth: frame.depth + 1,
                    }
                }
                Tok::AtKeyword(name) => {
                    self.diags.push(
                        Diagnostic::error(
                            "invalid-nested-at-rule",
                            self.source,
                            toks[prelude.start].span.offset(self.base),
                            format!("`@{name}` can't nest in a style rule; it's ignored"),
                        )
                        .with_help(
                            "nest `@media`, `@container`, `@supports`, `@starting-style`, `@-ruin-exit-style` or a named `@layer`, or move it to the top level",
                        ),
                    );
                    continue;
                }
                _ => {
                    let Some(selector) = resolve(trim(&toks[prelude.clone()]), &frame.selector) else {
                        self.diags.push(
                            Diagnostic::error(
                                "nested-selector-too-long",
                                self.source,
                                toks[prelude.start].span.offset(self.base),
                                format!(
                                    "with its parents' selectors this one is over {SELECTOR_TOKENS} tokens; it's ignored"
                                ),
                            )
                            .with_help("use fewer `&`, or a class of its own"),
                        );
                        continue;
                    };
                    Frame {
                        selector,
                        wrappers: frame.wrappers.clone(),
                        at: open + 1,
                        end: close,
                        depth: frame.depth + 1,
                    }
                }
            };
            frames.push(child);
        }
    }

    /// Reports the `{` at `open`, which has no `}`. The flat rules written for its block each have one, so the sheet
    /// can't tell once they're read.
    fn unclosed(&mut self, open: usize) {
        let span = self.toks[open].span.offset(self.base);
        self.diags.push(unclosed_rule(self.source, span));
    }

    /// Writes `frame`'s declarations in `group` as a rule of its selector, inside its wrapping at-rules.
    fn declarations(&mut self, frame: &Frame<'a>, group: Option<Range<usize>>) {
        let toks = self.toks;
        let Some(group) = group else { return };
        let body = &toks[group];
        if body.iter().all(|t| matches!(t.tok, Tok::Whitespace | Tok::Semicolon)) {
            return;
        }
        let first = body[0].span;
        let last = body[body.len() - 1].span;
        for &(keyword, open, _) in &frame.wrappers {
            self.out.extend_from_slice(&toks[keyword..=open]);
        }
        self.out.extend_from_slice(&frame.selector);
        self.out.push(synthetic(Tok::LBrace, first));
        self.out.extend_from_slice(body);
        self.out.push(synthetic(Tok::RBrace, last));
        for &(_, _, close) in frame.wrappers.iter().rev() {
            let span = toks.get(close).map_or(last, |t| t.span);
            self.out.push(synthetic(Tok::RBrace, span));
        }
    }
}

/// One item of a style rule's block.
enum Item {
    /// Declarations up to and including a `;`, or to the end of the block.
    Declaration(Range<usize>),
    /// A nested rule: its prelude (a selector, or an at-keyword and its query), `{` and `}`.
    Rule {
        prelude: Range<usize>,
        open: usize,
        close: usize,
    },
}

/// The item of the block ending at `end` that starts at `at`. One with a `{ }` block before its `;` is a nested
/// rule, unless it sets a custom property, whose value may hold blocks.
fn item(toks: &[Token<'_>], at: usize, end: usize) -> Item {
    let custom = {
        let mut t = toks[at..end].iter().filter(|t| t.tok != Tok::Whitespace);
        matches!(t.next().map(|t| t.tok), Some(Tok::Ident(n)) if n.starts_with("--"))
            && matches!(t.next().map(|t| t.tok), Some(Tok::Colon))
    };
    let mut depth = 0i32;
    for k in at..end {
        match toks[k].tok {
            Tok::Semicolon if depth <= 0 => return Item::Declaration(at..k + 1),
            Tok::LBrace if depth <= 0 && !custom => {
                let close = matching_brace(&toks[..end], k).min(end);
                let start = (at..k).find(|&j| toks[j].tok != Tok::Whitespace).unwrap_or(k);
                return Item::Rule {
                    prelude: start..k,
                    open: k,
                    close,
                };
            }
            Tok::LParen | Tok::Function(_) | Tok::LBracket | Tok::LBrace => depth += 1,
            Tok::RParen | Tok::RBracket | Tok::RBrace => depth -= 1,
            _ => {}
        }
    }
    Item::Declaration(at..end)
}

/// Whether an at-rule prelude is `@layer` without a name, which would make a new layer each time it's written.
fn anonymous_layer(prelude: &[Token<'_>]) -> bool {
    matches!(prelude[0].tok, Tok::AtKeyword(n) if lowercase(n) == "layer")
        && prelude[1..].iter().all(|t| t.tok == Tok::Whitespace)
}

/// The selector list of a rule nested in one of selector list `parent`, from what it's written as: each `&` is the
/// parent, and a selector without one is relative to it. `None` when it would be over [`SELECTOR_TOKENS`] long.
fn resolve<'a>(nested: &[Token<'a>], parent: &[Token<'a>]) -> Option<Vec<Token<'a>>> {
    let single = top_level(parent, |t| t == Tok::Comma).is_none();
    let mut out = Vec::new();
    let mut parts = Vec::new();
    let mut from = 0;
    while let Some(k) = top_level(&nested[from..], |t| t == Tok::Comma) {
        parts.push(&nested[from..from + k]);
        from += k + 1;
    }
    parts.push(&nested[from..]);
    for (n, part) in parts.into_iter().enumerate() {
        let part = trim(part);
        let Some(first) = part.first() else { continue };
        if n > 0 {
            out.push(synthetic(Tok::Comma, first.span));
        }
        let amps = part.iter().filter(|t| t.tok == Tok::Delim('&')).count();
        if amps == 0 {
            // Relative to the parent: `.child` is `& .child`, and `> .child` is `& > .child`.
            parent_ref(&mut out, parent, single, first.span);
            out.push(synthetic(Tok::Whitespace, first.span));
            out.extend_from_slice(part);
            continue;
        }
        for (k, t) in part.iter().enumerate() {
            if t.tok != Tok::Delim('&') {
                out.push(*t);
            } else if k == 0 && amps == 1 {
                // Leading the selector, the parent itself is the same as `:is()` of it.
                parent_ref(&mut out, parent, single, t.span);
            } else {
                is(&mut out, parent, t.span);
            }
            if out.len() > SELECTOR_TOKENS {
                return None;
            }
        }
        if out.len() > SELECTOR_TOKENS {
            return None;
        }
    }
    Some(out)
}

/// Writes the parent selector where it leads a selector: itself when it's one selector, otherwise `:is()` of it.
fn parent_ref<'a>(out: &mut Vec<Token<'a>>, parent: &[Token<'a>], single: bool, span: Span) {
    if single {
        out.extend_from_slice(parent);
    } else {
        is(out, parent, span);
    }
}

/// Writes `:is(parent)`.
fn is<'a>(out: &mut Vec<Token<'a>>, parent: &[Token<'a>], span: Span) {
    out.push(synthetic(Tok::Colon, span));
    out.push(synthetic(Tok::Function("is"), span));
    out.extend_from_slice(parent);
    out.push(synthetic(Tok::RParen, span));
}

/// The index of the first token of `toks` outside any parentheses or brackets for which `test` holds.
fn top_level(toks: &[Token<'_>], test: impl Fn(Tok<'_>) -> bool) -> Option<usize> {
    let mut depth = 0i32;
    for (k, t) in toks.iter().enumerate() {
        match t.tok {
            Tok::LParen | Tok::Function(_) | Tok::LBracket => depth += 1,
            Tok::RParen | Tok::RBracket => depth -= 1,
            tok if depth == 0 && test(tok) => return Some(k),
            _ => {}
        }
    }
    None
}

fn trim<'t, 'a>(mut toks: &'t [Token<'a>]) -> &'t [Token<'a>] {
    while toks.first().is_some_and(|t| t.tok == Tok::Whitespace) {
        toks = &toks[1..];
    }
    while toks.last().is_some_and(|t| t.tok == Tok::Whitespace) {
        toks = &toks[..toks.len() - 1];
    }
    toks
}

/// A token written by the flattening, reported at `span`.
fn synthetic(tok: Tok<'_>, span: Span) -> Token<'_> {
    Token {
        tok,
        span,
        integer: None,
    }
}

#[cfg(test)]
mod tests;
