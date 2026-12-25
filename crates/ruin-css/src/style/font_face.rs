//! `@font-face`: a font file for a family, at a weight and style, for some characters.

use crate::dom::{Diagnostic, SourceId, Span};
use crate::style::computed::{FontFeatureSettings, FontVariations};
use crate::style::props;
use crate::style::token::{Tok, Token, lowercase, name_value, tokenize, unescape};
use crate::style::values::Input;
use std::borrow::Cow;
use std::sync::Arc;

/// An `@font-face` rule.
#[derive(Clone, Debug, PartialEq)]
pub struct FontFaceRule {
    /// Innermost media group in the declaring sheet.
    pub media: Option<u32>,
    /// Index into the declaring sheet's layers.
    pub layer: Option<u32>,
    /// `font-family`, as written.
    pub family: Arc<str>,
    /// `src`'s files Ruin can read, in order: the first that loads is the face.
    pub sources: Vec<FontSource>,
    /// `font-weight`: the weights it's for, or `None` for `auto`: any its axis has, or a normal one.
    pub weight: Option<(u16, u16)>,
    /// `font-style` is `italic` or `oblique`.
    pub italic: bool,
    /// The rest of what it says of how its file is drawn.
    pub settings: FaceSettings,
    /// `unicode-range`: the characters it draws, inclusive; every one when empty.
    pub ranges: Arc<[(u32, u32)]>,
    pub display: FontDisplay,
    /// Where it's written, for what's reported about loading it.
    pub source: SourceId,
    pub span: Span,
}

/// How a face draws its font file: `@font-face`'s descriptors besides the family, files, weight, style and characters.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FaceSettings {
    /// `font-width` (`font-stretch`): the widths it's for, in percent, or `None` for `auto`: any its axis has, or a
    /// normal one.
    pub width: Option<(f32, f32)>,
    /// `font-style: oblique` with angles: how far it leans, in degrees; `None` for any its axis has.
    pub slant: Option<(f32, f32)>,
    /// `font-named-instance`: one of the points of its design space the font names; `None` for `auto`.
    pub named_instance: Option<Arc<str>>,
    pub variations: FontVariations,
    pub features: FontFeatureSettings,
    /// `font-language-override`: the OpenType language system its text is set in, but where the text says another.
    pub language: Option<[u8; 4]>,
    /// `size-adjust`: its glyphs' size, 1 for as they are.
    pub size_adjust: Option<f32>,
    /// `ascent-override`, `descent-override` and `line-gap-override`, of the font size; `None` for the font's own.
    pub ascent: Option<f32>,
    pub descent: Option<f32>,
    pub line_gap: Option<f32>,
}

/// One of `src`'s fonts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FontSource {
    /// A file, by its address.
    Url(Arc<str>),
    /// An installed font, by its full or PostScript name.
    Local(Arc<str>),
}

/// `font-display`: what text in a face shows while the face loads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FontDisplay {
    #[default]
    Auto,
    Block,
    Swap,
    Fallback,
    Optional,
}

/// The file formats Ruin reads, by `format()`'s names.
const FORMATS: [&str; 4] = ["truetype", "opentype", "woff2", "collection"];

/// Parses `@font-face`'s prelude and block, `toks` (after the at-keyword) of `text`.
pub(crate) fn rule(
    text: &str,
    toks: &[Token<'_>],
    source: SourceId,
    base: u32,
    span: Span,
    diags: &mut Vec<Diagnostic>,
) -> Option<FontFaceRule> {
    let at = |s: Span| s.offset(base);
    // Tokens' spans are in `text`; diagnostics' are in the page, `base` on.
    let raw = |s: Span| &text[s.start as usize..s.end as usize];
    let open = toks.iter().position(|t| t.tok == Tok::LBrace)?;
    if toks[..open].iter().any(|t| t.tok != Tok::Whitespace) {
        diags.push(Diagnostic::error(
            "invalid-font-face",
            source,
            at(span),
            "`@font-face` takes no prelude: write `@font-face { font-family: ...; src: url(...) }`",
        ));
        return None;
    }
    let close = toks.len() - usize::from(toks.last().is_some_and(|t| t.tok == Tok::RBrace));
    let body = &toks[open + 1..close.max(open + 1)];
    let mut face = FontFaceRule {
        media: None,
        layer: None,
        family: Arc::from(""),
        sources: Vec::new(),
        weight: None,
        italic: false,
        settings: FaceSettings::default(),
        ranges: Arc::from([]),
        display: FontDisplay::Auto,
        source,
        span: at(span),
    };
    let mut had_src = false;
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
        let part: Vec<&Token<'_>> = body[start..end].iter().filter(|t| t.tok != Tok::Whitespace).collect();
        start = end + 1;
        let [first, colon, value @ ..] = &part[..] else {
            if let Some(t) = part.first() {
                diags.push(Diagnostic::warning(
                    "invalid-font-descriptor",
                    source,
                    at(t.span),
                    "expected a descriptor, `:` and a value",
                ));
            }
            continue;
        };
        let (Tok::Ident(name), Tok::Colon, Some(last)) = (&first.tok, &colon.tok, value.last()) else {
            diags.push(Diagnostic::warning(
                "invalid-font-descriptor",
                source,
                at(first.span),
                "expected a descriptor, `:` and a value",
            ));
            continue;
        };
        let name = lowercase(name);
        let whole = Span {
            start: first.span.start,
            end: last.span.end,
        };
        let value = raw(Span {
            start: value[0].span.start,
            end: last.span.end,
        })
        .trim();
        let value = value.strip_suffix("!important").map_or(value, str::trim_end);
        let value = &*unescaped(value);
        let parsed: Result<(), String> = match name.as_ref() {
            "font-family" => family(value).map(|f| face.family = f),
            "src" => {
                had_src = true;
                sources(value).map(|s| face.sources = s)
            }
            "font-weight" => weight(value).map(|w| face.weight = w),
            "font-style" => style(value).map(|(i, slant)| (face.italic, face.settings.slant) = (i, slant)),
            "font-width" | "font-stretch" => width(value).map(|w| face.settings.width = w),
            "font-named-instance" => named_instance(value).map(|n| face.settings.named_instance = n),
            "font-variation-settings" => {
                settings(value, props::variations, "axis tags with numbers").map(|v| face.settings.variations = v)
            }
            "font-feature-settings" => settings(value, props::feature_settings, "feature tags with whole numbers")
                .map(|v| face.settings.features = v),
            "size-adjust" => percent(value).map(|v| face.settings.size_adjust = Some(v)),
            "ascent-override" => metric(value).map(|v| face.settings.ascent = v),
            "descent-override" => metric(value).map(|v| face.settings.descent = v),
            "line-gap-override" => metric(value).map(|v| face.settings.line_gap = v),
            "unicode-range" => ranges(value).map(|r| face.ranges = r.into()),
            "font-display" => display(value).map(|d| face.display = d),
            "font-language-override" => {
                let toks = tokenize(value);
                let mut i = Input::new(&toks);
                match props::font_language(&mut i).filter(|_| i.at_end()) {
                    Some(v) => {
                        face.settings.language = v;
                        Ok(())
                    }
                    None => Err(format!(
                        "`{value}` isn't `normal` or an OpenType language system's tag in quotes, such as 'TRK'"
                    )),
                }
            }
            _ => Err(format!("`{name}` isn't an `@font-face` descriptor")),
        };
        if let Err(reason) = parsed {
            diags.push(Diagnostic::warning(
                "invalid-font-descriptor",
                source,
                at(whole),
                reason,
            ));
        }
    }
    let files = face.sources.iter().any(|s| matches!(s, FontSource::Url(_)));
    if face.family.is_empty() || !files {
        let why = if face.family.is_empty() {
            "`@font-face` needs a `font-family`; the rule has no effect"
        } else if !face.sources.is_empty() {
            "Ruin reads `@font-face` fonts from files, by `url()`, and passes over `local()` ones, as a machine \
             without them does; give the font's file too, or the rule has no effect"
        } else if had_src {
            "none of `src`'s fonts is one Ruin reads (TrueType, OpenType or WOFF2); the rule has no effect"
        } else {
            "`@font-face` needs a `src`; the rule has no effect"
        };
        diags.push(Diagnostic::warning("invalid-font-face", source, at(span), why));
        return None;
    }
    Some(face)
}

/// `v` with its escapes decoded, for the readers below, which take plain text: an escaped name in the letters it
/// stands for, and a string or `url()` as a string whose only escapes are of quotes and backslashes.
fn unescaped(v: &str) -> Cow<'_, str> {
    if !v.contains('\\') {
        return Cow::Borrowed(v);
    }
    let mut out = String::new();
    let quoted = |out: &mut String, s: &str| {
        out.push('"');
        for c in unescape(s).chars() {
            if matches!(c, '"' | '\\') {
                out.push('\\');
            }
            out.push(c);
        }
        out.push('"');
    };
    // A name that's still not one once decoded (`a\,b`) keeps its spelling, and is refused as it's read.
    let name = |out: &mut String, s: &str| {
        let plain = name_value(s);
        let whole = plain.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_');
        out.push_str(if whole { &plain } else { s });
    };
    for t in tokenize(v) {
        match t.tok {
            Tok::Ident(s) => name(&mut out, s),
            Tok::Function(s) => {
                name(&mut out, s);
                out.push('(');
            }
            Tok::Str(s) => quoted(&mut out, s),
            Tok::Url(s) => {
                out.push_str("url(");
                quoted(&mut out, s);
                out.push(')');
            }
            _ => out.push_str(&v[t.span.start as usize..t.span.end as usize]),
        }
    }
    Cow::Owned(out)
}

/// A family name: a string, or words.
fn family(v: &str) -> Result<Arc<str>, String> {
    let bad = || "`font-family` here is one name: a string or words".to_string();
    if let Some((s, rest)) = string(v) {
        return if rest.trim().is_empty() && !s.is_empty() {
            Ok(s.into())
        } else {
            Err(bad())
        };
    }
    let words: Vec<&str> = v.split_whitespace().collect();
    let generic = [
        "serif",
        "sans-serif",
        "monospace",
        "cursive",
        "fantasy",
        "system-ui",
        "inherit",
        "initial",
    ];
    if words.is_empty()
        || words
            .iter()
            .any(|w| !w.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_'))
        || (words.len() == 1 && generic.iter().any(|g| g.eq_ignore_ascii_case(words[0])))
    {
        return Err(bad());
    }
    Ok(words.join(" ").into())
}

/// A quoted string at the start of `v` and what follows it.
fn string(v: &str) -> Option<(String, &str)> {
    let q = v.chars().next().filter(|&c| c == '"' || c == '\'')?;
    let mut out = String::new();
    let mut chars = v[1..].char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '\\' => out.extend(chars.next().map(|(_, c)| c)),
            c if c == q => return Some((out, &v[1 + i + 1..])),
            c => out.push(c),
        }
    }
    None
}

/// `src`'s list: the fonts Ruin reads, in order. Unreadable formats and technologies are left out, as a browser
/// leaves them; a malformed entry fails the whole descriptor.
fn sources(v: &str) -> Result<Vec<FontSource>, String> {
    let mut out = Vec::new();
    for entry in split_commas(v) {
        let entry = entry.trim();
        let lower = entry.to_ascii_lowercase();
        let bad = || format!("`{entry}` isn't a `url(...)` or `local(...)` font");
        if lower.starts_with("local(") {
            let inner = entry[6..].strip_suffix(')').ok_or_else(bad)?.trim();
            let name = match string(inner) {
                Some((s, rest)) if rest.trim().is_empty() => s,
                Some(_) => return Err(bad()),
                None => inner.split_whitespace().collect::<Vec<_>>().join(" "),
            };
            if name.is_empty() {
                return Err(bad());
            }
            out.push(FontSource::Local(name.into()));
            continue;
        }
        let (url, rest) = url(entry).ok_or_else(bad)?;
        // The hints after it: `format(...)` and `tech(...)`, each once.
        let mut rest = rest.trim();
        let mut readable = true;
        while !rest.is_empty() {
            let lower = rest.to_ascii_lowercase();
            let after = if let Some(r) = lower.strip_prefix("format(") {
                let end = r.find(')').ok_or_else(bad)?;
                let args = &rest[7..7 + end];
                let name = string(args.trim())
                    .map_or_else(|| args.trim().to_ascii_lowercase(), |(s, _)| s.to_ascii_lowercase());
                readable &= FORMATS.contains(&name.as_str());
                &rest[7 + end + 1..]
            } else if let Some(r) = lower.strip_prefix("tech(") {
                let end = r.find(')').ok_or_else(bad)?;
                let args = &rest[5..5 + end];
                readable &= args.split(',').all(|t| {
                    matches!(
                        t.trim().to_ascii_lowercase().as_str(),
                        "variations"
                            | "features-opentype"
                            | "color-colrv0"
                            | "color-colrv1"
                            | "color-svg"
                            | "color-sbix"
                            | "color-cbdt"
                            | "color-cpal"
                    )
                });
                &rest[5 + end + 1..]
            } else {
                return Err(bad());
            };
            rest = after.trim();
        }
        if readable {
            out.push(FontSource::Url(url.into()));
        }
    }
    Ok(out)
}

/// A `url(...)` at the start of `v`, quoted or not, and what follows it.
fn url(v: &str) -> Option<(String, &str)> {
    if !v.get(..4)?.eq_ignore_ascii_case("url(") {
        return None;
    }
    let inner = v[4..].trim_start();
    if let Some((s, rest)) = string(inner) {
        let rest = rest.trim_start().strip_prefix(')')?;
        return (!s.is_empty()).then_some((s, rest));
    }
    let end = inner.find(')')?;
    let s = inner[..end].trim();
    (!s.is_empty() && !s.contains(char::is_whitespace)).then(|| (s.to_string(), &inner[end + 1..]))
}

/// `v` split at its commas outside parentheses and strings.
fn split_commas(v: &str) -> Vec<&str> {
    let (mut parts, mut depth, mut quote, mut from) = (Vec::new(), 0i32, None, 0);
    let mut chars = v.char_indices();
    while let Some((i, c)) = chars.next() {
        match (quote, c) {
            (Some(_), '\\') => {
                chars.next();
            }
            (Some(q), c) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(c),
            (None, '(') => depth += 1,
            (None, ')') => depth -= 1,
            (None, ',') if depth == 0 => {
                parts.push(&v[from..i]);
                from = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&v[from..]);
    parts
}

/// `font-weight`: `auto`, or one or two weights (`normal`, `bold` or 1 to 1000).
fn weight(v: &str) -> Result<Option<(u16, u16)>, String> {
    let one = |w: &str| -> Option<u16> {
        match w.to_ascii_lowercase().as_str() {
            "normal" => Some(400),
            "bold" => Some(700),
            w => w
                .parse::<f32>()
                .ok()
                .filter(|w| (1.0..=1000.0).contains(w))
                .map(|w| w.round() as u16),
        }
    };
    let words: Vec<&str> = v.split_whitespace().collect();
    let bad = || format!("`{v}` isn't a weight or two: `normal`, `bold`, 1 to 1000, or `auto`");
    match words[..] {
        [w] if w.eq_ignore_ascii_case("auto") => Ok(None),
        [w] => one(w).map(|w| Some((w, w))).ok_or_else(bad),
        [a, b] => {
            let (a, b) = (one(a).ok_or_else(bad)?, one(b).ok_or_else(bad)?);
            Ok(Some((a.min(b), a.max(b))))
        }
        _ => Err(bad()),
    }
}

/// What `font-style` says: whether it's for leaning text, and the angles it leans, where it says.
type Style = (bool, Option<(f32, f32)>);

/// `font-style`: `auto`, `normal`, `italic`, or `oblique` with an angle or two.
fn style(v: &str) -> Result<Style, String> {
    let bad = || format!("`{v}` isn't `normal`, `italic` or `oblique` with an angle or two");
    let toks = tokenize(v);
    let mut i = Input::new(&toks);
    let word = i.ident().map(lowercase).ok_or_else(bad)?;
    let style = match word.as_ref() {
        // Nothing said: a font with an axis for it leans as far as that goes.
        "auto" => (false, None),
        "normal" => (false, Some((0.0, 0.0))),
        "italic" => (true, None),
        "oblique" => {
            let mut angle = |default| {
                if i.at_end() {
                    return Ok(default);
                }
                i.angle().filter(|a| (-90.0..=90.0).contains(a)).ok_or_else(bad)
            };
            let a = angle(14.0)?;
            let b = angle(a)?;
            // One that starts upright is for upright text too.
            (a.min(b) > 0.0 || a.max(b) < 0.0, Some((a.min(b), a.max(b))))
        }
        _ => return Err(bad()),
    };
    if i.at_end() { Ok(style) } else { Err(bad()) }
}

/// `font-width`: `auto`, or one or two widths, keywords or percentages.
fn width(v: &str) -> Result<Option<(f32, f32)>, String> {
    let bad = || format!("`{v}` isn't a width or two, such as `condensed`, `75%` or `75% 125%`, or `auto`");
    let toks = tokenize(v);
    let mut i = Input::new(&toks);
    if i.eat_ident("auto") && i.at_end() {
        return Ok(None);
    }
    let mut one = || match i.peek()? {
        Tok::Percentage(p) if p >= 0.0 => {
            i.next();
            Some(p)
        }
        Tok::Ident(k) => {
            i.next();
            props::width_keyword(&lowercase(k))
        }
        _ => None,
    };
    let a = one().ok_or_else(bad)?;
    let b = one().unwrap_or(a);
    if i.at_end() {
        Ok(Some((a.min(b), a.max(b))))
    } else {
        Err(bad())
    }
}

/// `font-named-instance`: `auto`, or a name in quotes.
fn named_instance(v: &str) -> Result<Option<Arc<str>>, String> {
    if v.eq_ignore_ascii_case("auto") {
        return Ok(None);
    }
    match string(v) {
        Some((name, "")) => Ok(Some(name.into())),
        _ => Err(format!("`{v}` isn't the name of an instance in quotes, or `auto`")),
    }
}

/// Settings `read` reads the whole of `v` as; `what` they are, if it can't.
fn settings<T>(v: &str, read: impl FnOnce(&mut Input<'_, '_>) -> Option<T>, what: &str) -> Result<T, String> {
    let toks = tokenize(v);
    let mut i = Input::new(&toks);
    read(&mut i)
        .filter(|_| i.at_end())
        .ok_or_else(|| format!("`{v}` isn't `normal` or a list of {what}, each tag four characters in quotes"))
}

/// A percentage of at least 0, as a share.
fn percent(v: &str) -> Result<f32, String> {
    match tokenize(v)[..] {
        [
            Token {
                tok: Tok::Percentage(p),
                ..
            },
        ] if p >= 0.0 => Ok(p / 100.0),
        _ => Err(format!("`{v}` isn't a percentage of at least 0")),
    }
}

/// `normal`, or a percentage of the font size.
fn metric(v: &str) -> Result<Option<f32>, String> {
    if v.eq_ignore_ascii_case("normal") {
        Ok(None)
    } else {
        percent(v).map(Some)
    }
}

/// `unicode-range`: `U+` code points, ranges (`U+0-7F`) and wildcards (`U+4??`).
fn ranges(v: &str) -> Result<Vec<(u32, u32)>, String> {
    let mut out = Vec::new();
    for part in v.split(',') {
        let part = part.trim();
        let bad = || format!("`{part}` isn't a unicode range like `U+0-7F` or `U+4??`");
        let hex = part
            .strip_prefix("U+")
            .or_else(|| part.strip_prefix("u+"))
            .ok_or_else(bad)?;
        let digits = |s: &str| !s.is_empty() && s.len() <= 6 && s.chars().all(|c| c.is_ascii_hexdigit());
        let (lo, hi) = if let Some((a, b)) = hex.split_once('-') {
            if !digits(a) || !digits(b) {
                return Err(bad());
            }
            (
                u32::from_str_radix(a, 16).map_err(|_| bad())?,
                u32::from_str_radix(b, 16).map_err(|_| bad())?,
            )
        } else {
            let wild = hex.trim_end_matches('?');
            let n = hex.len() - wild.len();
            if hex.len() > 6 || (wild.is_empty() && n == 0) || (!wild.is_empty() && !digits(wild)) {
                return Err(bad());
            }
            let base = if wild.is_empty() {
                0
            } else {
                u32::from_str_radix(wild, 16).map_err(|_| bad())?
            };
            let shift = 4 * n as u32;
            (base << shift, (base << shift) | ((1u32 << shift) - 1))
        };
        if lo > hi || lo > 0x10FFFF {
            return Err(bad());
        }
        out.push((lo, hi.min(0x10FFFF)));
    }
    Ok(out)
}

/// `font-display`'s keyword.
fn display(v: &str) -> Result<FontDisplay, String> {
    Ok(match v.to_ascii_lowercase().as_str() {
        "auto" => FontDisplay::Auto,
        "block" => FontDisplay::Block,
        "swap" => FontDisplay::Swap,
        "fallback" => FontDisplay::Fallback,
        "optional" => FontDisplay::Optional,
        _ => return Err(format!("`{v}` isn't `auto`, `block`, `swap`, `fallback` or `optional`")),
    })
}

#[cfg(test)]
mod tests;
