//! CSS nesting: style rules inside style rules, and `@media`, `@container`, `@supports`, `@starting-style`, `@-ruin-exit-style` and `@layer` blocks in them,
//! rewritten as the flat rules a sheet without nesting would have before the sheet is read. A nested selector's
//! `&` is its parent's selector list as `:is()`, which gives it the specificity CSS gives it; a nested selector
//! without one is a descendant of the parent (`& .child`), or relative to it (`> .child` is `& > .child`).
//! Declarations after a nested rule stay after it, in a rule of their own.
//!
//! What's in an `@scope` nests in its scope's root the same way: `&` there is `:where(:scope)`, and a selector with
//! neither `&` nor `:scope` is of the root's descendants.

use std::ops::Range;
use std::rc::Rc;

use crate::dom::{Diagnostic, SourceId, Span};

use super::blocks::{closed, unclosed_bracket};
use super::{at_rule_header_end, declaration_end, matching_brace, prelude_end, skip_statement, unclosed_rule};
use crate::style::token::{COMMENT_MARK, Tok, Token, lowercase, name_eq};

/// How deep rules may nest: each level's selector holds its parent's, and `:is()` nests no deeper.
const DEPTH: u32 = 30;

/// How many tokens one selector may grow to where it has its parents' more than once: each `&` copies them.
const SELECTOR_TOKENS: usize = 4096;

/// How many a nested rule's whole list of selectors may, each with its parents' once: a list of 100 in a list of 100.
const LIST_TOKENS: usize = 1 << 17;

/// How many a sheet's nested rules may have in their selectors together, as they're worked out and as they're written: each
/// repeats its parents'.
const SHEET_TOKENS: usize = 1 << 22;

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
        left: SHEET_TOKENS,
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

/// Whether an at-rule is `@scope`.
fn is_scope(name: &str) -> bool {
    lowercase(name) == "scope"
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
                        Some(Tok::AtKeyword(name)) if is_scope(name) => return true,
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
    /// Each wrapping at-rule: what's written from its keyword to its `{`, and the index of its `}` in the tokens.
    wrappers: Vec<(Rc<[Token<'a>]>, usize)>,
    /// Whether it's an `@scope`'s, rather than a style rule's.
    scoped: bool,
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
    /// What's left of [`SHEET_TOKENS`]: nothing once the rest was reported.
    left: usize,
}

impl<'a> Flattener<'_, 'a> {
    /// Copies the sheet's rule lists, flattening each style rule.
    fn rule_list(&mut self) {
        let toks = self.toks;
        // The `}` of each group block being copied, and the end of the list around it.
        let mut stack: Vec<(usize, usize, bool)> = Vec::new();
        // Whether it's in an `@scope`, where declarations can be too.
        let mut scoped = false;
        let mut limit = toks.len();
        let mut i = 0;
        loop {
            if i >= limit {
                let Some((close, outer, outside)) = stack.pop() else {
                    break;
                };
                if close < toks.len() {
                    self.out.push(toks[close]);
                }
                i = close + 1;
                limit = outer;
                scoped = outside;
                continue;
            }
            match toks[i].tok {
                Tok::Whitespace => {
                    self.out.push(toks[i]);
                    i += 1;
                }
                // Between a sheet's rules they're the start of the next one, which is ignored with them.
                Tok::Semicolon | Tok::RBrace if !stack.is_empty() => {
                    self.out.push(toks[i]);
                    i += 1;
                }
                Tok::Semicolon | Tok::RBrace => {
                    let open = prelude_end(toks, i, true);
                    let end = (matching_brace(toks, open.min(toks.len() - 1)) + 1).min(toks.len());
                    self.out.extend_from_slice(&toks[i..end]);
                    i = end;
                }
                COMMENT_MARK if stack.is_empty() => i += 1,
                Tok::AtKeyword(name) => {
                    let open = at_rule_header_end(&toks[..limit], i);
                    if groups(name) && open < limit && matches!(toks[open].tok, Tok::LBrace) {
                        let close = matching_brace(&toks[..limit], open);
                        self.out.extend_from_slice(&toks[i..=open]);
                        stack.push((close, limit, scoped));
                        limit = close.min(limit);
                        i = open + 1;
                    } else if is_scope(name) && open < limit && matches!(toks[open].tok, Tok::LBrace) {
                        let close = matching_brace(&toks[..limit], open);
                        let outer = scoped.then(|| root(toks[i].span));
                        self.out.extend(scope_header(&toks[i..=open], outer.as_deref(), scoped));
                        stack.push((close, limit, scoped));
                        limit = close.min(limit);
                        i = open + 1;
                        scoped = true;
                    } else {
                        let end = skip_statement(&toks[..limit], i).min(limit);
                        self.out.extend_from_slice(&toks[i..end]);
                        i = end;
                    }
                }
                _ if scoped => match item(toks, i, limit) {
                    Item::Declaration(r) => {
                        let selector = root(toks[i].span);
                        i = r.end;
                        self.rule(&selector, &toks[r]);
                    }
                    Item::Rule { prelude, open, close } => {
                        if close == limit {
                            self.unclosed(open);
                        }
                        i = close + 1;
                        if let Some(selector) = self.resolve(&prelude, &root(toks[prelude.start].span), true) {
                            self.style_rule(Frame {
                                selector,
                                wrappers: Vec::new(),
                                scoped: false,
                                at: open + 1,
                                end: close,
                                depth: 0,
                            });
                        }
                    }
                },
                _ => {
                    let open = prelude_end(&toks[..limit], i, stack.is_empty());
                    if open >= limit || !matches!(toks[open].tok, Tok::LBrace) {
                        let end = (open + 1).min(limit);
                        self.out.extend_from_slice(&toks[i..end]);
                        i = end;
                        continue;
                    }
                    let close = matching_brace(&toks[..limit], open).min(limit);
                    if !toks[open + 1..close].iter().any(|t| matches!(t.tok, Tok::LBrace)) {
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
                        scoped: false,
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
                    wrappers.push((toks[prelude.start..=open].into(), close));
                    Frame {
                        selector: frame.selector.clone(),
                        wrappers,
                        scoped: frame.scoped,
                        at: open + 1,
                        end: close,
                        depth: frame.depth + 1,
                    }
                }
                Tok::AtKeyword(name) if is_scope(name) => {
                    let mut wrappers = frame.wrappers.clone();
                    let header = scope_header(&toks[prelude.start..=open], Some(&frame.selector), frame.scoped);
                    wrappers.push((header.into(), close));
                    Frame {
                        selector: root(toks[prelude.start].span),
                        wrappers,
                        scoped: true,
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
                            "nest `@media`, `@container`, `@supports`, `@scope`, `@starting-style`, `@-ruin-exit-style` or a named `@layer`, or move it to the top level",
                        ),
                    );
                    continue;
                }
                _ => {
                    let (parent, scoped) = (frame.selector.clone(), frame.scoped);
                    let Some(selector) = self.resolve(&prelude, &parent, scoped) else {
                        continue;
                    };
                    let frame = frames.last().unwrap();
                    Frame {
                        selector,
                        wrappers: frame.wrappers.clone(),
                        scoped: false,
                        at: open + 1,
                        end: close,
                        depth: frame.depth + 1,
                    }
                }
            };
            frames.push(child);
        }
    }

    /// Takes `n` tokens of those that nested selectors may have together. Where they're out, what nests from `at` on is
    /// ignored, which is reported once.
    fn take(&mut self, n: usize, at: Span) -> bool {
        if self.left > 0 && n >= self.left {
            self.diags.push(
                Diagnostic::error(
                    "nested-selector-too-long",
                    self.source,
                    at.offset(self.base),
                    format!("with their parents' selectors, nested rules have over {SHEET_TOKENS} tokens by here; those after it are ignored"),
                )
                .with_help("nest them in shorter lists of selectors, or a class of their own"),
            );
        }
        self.left = self.left.saturating_sub(n);
        self.left > 0
    }

    /// [`resolve`] of the rule with prelude `prelude`, reporting one that's too long.
    fn resolve(&mut self, prelude: &Range<usize>, parent: &[Token<'a>], scoped: bool) -> Option<Vec<Token<'a>>> {
        let toks = self.toks;
        if self.left == 0 {
            return None;
        }
        let found = resolve(trim(&toks[prelude.clone()]), parent, scoped);
        if let Some(found) = found {
            return self.take(found.len(), toks[prelude.start].span).then_some(found);
        }
        self.diags.push(
            Diagnostic::error(
                "nested-selector-too-long",
                self.source,
                toks[prelude.start].span.offset(self.base),
                "with its parents' selectors this one is too long; it's ignored",
            )
            .with_help("use fewer `&`, shorter lists of selectors, or a class of its own"),
        );
        None
    }

    /// Writes a rule of `selector`'s with the declarations `body`, if it has any.
    fn rule(&mut self, selector: &[Token<'a>], body: &[Token<'a>]) {
        if body.iter().all(|t| matches!(t.tok, Tok::Whitespace | Tok::Semicolon)) {
            return;
        }
        if !self.take(selector.len(), body[0].span) {
            return;
        }
        self.out.extend_from_slice(selector);
        self.out.push(synthetic(Tok::LBrace, body[0].span));
        match closed(body) {
            // Else the rule would end inside its last declaration.
            Some((whole, open)) => {
                let at = open.span.offset(self.base);
                self.diags.push(unclosed_bracket(self.source, open.tok, at));
                self.out.extend(whole);
            }
            None => self.out.extend_from_slice(body),
        }
        self.out.push(synthetic(Tok::RBrace, body[body.len() - 1].span));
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
        let last = body[body.len() - 1].span;
        for (header, _) in &frame.wrappers {
            self.out.extend_from_slice(header);
        }
        self.rule(&frame.selector, body);
        for &(_, close) in frame.wrappers.iter().rev() {
            let span = toks.get(close).map_or(last, |t| t.span);
            self.out.push(synthetic(Tok::RBrace, span));
        }
    }
}

/// The selector an `@scope`'s own declarations are of, and what `&` is there: `:where(:scope)`.
fn root<'a>(span: Span) -> Vec<Token<'a>> {
    [
        Tok::Colon,
        Tok::Function("where"),
        Tok::Colon,
        Tok::Ident("scope"),
        Tok::RParen,
    ]
    .map(|tok| synthetic(tok, span))
    .into()
}

/// An `@scope`'s `header`, from its keyword to its `{`, with its selectors as they're matched: where it starts is
/// relative to `parent`, what it's nested in (another scope when `scoped`), and where it ends to its own root.
fn scope_header<'a>(header: &[Token<'a>], parent: Option<&[Token<'a>]>, scoped: bool) -> Vec<Token<'a>> {
    let mut out = Vec::with_capacity(header.len());
    let mut i = 0;
    let mut ending = false;
    while i < header.len() {
        out.push(header[i]);
        if matches!(header[i].tok, Tok::Ident(w) if lowercase(w) == "to") {
            ending = true;
        }
        if matches!(header[i].tok, Tok::LParen)
            && let Some(n) = top_level(&header[i + 1..], |t| matches!(t, Tok::RParen))
        {
            let list = trim(&header[i + 1..i + 1 + n]);
            let own = root(header[i].span);
            let resolved = match parent {
                _ if ending => resolve(list, &own, true),
                Some(parent) => resolve(list, parent, scoped),
                None => None,
            };
            // One that's too long is as it's written, and an error where it has an `&`.
            out.extend(resolved.unwrap_or_else(|| list.to_vec()));
            i += n;
        }
        i += 1;
    }
    out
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
        let mut t = toks[at..end].iter().filter(|t| !matches!(t.tok, Tok::Whitespace));
        matches!(t.next().map(|t| t.tok), Some(Tok::Ident(n)) if n.starts_with("--"))
            && matches!(t.next().map(|t| t.tok), Some(Tok::Colon))
    };
    let ends = match custom {
        true => declaration_end(&toks[..end], at),
        false => prelude_end(&toks[..end], at, false),
    };
    if ends < end && matches!(toks[ends].tok, Tok::LBrace) {
        return Item::Rule {
            prelude: (at..ends)
                .find(|&j| !matches!(toks[j].tok, Tok::Whitespace))
                .unwrap_or(ends)..ends,
            open: ends,
            close: matching_brace(&toks[..end], ends).min(end),
        };
    }
    Item::Declaration(at..(ends + 1).min(end))
}

/// Whether an at-rule prelude is `@layer` without a name, which would make a new layer each time it's written.
fn anonymous_layer(prelude: &[Token<'_>]) -> bool {
    matches!(prelude[0].tok, Tok::AtKeyword(n) if lowercase(n) == "layer")
        && prelude[1..].iter().all(|t| matches!(t.tok, Tok::Whitespace))
}

/// The selector list of a rule nested in one of selector list `parent`, from what it's written as: each `&` is the
/// parent, and a selector without one is relative to it; directly in an `@scope` (`scoped`), one with a `:scope` says
/// itself where that is. `None` when it would be over [`LIST_TOKENS`] long, or one selector of it over [`SELECTOR_TOKENS`]
/// that has the parent more than once.
fn resolve<'a>(nested: &[Token<'a>], parent: &[Token<'a>], scoped: bool) -> Option<Vec<Token<'a>>> {
    let single = top_level(parent, |t| matches!(t, Tok::Comma)).is_none();
    let mut out = Vec::new();
    let mut parts = Vec::new();
    let mut from = 0;
    while let Some(k) = top_level(&nested[from..], |t| matches!(t, Tok::Comma)) {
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
        let start = out.len();
        let amps = part.iter().filter(|t| t.tok == Tok::Delim('&')).count();
        let leads = matches!(first.tok, Tok::Delim('>' | '+' | '~'));
        let placed = scoped
            && !leads
            && part
                .windows(2)
                .any(|t| matches!(t[0].tok, Tok::Colon) && matches!(t[1].tok, Tok::Ident(n) if name_eq(n, "scope")));
        if placed && amps == 0 {
            out.extend_from_slice(part);
            continue;
        }
        if amps == 0 {
            // Relative to the parent: `.child` is `& .child`, and `> .child` is `& > .child`.
            parent_ref(&mut out, parent, single, first.span);
            out.push(synthetic(Tok::Whitespace, first.span));
            out.extend_from_slice(part);
            if out.len() > LIST_TOKENS {
                return None;
            }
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
            if out.len() > LIST_TOKENS || amps > 1 && out.len() - start > SELECTOR_TOKENS {
                return None;
            }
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
            tok if depth == 0 && test(tok) => return Some(k),
            Tok::LParen | Tok::Function(_) | Tok::LBracket => depth += 1,
            Tok::RParen | Tok::RBracket => depth -= 1,
            _ => {}
        }
    }
    None
}

fn trim<'t, 'a>(mut toks: &'t [Token<'a>]) -> &'t [Token<'a>] {
    while toks.first().is_some_and(|t| matches!(t.tok, Tok::Whitespace)) {
        toks = &toks[1..];
    }
    while toks.last().is_some_and(|t| matches!(t.tok, Tok::Whitespace)) {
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
