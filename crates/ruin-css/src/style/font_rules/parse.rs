//! Parsing `@font-palette-values --name { ... }` and `@font-feature-values family { @styleset { ... } }`. A descriptor
//! that isn't valid is reported and passed over; what's around it counts.

use super::{Alternate, BasePalette, FeatureValue, FeatureValuesRule, PaletteRule};
use crate::dom::{Diagnostic, SourceId, Span};
use crate::style::media::system_colors;
use crate::style::token::{Tok, Token, lowercase, name_value, unescape};
use crate::style::values::{ColorValue, Input};
use std::sync::Arc;

/// Where a rule is and where what's wrong with it goes.
struct Report<'d> {
    source: SourceId,
    base: u32,
    diags: &'d mut Vec<Diagnostic>,
}

impl Report<'_> {
    fn warn(&mut self, code: &'static str, at: Span, message: impl Into<String>, help: &'static str) {
        let d = Diagnostic::warning(code, self.source, at.offset(self.base), message);
        self.diags.push(if help.is_empty() { d } else { d.with_help(help) });
    }
}

/// `@font-palette-values`' name and block, `toks` (after the at-keyword).
pub(crate) fn palette(
    toks: &[Token<'_>],
    source: SourceId,
    base: u32,
    span: Span,
    diags: &mut Vec<Diagnostic>,
) -> Option<PaletteRule> {
    let mut report = Report { source, base, diags };
    let help = "write `@font-palette-values --winter { font-family: Bixa; base-palette: 1; override-colors: 0 #0af }`";
    let mut i = Input::new(toks);
    let name = i.ident().map(name_value).filter(|n| n.starts_with("--"));
    let (Some(name), true) = (name, i.eat(Tok::LBrace)) else {
        let message = "`@font-palette-values` takes a name that starts with `--`, then a block; the rule is ignored";
        report.warn("invalid-font-palette-values", span, message, help);
        return None;
    };
    let mut rule = PaletteRule {
        media: None,
        layer: None,
        name: name.into(),
        families: Vec::new(),
        base: BasePalette::Index(0),
        colors: Vec::new(),
    };
    for part in parts(block(&toks[i.pos..])) {
        let whole = whole(part);
        let mut i = Input::new(part);
        let Some(name) = i.ident().filter(|_| i.eat(Tok::Colon)) else {
            let message = "expected a descriptor, `:` and a value";
            report.warn("invalid-font-palette-values", whole, message, help);
            continue;
        };
        let name = lowercase(name);
        let read = match name.as_str() {
            "font-family" => families(&mut i).map(|f| rule.families = f),
            "base-palette" => base_palette(&mut i).map(|b| rule.base = b),
            "override-colors" => colors(&mut i).map(|c| rule.colors = c),
            _ => {
                let message = format!("`{name}` isn't a descriptor of `@font-palette-values`; it's ignored");
                let help = "it takes `font-family`, `base-palette` and `override-colors`";
                report.warn("invalid-font-palette-values", whole, message, help);
                continue;
            }
        };
        if read.is_none() {
            let takes = match name.as_str() {
                "font-family" => "one or more families by name, not generic ones like `serif`",
                "base-palette" => "`light`, `dark` or a palette's number, 0 the first",
                _ => {
                    "a color's number and a color, and more after commas: `0 #fc0, 2 navy`; not `currentcolor`, \
                     `light-dark()` or a system color"
                }
            };
            let message = format!("`{name}` in `@font-palette-values` takes {takes}; it's ignored");
            report.warn("invalid-font-palette-values", whole, message, "");
        }
    }
    if rule.families.is_empty() {
        let message = format!(
            "`@font-palette-values {}` has no `font-family`, so it's a palette of no font",
            rule.name
        );
        let help = "name the family it's for: `font-family: Bixa`";
        report.warn("invalid-font-palette-values", span, message, help);
    }
    Some(rule)
}

/// `@font-feature-values`' families and block, `toks` (after the at-keyword).
pub(crate) fn features(
    toks: &[Token<'_>],
    source: SourceId,
    base: u32,
    span: Span,
    diags: &mut Vec<Diagnostic>,
) -> Option<FeatureValuesRule> {
    let mut report = Report { source, base, diags };
    let help = "write `@font-feature-values Fira { @styleset { open-digits: 3 } }`";
    let open = toks.iter().position(|t| t.tok == Tok::LBrace);
    let named = open.and_then(|open| families(&mut Input::new(&toks[..open])));
    let (Some(open), Some(families)) = (open, named) else {
        let message = "`@font-feature-values` takes one or more families by name, not generic ones like `serif`, then \
                       a block; the rule is ignored";
        report.warn("invalid-font-feature-values", span, message, help);
        return None;
    };
    let mut values = Vec::new();
    for part in parts(block(&toks[open + 1..])) {
        let mut i = Input::new(part);
        let kind = match i.peek() {
            Some(Tok::AtKeyword(name)) => {
                i.pos += 1;
                Alternate::named(&lowercase(name))
            }
            _ => None,
        };
        let (Some(kind), true) = (kind, i.eat(Tok::LBrace)) else {
            let message = "`@font-feature-values` has blocks named `@stylistic`, `@styleset`, `@character-variant`, \
                           `@swash`, `@ornaments` and `@annotation`; this is ignored";
            report.warn("invalid-font-feature-values", whole(part), message, help);
            continue;
        };
        for part in parts(block(&part[i.pos..])) {
            match value(kind, &mut Input::new(part)) {
                Some(v) => values.push(v),
                None => {
                    let numbers = match kind {
                        Alternate::Styleset => "one or more whole numbers",
                        Alternate::CharacterVariant => "one or two whole numbers",
                        _ => "a whole number",
                    };
                    let message = format!("expected a name, `:` and {numbers} of 0 or more; it's ignored");
                    report.warn("invalid-font-feature-values", whole(part), message, help);
                }
            }
        }
    }
    Some(FeatureValuesRule {
        media: None,
        layer: None,
        families,
        values,
    })
}

/// A block's tokens after its `{`, without its `}` if it has one.
fn block<'t, 'a>(toks: &'t [Token<'a>]) -> &'t [Token<'a>] {
    let mut depth = 0u32;
    for (k, t) in toks.iter().enumerate() {
        match t.tok {
            Tok::LBrace => depth += 1,
            Tok::RBrace if depth == 0 => return &toks[..k],
            Tok::RBrace => depth -= 1,
            _ => {}
        }
    }
    toks
}

/// What's in a block, one at a time: declarations, up to their `;`, and nested blocks with what's before them.
fn parts<'t, 'a>(body: &'t [Token<'a>]) -> impl Iterator<Item = &'t [Token<'a>]> {
    let mut rest = body;
    std::iter::from_fn(move || {
        while !rest.is_empty() {
            let mut depth = 0i32;
            let mut end = rest.len();
            for (k, t) in rest.iter().enumerate() {
                match t.tok {
                    Tok::Function(_) | Tok::LParen | Tok::LBracket | Tok::LBrace => depth += 1,
                    Tok::RParen | Tok::RBracket => depth -= 1,
                    Tok::RBrace => {
                        depth -= 1;
                        if depth <= 0 {
                            end = k + 1;
                            break;
                        }
                    }
                    Tok::Semicolon if depth <= 0 => {
                        end = k;
                        break;
                    }
                    _ => {}
                }
            }
            let part = &rest[..end];
            // Past the `;`, if that's what ended it.
            let after = rest.get(end).is_some_and(|t| t.tok == Tok::Semicolon);
            rest = &rest[end + usize::from(after)..];
            if part.iter().any(|t| t.tok != Tok::Whitespace) {
                return Some(part);
            }
        }
        None
    })
}

/// Where `part` is, without the whitespace around it.
fn whole(part: &[Token<'_>]) -> Span {
    let mut shown = part.iter().filter(|t| t.tok != Tok::Whitespace);
    let first = shown.next().map_or(Span::default(), |t| t.span);
    Span {
        start: first.start,
        end: shown.next_back().map_or(first.end, |t| t.span.end),
    }
}

/// Families by name, to the end; `None` for a generic one or anything else.
fn families(i: &mut Input<'_, '_>) -> Option<Vec<Arc<str>>> {
    let mut out: Vec<Arc<str>> = Vec::new();
    loop {
        if let Some(Tok::Str(s)) = i.peek() {
            i.pos += 1;
            out.push(unescape(s).into());
        } else {
            let mut words = vec![name_value(i.ident()?)];
            while let Some(word) = i.ident() {
                words.push(name_value(word));
            }
            if let [word] = &words[..]
                && not_a_name(&word.to_ascii_lowercase())
            {
                return None;
            }
            out.push(words.join(" ").into());
        }
        if i.at_end() {
            return Some(out);
        }
        if !i.eat(Tok::Comma) {
            return None;
        }
    }
}

/// Whether a word alone isn't a family's name: a generic family or a CSS-wide keyword.
fn not_a_name(word: &str) -> bool {
    matches!(
        word,
        "serif"
            | "sans-serif"
            | "monospace"
            | "cursive"
            | "fantasy"
            | "system-ui"
            | "math"
            | "ui-serif"
            | "ui-sans-serif"
            | "ui-monospace"
            | "ui-rounded"
            | "initial"
            | "inherit"
            | "unset"
            | "revert"
            | "revert-layer"
            | "revert-rule"
            | "default"
    )
}

/// `light`, `dark` or a whole number of 0 or more.
fn base_palette(i: &mut Input<'_, '_>) -> Option<BasePalette> {
    let base = if i.eat_ident("light") {
        BasePalette::Light
    } else if i.eat_ident("dark") {
        BasePalette::Dark
    } else {
        BasePalette::Index(whole_number(i)?)
    };
    i.at_end().then_some(base)
}

/// `override-colors`: numbers of colors, each with the color in its place, one that's the same for all text.
fn colors(i: &mut Input<'_, '_>) -> Option<Vec<(u32, crate::style::values::Color)>> {
    let mut out = Vec::new();
    loop {
        let number = whole_number(i)?;
        let (Some(ColorValue::Color(color)), false) = system_colors::asked(|| i.color()) else {
            return None;
        };
        out.push((number, color));
        if i.at_end() {
            return Some(out);
        }
        if !i.eat(Tok::Comma) {
            return None;
        }
    }
}

fn whole_number(i: &mut Input<'_, '_>) -> Option<u32> {
    u32::try_from(i.integer()?).ok()
}

/// A name of `kind`, `:` and its numbers.
fn value(kind: Alternate, i: &mut Input<'_, '_>) -> Option<FeatureValue> {
    let name = name_value(i.ident()?);
    if !i.eat(Tok::Colon) {
        return None;
    }
    let mut numbers = vec![whole_number(i)?];
    while !i.at_end() {
        numbers.push(whole_number(i)?);
    }
    (numbers.len() <= kind.most()).then(|| FeatureValue {
        kind,
        name: name.into(),
        numbers,
    })
}
