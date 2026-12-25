//! `@function`: a value with parameters, that a declaration calls with `--name(...)` and that works out its result
//! where it's called. This reads the rules and says which are in effect; [`super::cascade::calls`] evaluates calls.

use std::sync::Arc;

use crate::dom::{Diagnostic, SourceId, Span};
use crate::hash::FastMap;
use crate::style::container::Group;

use crate::style::property::{Invalid, Syntax, SyntaxError};
use crate::style::props::CssWide;
use crate::style::sheet::components;
use crate::style::token::{Tok, Token, name_eq, name_value};

#[cfg(test)]
mod tests;

/// One of a function's parameters: `--size <length>: 1px`.
#[derive(Clone, Debug, PartialEq)]
pub struct Parameter {
    /// With its `--`.
    pub name: Arc<str>,
    pub syntax: Syntax,
    /// What it is when a call gives nothing for it, or something that isn't of its type.
    pub default: Option<Arc<str>>,
}

/// A declaration in a function's body.
#[derive(Clone, Debug, PartialEq)]
pub struct Local {
    /// A custom property of the function's own, or `None` for `result`.
    pub name: Option<Arc<str>>,
    pub value: Arc<str>,
    /// Its innermost media group in the sheet, if in one.
    pub media: Option<u32>,
    /// Its innermost `@container` group in the sheet, if in one inside the function.
    pub container: Option<u32>,
}

/// An `@function` rule of a sheet.
#[derive(Clone, Debug)]
pub struct Function {
    /// With its `--`.
    pub name: Arc<str>,
    pub parameters: Arc<[Parameter]>,
    pub returns: Syntax,
    /// In source order: the last of a name wins.
    pub body: Arc<[Local]>,
    /// Its layer in the sheet, if in one.
    pub layer: Option<u32>,
    /// Its innermost media group in the sheet, if in one.
    pub media: Option<u32>,
}

impl Function {
    /// How it's called, for a diagnostic: `--gap(--size, --scale)`.
    pub(crate) fn signature(&self) -> String {
        let names: Vec<&str> = self.parameters.iter().map(|p| &*p.name).collect();
        format!("{}({})", self.name, names.join(", "))
    }
}

/// The functions in effect: each name's last rule in cascade order, its body without what's in media groups that
/// don't hold.
#[derive(Clone, Debug, Default)]
pub struct Functions {
    by_name: FastMap<Arc<str>, Function>,
    /// The `@container` groups of the sheet each one with some in its body is from.
    containers: FastMap<Arc<str>, Arc<[Group]>>,
}

impl Functions {
    pub(crate) fn for_sheets(
        sheets: &[crate::style::StyleSheet],
        media: &crate::style::media::Matches,
        layers: &crate::style::layers::LayerOrder,
    ) -> Arc<Functions> {
        if sheets.iter().all(|s| s.functions.is_empty()) {
            return Arc::default();
        }
        let mut winners: FastMap<Arc<str>, _> = FastMap::default();
        for (si, sheet) in sheets.iter().enumerate() {
            for (fi, f) in sheet.functions.iter().enumerate() {
                if !media.active(si, f.media) {
                    continue;
                }
                let priority = (sheet.origin, layers.placement(si, f.layer));
                if winners.get(&f.name).is_none_or(|(old, _)| priority >= *old) {
                    winners.insert(f.name.clone(), (priority, (si, fi)));
                }
            }
        }
        let mut containers = FastMap::default();
        let by_name = winners
            .into_iter()
            .map(|(name, (_, (si, fi)))| {
                let mut f = sheets[si].functions[fi].clone();
                if f.body.iter().any(|l| !media.active(si, l.media)) {
                    f.body = f.body.iter().filter(|l| media.active(si, l.media)).cloned().collect();
                }
                if f.body.iter().any(|l| l.container.is_some()) {
                    containers.insert(name.clone(), Arc::from(&*sheets[si].containers));
                }
                (name, f)
            })
            .collect();
        Arc::new(Functions { by_name, containers })
    }

    pub fn is_empty(&self) -> bool {
        self.by_name.is_empty()
    }

    pub fn get(&self, name: &str) -> Option<&Function> {
        self.by_name.get(name)
    }

    /// Whether one asks how big a container is.
    pub(crate) fn ask_containers(&self) -> bool {
        !self.containers.is_empty()
    }

    /// The groups that the `container`s of `name`'s body are places in.
    pub(crate) fn containers(&self, name: &str) -> &[Group] {
        self.containers.get(name).map_or(&[], |g| &**g)
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.by_name.keys().map(|n| &**n)
    }
}

/// Why a rule is dropped: what's wrong, and where.
type Dropped = (Span, String);

const HELP: &str = "write `@function --name(--size <length>: 1px) returns <length> { result: calc(var(--size) * 2) }`";

/// What a rule's prelude says: its name, parameters and return type.
pub(crate) struct Prelude {
    pub name: Arc<str>,
    pub parameters: Arc<[Parameter]>,
    pub returns: Syntax,
}

/// Reads an `@function`'s prelude (`toks`, from after the at-keyword to its `{`); one that isn't valid is reported,
/// and the rule dropped.
pub(crate) fn prelude(
    text: &str,
    toks: &[Token<'_>],
    source: SourceId,
    base: u32,
    span: Span,
    diags: &mut Vec<Diagnostic>,
) -> Option<Prelude> {
    let mut unchecked = Vec::new();
    match read_prelude(text, toks, span, &mut unchecked) {
        Ok(p) => {
            for (span, ty) in unchecked {
                diags.push(
                    Diagnostic::warning(
                        "unchecked-function-type",
                        source,
                        span.offset(base),
                        format!("Ruin doesn't check values of type `{ty}` in a function yet; any value is taken"),
                    )
                    .with_help("the declaration that calls the function still checks the result"),
                );
            }
            Some(p)
        }
        Err((span, message)) => {
            diags.push(
                Diagnostic::error(
                    "invalid-function-rule",
                    source,
                    span.offset(base),
                    format!("{message}; the function is ignored"),
                )
                .with_help(HELP),
            );
            None
        }
    }
}

fn read_prelude(
    text: &str,
    toks: &[Token<'_>],
    at: Span,
    unchecked: &mut Vec<(Span, String)>,
) -> Result<Prelude, Dropped> {
    let toks = trim(toks);
    let open = toks.first().map_or(at, |t| t.span);
    let name = match toks.first().map(|t| t.tok) {
        Some(Tok::Function(f)) if dashed(f) => Arc::<str>::from(name_value(f)),
        _ => {
            return Err((
                open,
                "`@function` needs a name that starts with `--`, then its parameters in parentheses".into(),
            ));
        }
    };
    let ends = components::ends(toks).ok_or_else(|| (open, format!("`{name}`'s brackets don't match")))?;
    if let Some(t) = toks.iter().find(|t| matches!(t.tok, Tok::Semicolon | Tok::Delim('!'))) {
        return Err((t.span, "`;` and `!` can't be in a function's parameters".into()));
    }
    let close = ends[0];
    let mut parameters: Vec<Parameter> = Vec::new();
    if !trim(&toks[1..close]).is_empty() {
        for (a, b) in split(toks, &ends, 1, close, Tok::Comma) {
            let part = trim(&toks[a..b]);
            let p = parameter(text, part, part.first().map_or(open, |t| t.span), unchecked)?;
            if parameters.iter().any(|q| q.name == p.name) {
                return Err((part[0].span, format!("`{name}` has two parameters named `{}`", p.name)));
            }
            parameters.push(p);
        }
    }
    let rest = trim(&toks[close + 1..]);
    let returns = match rest.first() {
        None => Syntax::Universal,
        Some(t) if matches!(t.tok, Tok::Ident(w) if name_eq(w, "returns")) => {
            css_type(text, trim(&rest[1..]), t.span, unchecked)?
        }
        Some(t) => {
            return Err((
                t.span,
                "only `returns` and a type can follow a function's parameters".into(),
            ));
        }
    };
    Ok(Prelude {
        name,
        parameters: parameters.into(),
        returns,
    })
}

/// `--name`, then maybe a type, then maybe `:` and a default.
fn parameter(
    text: &str,
    toks: &[Token<'_>],
    at: Span,
    unchecked: &mut Vec<(Span, String)>,
) -> Result<Parameter, Dropped> {
    let name = match toks.first().map(|t| t.tok) {
        Some(Tok::Ident(n)) if dashed(n) => Arc::<str>::from(name_value(n)),
        _ => return Err((at, "a parameter needs a name that starts with `--`".into())),
    };
    let ends = components::ends(toks).ok_or_else(|| (at, format!("`{name}`'s brackets don't match")))?;
    let colon = top_level(toks, &ends, 1, toks.len(), Tok::Colon);
    let ty = trim(&toks[1..colon.unwrap_or(toks.len())]);
    let syntax = if ty.is_empty() {
        Syntax::Universal
    } else {
        css_type(text, ty, at, unchecked)?
    };
    let default = colon.map(|c| Arc::<str>::from(argument(text, trim(&toks[c + 1..]))));
    // One with a function to substitute is checked when it's called.
    if let Some(d) = &default
        && CssWide::parse(&toks[colon.map_or(0, |c| c + 1)..]).is_none()
        && !toks.iter().any(|t| matches!(t.tok, Tok::Function(f) if substituted(f)))
        && matches!(syntax.compute(d, None), Err(Invalid::NoMatch))
    {
        return Err((at, format!("`{name}`'s default `{d}` isn't of its type `{syntax}`")));
    }
    Ok(Parameter { name, syntax, default })
}

/// The functions that a value's text is put in place of.
const SUBSTITUTED: [&str; 10] = [
    "var",
    "attr",
    "random",
    "random-item",
    "env",
    "light-dark",
    "if",
    "inherit",
    "sibling-index",
    "sibling-count",
];

fn substituted(f: &str) -> bool {
    dashed(f) || SUBSTITUTED.iter().any(|s| name_eq(f, s))
}

/// How `attr()` reads its attribute.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum As {
    /// Its text, as a string (`raw-string`, or nothing said).
    Text,
    /// A number with this unit after it: none for `number`, or `%`.
    Number(String),
    /// A value of a syntax (`type(<color>)`).
    Type(Syntax),
    /// A type Ruin doesn't read.
    Unsupported(String),
}

/// What `attr()`'s first argument says.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Reference {
    /// The attribute's name, or `None` for one in a namespace: Ruin keeps none.
    pub(crate) name: Option<String>,
    /// `None` when it doesn't say.
    pub(crate) read_as: Option<As>,
}

impl Reference {
    /// Reads `[ns|]name` and a type, which `toks` of `text` are.
    pub(crate) fn parse(text: &str, toks: &[Token<'_>]) -> Option<Reference> {
        let bar = |k: usize| toks.get(k).is_some_and(|t| t.tok == Tok::Delim('|'));
        let ident = |k: usize| match toks.get(k)?.tok {
            Tok::Ident(w) => Some(name_value(w).into_owned()),
            _ => None,
        };
        // `|name` is of no namespace, as `name` is.
        let (name, rest) = if bar(0) {
            (Some(ident(1)?), 2)
        } else if bar(1) {
            ident(0)?;
            ident(2)?;
            (None, 3)
        } else {
            (Some(ident(0)?), 1)
        };
        let read_as = match trim(&toks[rest..]) {
            [] => None,
            _ if toks[rest].tok != Tok::Whitespace => return None,
            [t] => match t.tok {
                Tok::Ident(w) if name_eq(w, "raw-string") => Some(As::Text),
                Tok::Ident(w) if name_eq(w, "number") => Some(As::Number(String::new())),
                Tok::Ident(w) => Some(As::Number(crate::style::token::lowercase(w).to_string())),
                Tok::Delim('%') => Some(As::Number("%".into())),
                _ => return None,
            },
            [first, inside @ .., last]
                if matches!(first.tok, Tok::Function(f) if name_eq(f, "type")) && last.tok == Tok::RParen =>
            {
                // Only what's worth reading is read: the text isn't at hand when a sheet is checked.
                let inside = trim(inside);
                (!inside.is_empty()).then_some(())?;
                match text {
                    "" => None,
                    text => Some(match Syntax::parse(span_text(text, inside)) {
                        Ok(s) => As::Type(s),
                        // CSS has no attribute be read as a URL either.
                        Err(SyntaxError::Unsupported(t)) if !t.contains("url") => As::Unsupported(t),
                        Err(_) => return None,
                    }),
                }
            }
            _ => return None,
        };
        Some(Reference { name, read_as })
    }
}

/// A type: one component of a syntax (`<length>+`, `auto`), or a whole syntax in `type(...)`.
fn css_type(text: &str, toks: &[Token<'_>], at: Span, unchecked: &mut Vec<(Span, String)>) -> Result<Syntax, Dropped> {
    let (Some(first), Some(last)) = (toks.first(), toks.last()) else {
        return Err((at, "a type is missing, such as `<length>`".into()));
    };
    let whole = &text[first.span.start as usize..last.span.end as usize];
    let written = match first.tok {
        Tok::Function(f) if name_eq(f, "type") && last.tok == Tok::RParen => {
            &text[first.span.end as usize..last.span.start as usize]
        }
        _ if whole.contains('|') || whole.trim() == "*" => {
            return Err((
                first.span,
                format!("`{whole}` needs `type()` around it, as in `type({whole})`"),
            ));
        }
        _ => whole,
    };
    match Syntax::parse(written) {
        Ok(s) => Ok(s),
        Err(SyntaxError::Unsupported(_)) => {
            unchecked.push((first.span, whole.to_owned()));
            Ok(Syntax::Universal)
        }
        Err(SyntaxError::Invalid(reason)) => Err((first.span, reason)),
    }
}

/// Reads one declaration of a function's body, `toks`, into `out`, with the media and container groups it's in. One that isn't `result` or a custom property is
/// reported and left out.
pub(crate) fn local(
    text: &str,
    toks: &[Token<'_>],
    [media, container]: [Option<u32>; 2],
    source: SourceId,
    base: u32,
    diags: &mut Vec<Diagnostic>,
    out: &mut Vec<Local>,
) {
    let toks = trim(toks);
    let Some(first) = toks.first() else { return };
    let whole = Span {
        start: first.span.start,
        end: toks[toks.len() - 1].span.end,
    }
    .offset(base);
    let colon = toks
        .iter()
        .position(|t| t.tok != Tok::Whitespace && t.span != first.span);
    let (Tok::Ident(written), Some(colon)) = (first.tok, colon.filter(|&c| toks[c].tok == Tok::Colon)) else {
        diags.push(
            Diagnostic::error(
                "expected-declaration",
                source,
                whole,
                "a function's body has `result: value` and custom properties of its own",
            )
            .with_help(HELP),
        );
        return;
    };
    let value = trim(&toks[colon + 1..]);
    let name = if dashed(written) {
        Some(Arc::<str>::from(name_value(written)))
    } else if name_eq(written, "result") {
        None
    } else {
        diags.push(
            Diagnostic::warning(
                "not-in-function",
                source,
                whole,
                format!("`{written}` does nothing in a function and is ignored"),
            )
            .with_help(
                "a function works out a value: give it as `result`, and use custom properties for the steps to it",
            ),
        );
        return;
    };
    if components::value(value).is_none() {
        diags.push(Diagnostic::error(
            "invalid-value",
            source,
            whole,
            "check its brackets and functions' arguments; `!important` means nothing in a function",
        ));
        return;
    }
    out.push(Local {
        name,
        value: Arc::from(span_text(text, value)),
        media,
        container,
    });
}

/// Whether `raw` is a name an author can make up: `--` and something after it.
pub(crate) fn dashed(raw: &str) -> bool {
    // An escaped `--` is rare enough to decode for.
    if raw.starts_with('\\') || raw.starts_with("-\\") {
        let name = name_value(raw);
        return name.starts_with("--") && name.len() > 2;
    }
    raw.starts_with("--") && raw.len() > 2
}

/// Whether one of the functions Ruin works out with an element at hand is called in `toks`, checking how each is
/// written: `None` when one isn't right.
pub(crate) fn in_value(toks: &[Token<'_>], ends: &[usize]) -> Option<bool> {
    let mut found = false;
    for (i, t) in toks.iter().enumerate() {
        let Tok::Function(f) = t.tok else { continue };
        let (is_if, is_inherit, is_attr) = (name_eq(f, "if"), name_eq(f, "inherit"), name_eq(f, "attr"));
        let is_item = name_eq(f, "random-item");
        if !is_if && !is_inherit && !is_attr && !is_item && !dashed(f) {
            continue;
        }
        found = true;
        let close = ends[i];
        if is_if {
            let mut branches = 0;
            for (a, b) in split(toks, ends, i + 1, close, Tok::Semicolon) {
                if trim(&toks[a..b]).is_empty() {
                    // Only the last `;` may have nothing after it.
                    (b == close && branches > 0).then_some(())?;
                    continue;
                }
                let colon = top_level(toks, ends, a, b, Tok::Colon)?;
                (!trim(&toks[a..colon]).is_empty()).then_some(())?;
                plain(toks, ends, a, b)?;
                branches += 1;
            }
            (branches > 0).then_some(())?;
        } else if is_attr {
            let comma = top_level(toks, ends, i + 1, close, Tok::Comma);
            braces(toks, ends, i + 1, comma.unwrap_or(close), false)?;
            // What's an attribute's name and type can be seen now, unless something is put in their place first.
            let first = trim(&toks[i + 1..comma.unwrap_or(close)]);
            if !first
                .iter()
                .any(|t| matches!(t.tok, Tok::Function(f) if substituted(f)))
            {
                Reference::parse("", first)?;
            }
            if let Some(c) = comma {
                braces(toks, ends, c + 1, close, true)?;
            }
        } else if is_inherit {
            let comma = top_level(toks, ends, i + 1, close, Tok::Comma);
            let name = trim(&toks[i + 1..comma.unwrap_or(close)]);
            match name {
                [t] if matches!(t.tok, Tok::Ident(n) if dashed(n)) => {}
                [t, ..] if matches!(t.tok, Tok::Function(_)) => {}
                _ => return None,
            }
            if let Some(c) = comma {
                braces(toks, ends, c + 1, close, true)?;
            }
        } else if is_item {
            let comma = top_level(toks, ends, i + 1, close, Tok::Comma)?;
            braces(toks, ends, i + 1, comma, false)?;
            for (a, b) in split(toks, ends, comma + 1, close, Tok::Comma) {
                braces(toks, ends, a, b, true)?;
            }
        } else if !trim(&toks[i + 1..close]).is_empty() {
            for (a, b) in split(toks, ends, i + 1, close, Tok::Comma) {
                braces(toks, ends, a, b, false)?;
            }
        }
    }
    Some(found)
}

/// `Some` when `toks[a..b]` has no `;` or `!` of its own.
fn plain(toks: &[Token<'_>], ends: &[usize], mut a: usize, b: usize) -> Option<()> {
    while a < b {
        if matches!(toks[a].tok, Tok::Semicolon | Tok::Delim('!')) {
            return None;
        }
        a = ends[a] + 1;
    }
    Some(())
}

/// `Some` when `toks[a..b]` is an argument: something (or nothing, if `empty`), either all in braces or with none.
fn braces(toks: &[Token<'_>], ends: &[usize], mut a: usize, mut b: usize, empty: bool) -> Option<()> {
    let space = |i: usize| toks[i].tok == Tok::Whitespace;
    while a < b && space(a) {
        a += 1;
    }
    while a < b && space(b - 1) {
        b -= 1;
    }
    if a < b && toks[a].tok == Tok::LBrace && ends[a] == b - 1 {
        plain(toks, ends, a + 1, b - 1)?;
        return (!trim(&toks[a + 1..b - 1]).is_empty()).then_some(());
    }
    if a == b {
        return empty.then_some(());
    }
    plain(toks, ends, a, b)?;
    while a < b {
        if toks[a].tok == Tok::LBrace {
            return None;
        }
        a = ends[a] + 1;
    }
    Some(())
}

/// The ranges of `toks[from..to]` between its top-level `at`s.
pub(crate) fn split(toks: &[Token<'_>], ends: &[usize], from: usize, to: usize, at: Tok<'_>) -> Vec<(usize, usize)> {
    let mut parts = Vec::new();
    let mut start = from;
    while let Some(k) = top_level(toks, ends, start, to, at) {
        parts.push((start, k));
        start = k + 1;
    }
    parts.push((start, to));
    parts
}

/// The first `at` of `toks[from..to]` outside any brackets.
pub(crate) fn top_level(toks: &[Token<'_>], ends: &[usize], from: usize, to: usize, at: Tok<'_>) -> Option<usize> {
    let mut i = from;
    while i < to {
        if toks[i].tok == at {
            return Some(i);
        }
        i = ends[i] + 1;
    }
    None
}

pub(crate) fn trim<'t, 'a>(mut toks: &'t [Token<'a>]) -> &'t [Token<'a>] {
    while toks.first().is_some_and(|t| t.tok == Tok::Whitespace) {
        toks = &toks[1..];
    }
    while toks.last().is_some_and(|t| t.tok == Tok::Whitespace) {
        toks = &toks[..toks.len() - 1];
    }
    toks
}

/// The text `toks` were read from, `text`.
pub(crate) fn span_text<'t>(text: &'t str, toks: &[Token<'_>]) -> &'t str {
    match (toks.first(), toks.last()) {
        (Some(a), Some(b)) => &text[a.span.start as usize..b.span.end as usize],
        _ => "",
    }
}

/// An argument's text: what's inside its braces, if it's all in braces (which let it have commas).
pub(crate) fn argument<'t>(text: &'t str, toks: &[Token<'_>]) -> &'t str {
    if let [first, .., last] = toks
        && first.tok == Tok::LBrace
        && last.tok == Tok::RBrace
        && components::ends(toks).is_some_and(|ends| ends[0] == toks.len() - 1)
    {
        return span_text(text, trim(&toks[1..toks.len() - 1]));
    }
    span_text(text, toks)
}

/// Whether `text` calls `if()`, `inherit()`, `attr()`, `random-item()` or a function of the author's (`--name()`): a quick look, which
/// a string with such a call in it passes too.
pub(crate) fn calls(text: &str) -> bool {
    let b = text.as_bytes();
    if text.contains('\\') {
        return crate::style::token::tokenize(text)
            .iter()
            .any(|t| matches!(t.tok, Tok::Function(f) if dashed(f) || ["if", "inherit", "attr", "random-item"].iter().any(|n| name_eq(f, n))));
    }
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'-' || c == b'_' || !c.is_ascii();
    b.iter().enumerate().filter(|&(_, &c)| c == b'(').any(|(i, _)| {
        let start = b[..i].iter().rposition(|&c| !word(c)).map_or(0, |k| k + 1);
        let name = &b[start..i];
        name.starts_with(b"--") && name.len() > 2
            || name.eq_ignore_ascii_case(b"if")
            || name.eq_ignore_ascii_case(b"inherit")
            || name.eq_ignore_ascii_case(b"attr")
            || name.eq_ignore_ascii_case(b"random-item")
    })
}

/// The author's functions that `text` calls (`--name()`).
pub(crate) fn called(text: &str) -> Vec<String> {
    if !text.contains("--") && !text.contains('\\') {
        return Vec::new();
    }
    let toks = crate::style::token::tokenize(text);
    let names = toks.iter().filter_map(|t| match t.tok {
        Tok::Function(f) if dashed(f) => Some(name_value(f).into_owned()),
        _ => None,
    });
    names.collect()
}

/// Whether `d` has such a call, which an `@position-try` rule can't work out yet.
pub(crate) fn pending(d: &crate::style::props::Decl) -> bool {
    use crate::style::props::Decl;
    matches!(d, Decl::Pending { value, .. } | Decl::Custom(_, value) if calls(value))
}

/// The warning for one of these calls in `place`, where Ruin doesn't work them out yet.
pub(crate) fn unsupported_in(source: SourceId, span: Span, place: &str) -> Diagnostic {
    Diagnostic::warning(
        "unsupported-value",
        source,
        span,
        format!("`if()`, `inherit()`, `attr()` and functions made with `@function` aren't supported in {place} yet; the declaration is ignored"),
    )
    .with_help("set a custom property to it on the element, and read that here with var()")
}

/// The media query in `if()`'s `media(...)`, from the tokens in its parentheses: a feature on its own
/// (`width > 40em`), or a condition or type as in `@media`.
pub(crate) fn media_test(toks: &[Token<'_>]) -> crate::style::media::QueryList {
    use crate::style::media::QueryList;
    let toks = trim(toks);
    let whole = match toks.first().map(|t| t.tok) {
        Some(Tok::LParen | Tok::Function(_)) => true,
        Some(Tok::Ident(w)) => {
            ["not", "only"].iter().any(|k| name_eq(w, k)) || ["all", "screen", "print"].iter().any(|k| name_eq(w, k))
        }
        _ => false,
    };
    if whole {
        return QueryList::parse(toks);
    }
    let paren = |tok| Token {
        tok,
        span: Span::default(),
        integer: None,
    };
    let mut wrapped = Vec::with_capacity(toks.len() + 2);
    wrapped.push(paren(Tok::LParen));
    wrapped.extend_from_slice(toks);
    wrapped.push(paren(Tok::RParen));
    QueryList::parse(&wrapped)
}

/// The media queries `if()`s ask in `toks`, a sheet's: the sheet keeps them with those of its `@media` rules, so that
/// a change of answer restyles the page.
pub(crate) fn media_tests(toks: &[Token<'_>]) -> Vec<crate::style::media::QueryList> {
    let mut found = Vec::new();
    // `media(` is only ever in an `if()`.
    for (i, t) in toks.iter().enumerate() {
        if !matches!(t.tok, Tok::Function(f) if name_eq(f, "media")) {
            continue;
        }
        let mut depth = 0i32;
        let close = toks[i + 1..].iter().position(|t| {
            match t.tok {
                Tok::Function(_) | Tok::LParen => depth += 1,
                Tok::RParen => depth -= 1,
                _ => {}
            }
            depth < 0
        });
        if let Some(n) = close {
            found.push(media_test(&toks[i + 1..i + 1 + n]));
        }
    }
    found
}
