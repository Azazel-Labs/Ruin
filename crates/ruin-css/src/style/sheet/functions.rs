//! Reading an `@function` rule: its prelude, then its body's declarations, with the `@media`, `@container` and
//! `@supports` blocks they're in.

use super::{at_rule_header_end, container_group, matching_brace, supports, unclosed_rule};
use crate::dom::{Atoms, Diagnostic, SourceId, Span};
use crate::style::function::{Function, Local, local, prelude};
use crate::style::media::{Group, QueryList};
use crate::style::token::{Tok, Token, lowercase};

/// What reading a rule needs of the sheet around it.
pub(super) struct Reader<'r> {
    pub(super) text: &'r str,
    pub(super) source: SourceId,
    pub(super) base: u32,
    pub(super) atoms: &'r mut Atoms,
    pub(super) media: &'r mut Vec<Group>,
    pub(super) containers: &'r mut Vec<crate::style::container::Group>,
    pub(super) diags: &'r mut Vec<Diagnostic>,
}

impl Reader<'_> {
    /// The rule `toks` hold from after its at-keyword (at `span`) to its `}`, in media group `media` and layer
    /// `layer`.
    pub(super) fn rule(
        &mut self,
        toks: &[Token<'_>],
        span: Span,
        media: Option<u32>,
        layer: Option<u32>,
    ) -> Option<Function> {
        let open = header_end(toks);
        if !matches!(toks.get(open).map(|t| t.tok), Some(Tok::LBrace)) {
            self.diags.push(
                Diagnostic::error(
                    "invalid-function-rule",
                    self.source,
                    span.offset(self.base),
                    "`@function` needs a block",
                )
                .with_help("write `@function --name(--size) { result: calc(var(--size) * 2) }`"),
            );
            return None;
        }
        let close = matching_brace(toks, open);
        if close >= toks.len() {
            self.diags
                .push(unclosed_rule(self.source, toks[open].span.offset(self.base)));
        }
        let p = prelude(self.text, &toks[..open], self.source, self.base, span, self.diags)?;
        let body = self.body(&toks[open + 1..close.min(toks.len())], media);
        if body.iter().all(|l| l.name.is_some()) {
            self.diags.push(
                Diagnostic::warning(
                    "no-function-result",
                    self.source,
                    span.offset(self.base),
                    format!("`{}` has no `result`, so what calls it is invalid", p.name),
                )
                .with_help("give it one: `result: <value>`"),
            );
        }
        Some(Function {
            name: p.name,
            parameters: p.parameters,
            returns: p.returns,
            body: body.into(),
            layer,
            media,
        })
    }

    fn body(&mut self, toks: &[Token<'_>], mut media: Option<u32>) -> Vec<Local> {
        let mut out = Vec::new();
        // Where to go on after each block being read, where that ends, and the media and container
        // groups there.
        let mut stack: Vec<(usize, usize, Option<u32>, Option<u32>)> = Vec::new();
        let mut container = None;
        let (mut i, mut limit) = (0, toks.len());
        loop {
            if i >= limit {
                let Some(outer) = stack.pop() else { break };
                (i, limit, media, container) = outer;
                continue;
            }
            match toks[i].tok {
                Tok::Whitespace | Tok::Semicolon => i += 1,
                Tok::AtKeyword(name) => {
                    let at = toks[i].span.offset(self.base);
                    let header = at_rule_header_end(&toks[..limit], i);
                    let block = header < limit && toks[header].tok == Tok::LBrace;
                    let close = if block {
                        matching_brace(&toks[..limit], header)
                    } else {
                        header
                    };
                    let prelude = &toks[i + 1..header.min(limit)];
                    let inside = match lowercase(name).as_str() {
                        "media" if block => {
                            let query = QueryList::parse_reported(prelude, self.source, at, self.diags);
                            let id = self.media.len() as u32;
                            self.media.push(Group { parent: media, query });
                            Some((Some(id), container))
                        }
                        "container" if block => {
                            container_group(prelude, container, self.source, at, self.diags).map(|group| {
                                let id = self.containers.len() as u32;
                                self.containers.push(group);
                                (media, Some(id))
                            })
                        }
                        "supports" if block => match supports::evaluate(self.text, prelude, self.atoms, false) {
                            Some(true) => Some((media, container)),
                            Some(false) => None,
                            None => {
                                self.diags.push(Diagnostic::error(
                                    "invalid-supports",
                                    self.source,
                                    at,
                                    "expected a feature condition; combine parenthesized tests with `not`, `and` or `or`",
                                ));
                                None
                            }
                        },
                        _ => {
                            self.diags.push(
                                Diagnostic::warning(
                                    "unsupported-in-function",
                                    self.source,
                                    at,
                                    format!("`@{name}` isn't supported in a function yet and is ignored"),
                                )
                                .with_help("use `@media`, `@container`, `@supports`, or `if()` in a value"),
                            );
                            None
                        }
                    };
                    let next = (close + 1).min(limit);
                    match inside {
                        Some((in_media, in_container)) => {
                            stack.push((next, limit, media, container));
                            (i, limit) = (header + 1, close.min(limit));
                            (media, container) = (in_media, in_container);
                        }
                        None => i = next,
                    }
                }
                _ => {
                    // One declaration: up to the next top-level `;`.
                    let mut depth = 0i32;
                    let end = (i..limit)
                        .find(|&k| {
                            match toks[k].tok {
                                Tok::LParen | Tok::Function(_) | Tok::LBrace | Tok::LBracket => depth += 1,
                                Tok::RParen | Tok::RBrace | Tok::RBracket => depth -= 1,
                                _ => {}
                            }
                            depth <= 0 && toks[k].tok == Tok::Semicolon
                        })
                        .unwrap_or(limit);
                    local(
                        self.text,
                        &toks[i..end],
                        [media, container],
                        self.source,
                        self.base,
                        self.diags,
                        &mut out,
                    );
                    i = end;
                }
            }
        }
        out
    }
}

/// Where a prelude that starts at `toks[0]` ends: at the `{` outside its parentheses.
fn header_end(toks: &[Token<'_>]) -> usize {
    let mut depth = 0usize;
    toks.iter()
        .position(|t| {
            if t.tok == Tok::LBrace && depth == 0 {
                return true;
            }
            match t.tok {
                Tok::Function(_) | Tok::LParen | Tok::LBracket | Tok::LBrace => depth += 1,
                Tok::RParen | Tok::RBracket | Tok::RBrace => depth = depth.saturating_sub(1),
                _ => {}
            }
            false
        })
        .unwrap_or(toks.len())
}
