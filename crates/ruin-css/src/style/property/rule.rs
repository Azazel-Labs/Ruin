//! Parsing `@property --name { syntax: ...; inherits: ...; initial-value: ... }`, with a diagnostic for each
//! reason a rule is dropped.

use std::sync::Arc;

use crate::dom::{Diagnostic, SourceId, Span};

use super::syntax::{SUPPORTED, Syntax, SyntaxError};
use super::value::Invalid;
use super::{Registration, Rule};
use crate::style::token::{Tok, Token, lowercase, name_value, unescape};
use crate::style::values::Input;

const HELP: &str = "write `@property --name { syntax: '<length>'; inherits: false; initial-value: 0px }`";

/// The rule `toks` (after `@property`, up to and including its block) make, or `None`, reported, if it's invalid.
pub(crate) fn rule(
    text: &str,
    toks: &[Token<'_>],
    source: SourceId,
    base: u32,
    span: Span,
    diags: &mut Vec<Diagnostic>,
) -> Option<Rule> {
    let at = |s: Span| s.offset(base);
    let drop = |diags: &mut Vec<Diagnostic>, s: Span, message: String, help: &str| {
        diags.push(Diagnostic::error("invalid-property-rule", source, at(s), message).with_help(help));
        None
    };
    let mut input = Input::new(toks);
    let name = match input.ident() {
        Some(raw) if name_value(raw).starts_with("--") && name_value(raw).len() > 2 => {
            Arc::<str>::from(name_value(raw).as_ref())
        }
        _ => {
            return drop(
                diags,
                span,
                "`@property` needs a custom property name (`--name`) and a block; the rule is ignored".into(),
                HELP,
            );
        }
    };
    if !input.eat(Tok::LBrace) {
        return drop(
            diags,
            span,
            format!("`@property {name}` needs a `{{ ... }}` block after the name; the rule is ignored"),
            HELP,
        );
    }
    let body_end = toks.len() - usize::from(toks.last().is_some_and(|t| t.tok == Tok::RBrace));
    if body_end == toks.len() {
        diags.push(Diagnostic::error(
            "unclosed-block",
            source,
            at(span),
            "`{` is never closed",
        ));
    }
    let body = &toks[input.pos..body_end];
    let mut syntax: Option<(Syntax, Span)> = None;
    let mut inherits = None;
    let mut initial: Option<(&str, Span)> = None;
    let mut bad_syntax = false;
    let mut start = 0;
    while start < body.len() {
        let mut end = start;
        let mut depth = 0i32;
        while end < body.len() {
            match body[end].tok {
                Tok::Function(_) | Tok::LParen | Tok::LBracket | Tok::LBrace => depth += 1,
                Tok::RParen | Tok::RBracket | Tok::RBrace => depth -= 1,
                Tok::Semicolon if depth <= 0 => break,
                _ => {}
            }
            end += 1;
        }
        let part = &body[start..end];
        start = end + 1;
        let mut d = Input::new(part);
        if d.at_end() {
            continue;
        }
        let first = part[d.pos].span;
        let Some(descriptor) = d.ident().filter(|_| d.eat(Tok::Colon)) else {
            diags.push(
                Diagnostic::warning(
                    "invalid-property-descriptor",
                    source,
                    at(first),
                    "expected a descriptor name followed by `:`; it's ignored",
                )
                .with_help("@property takes `syntax`, `inherits` and `initial-value`"),
            );
            continue;
        };
        // The value's tokens, without surrounding whitespace.
        let rest = &part[d.pos..];
        let lo = rest.iter().position(|t| t.tok != Tok::Whitespace);
        let hi = rest.iter().rposition(|t| t.tok != Tok::Whitespace);
        let value = match (lo, hi) {
            (Some(lo), Some(hi)) => &rest[lo..=hi],
            _ => &rest[..0],
        };
        let whole = Span {
            start: first.start,
            end: part.last().map_or(first.end, |t| t.span.end),
        };
        let important = value.iter().any(|t| t.tok == Tok::Delim('!'));
        match lowercase(descriptor).as_ref() {
            "syntax" => {
                let parsed = match value {
                    [t] if matches!(t.tok, Tok::Str(_)) => {
                        let Tok::Str(s) = t.tok else { unreachable!() };
                        Syntax::parse(&unescape(s))
                    }
                    _ => Err(SyntaxError::Invalid(
                        "the syntax must be one string, like '<length>'".into(),
                    )),
                };
                match parsed {
                    Ok(s) => syntax = Some((s, whole)),
                    Err(e) => {
                        bad_syntax = true;
                        let (code, reason) = match e {
                            SyntaxError::Invalid(r) => ("invalid-property-rule", r),
                            SyntaxError::Unsupported(r) => ("unsupported-property-syntax", r),
                        };
                        diags.push(
                            Diagnostic::error(
                                code,
                                source,
                                at(whole),
                                format!("`@property {name}`: {reason}; the rule is ignored"),
                            )
                            .with_help(format!("register {SUPPORTED}")),
                        );
                    }
                }
            }
            "inherits" => {
                let mut v = Input::new(value);
                inherits = match v.ident().map(|s| lowercase(s).to_string()) {
                    Some(s) if s == "true" && v.at_end() => Some(true),
                    Some(s) if s == "false" && v.at_end() => Some(false),
                    _ => {
                        diags.push(
                            Diagnostic::error(
                                "invalid-property-rule",
                                source,
                                at(whole),
                                format!("`@property {name}`: `inherits` is `true` or `false`; the rule is ignored"),
                            )
                            .with_help("write `inherits: true` or `inherits: false`"),
                        );
                        return None;
                    }
                };
            }
            "initial-value" if !important => {
                let written = match (value.first(), value.last()) {
                    (Some(a), Some(b)) => &text[a.span.start as usize..b.span.end as usize],
                    _ => "",
                };
                initial = Some((written, whole));
            }
            "initial-value" => {
                diags.push(
                    Diagnostic::error(
                        "invalid-property-rule",
                        source,
                        at(whole),
                        format!("`@property {name}`: a descriptor can't be `!important`; the rule is ignored"),
                    )
                    .with_help("take `!important` off"),
                );
                return None;
            }
            other => diags.push(
                Diagnostic::warning(
                    "invalid-property-descriptor",
                    source,
                    at(whole),
                    format!("`{other}` isn't a descriptor of `@property`; it's ignored"),
                )
                .with_help("@property takes `syntax`, `inherits` and `initial-value`"),
            ),
        }
    }
    if bad_syntax {
        return None;
    }
    let Some((syntax, syntax_span)) = syntax else {
        return drop(
            diags,
            span,
            format!("`@property {name}` has no `syntax`; the rule is ignored"),
            "add `syntax: '<length>'` (or another type, or '*' for any value)",
        );
    };
    let Some(inherits) = inherits else {
        return drop(
            diags,
            span,
            format!("`@property {name}` has no `inherits`; the rule is ignored"),
            "add `inherits: true` or `inherits: false`",
        );
    };
    let initial = match (initial, &syntax) {
        (None, Syntax::Universal) => None,
        (None, _) => {
            return drop(
                diags,
                syntax_span,
                format!("`@property {name}` has a syntax other than '*' but no `initial-value`; the rule is ignored"),
                "add an `initial-value` of the syntax, like `initial-value: 0px`",
            );
        }
        (Some((text, at_span)), _) => {
            if text.as_bytes().windows(4).any(|w| w.eq_ignore_ascii_case(b"var(")) {
                return drop(
                    diags,
                    at_span,
                    format!("`@property {name}`: `initial-value` can't use `var()`; the rule is ignored"),
                    "write the value itself",
                );
            }
            match syntax.compute(text, None) {
                Ok(v) => Some(v),
                Err(Invalid::Dependent) => {
                    return drop(
                        diags,
                        at_span,
                        format!(
                            "`@property {name}`: `initial-value: {text}` depends on the element (a relative length \
                             or a system color); \
                             the rule is ignored"
                        ),
                        "write it in absolute units such as px, deg or s: `em`, `rem`, `vw` and the like need an element, and so do colors such as `Canvas`",
                    );
                }
                Err(Invalid::NoMatch) => {
                    return drop(
                        diags,
                        at_span,
                        format!(
                            "`@property {name}`: `initial-value: {text}` doesn't match the syntax `{syntax}`; the rule is ignored"
                        ),
                        "give an initial value of the registered syntax",
                    );
                }
            }
        }
    };
    let initial_text = initial.as_ref().map(|v| Arc::from(v.to_css()));
    Some(Rule {
        registration: Arc::new(Registration {
            name,
            syntax,
            inherits,
            initial,
            initial_text,
        }),
        layer: None,
        media: None,
    })
}
