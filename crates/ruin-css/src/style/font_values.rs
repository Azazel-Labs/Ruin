//! `@font-palette-values` and `@font-feature-values`: what a page names of its fonts' palettes and features, for
//! `font-palette` and `font-variant-alternates` to use.

use crate::dom::{Diagnostic, SourceId, Span};
use crate::hash::FastMap;
use crate::style::ComputedStyle;
use crate::style::computed::{AlternateKind, FeatureValues, FontPalette, PaletteBase, PaletteValues};
use crate::style::layers::LayerOrder;
use crate::style::media::Matches;
use crate::style::sheet::StyleSheet;
use crate::style::token::{Tok, Token, lowercase, name_value, unescape};
use crate::style::values::{ColorValue, Input};
use std::sync::Arc;

/// An `@font-palette-values` rule.
#[derive(Clone, Debug, PartialEq)]
pub struct PaletteRule {
    /// Innermost media group in the declaring sheet.
    pub media: Option<u32>,
    /// Index into the declaring sheet's layers.
    pub layer: Option<u32>,
    /// With its dashes.
    pub name: Arc<str>,
    pub values: PaletteValues,
}

/// An `@font-feature-values` rule.
#[derive(Clone, Debug, PartialEq)]
pub struct FeatureRule {
    /// Innermost media group in the declaring sheet.
    pub media: Option<u32>,
    /// Index into the declaring sheet's layers.
    pub layer: Option<u32>,
    /// The names it gives, each with the families it's for.
    pub values: Vec<FeatureValues>,
}

/// Where a rule is and what's said of it.
struct Report<'d> {
    source: SourceId,
    base: u32,
    diags: &'d mut Vec<Diagnostic>,
}

impl Report<'_> {
    fn warn(&mut self, code: &'static str, span: Span, message: String) {
        self.diags
            .push(Diagnostic::warning(code, self.source, span.offset(self.base), message));
    }

    /// Reads the block `toks`, its declarations with `declaration` (their name in lowercase and their value) and its
    /// at-rules with `at_rule` (their name in lowercase and what's in their block).
    fn block<'t, 'a>(
        &mut self,
        toks: &'t [Token<'a>],
        mut declaration: impl FnMut(&str, &str, &mut Input<'t, 'a>) -> Result<(), String>,
        mut at_rule: impl FnMut(&mut Self, &str, Span, &'t [Token<'a>]),
    ) {
        let mut at = 0;
        while at < toks.len() {
            if matches!(toks[at].tok, Tok::Whitespace | Tok::Semicolon) {
                at += 1;
                continue;
            }
            // To the end of a declaration, or of a block.
            let (start, mut depth) = (at, 0i32);
            let mut open = None;
            while at < toks.len() {
                match toks[at].tok {
                    Tok::Semicolon if depth <= 0 => break,
                    Tok::LBrace => {
                        open = open.or(Some(at));
                        depth += 1;
                    }
                    Tok::RBrace => {
                        depth -= 1;
                        if depth <= 0 && matches!(toks[start].tok, Tok::AtKeyword(_)) {
                            break;
                        }
                    }
                    Tok::Function(_) | Tok::LParen | Tok::LBracket => depth += 1,
                    Tok::RParen | Tok::RBracket => depth -= 1,
                    _ => {}
                }
                at += 1;
            }
            let part = &toks[start..at];
            at += 1;
            let last = part.iter().rev().find(|t| t.tok != Tok::Whitespace).unwrap_or(&part[0]);
            let span = Span {
                start: part[0].span.start,
                end: last.span.end,
            };
            if let Tok::AtKeyword(name) = part[0].tok {
                let inner = open.map_or(&[][..], |o| &part[o - start + 1..]);
                at_rule(self, &lowercase(name), part[0].span, inner);
                continue;
            }
            let mut i = Input::new(part);
            let name = i.ident().filter(|_| i.eat(Tok::Colon));
            let read = match name {
                Some(name) => declaration(&name_value(name), &lowercase(name), &mut i),
                None => Err("expected a name, `:` and a value".into()),
            };
            if let Err(why) = read {
                self.warn("invalid-font-descriptor", span, why);
            }
        }
    }
}

/// The prelude and the block's insides of an at-rule, `toks` after its name.
fn parts<'t, 'a>(toks: &'t [Token<'a>]) -> Option<(&'t [Token<'a>], &'t [Token<'a>])> {
    let open = toks.iter().position(|t| t.tok == Tok::LBrace)?;
    let close = toks.len() - usize::from(toks.last().is_some_and(|t| t.tok == Tok::RBrace));
    Some((&toks[..open], &toks[open + 1..close.max(open + 1)]))
}

/// Parses `@font-palette-values`'s prelude and block, `toks` after the at-keyword.
pub(crate) fn palette_rule(
    toks: &[Token<'_>],
    source: SourceId,
    base: u32,
    span: Span,
    diags: &mut Vec<Diagnostic>,
) -> Option<PaletteRule> {
    let mut report = Report { source, base, diags };
    let bad = "`@font-palette-values` needs a name with two dashes and a block: \
               `@font-palette-values --mine { font-family: ...; override-colors: 0 red }`";
    let Some((prelude, body)) = parts(toks) else {
        report.warn("invalid-font-palette-values", span, bad.into());
        return None;
    };
    let mut i = Input::new(prelude);
    let name = i.ident().map(name_value).filter(|n| n.starts_with("--") && n.len() > 2);
    let Some(name) = name.filter(|_| i.at_end()) else {
        report.warn("invalid-font-palette-values", span, bad.into());
        return None;
    };
    let mut values = PaletteValues {
        families: Arc::from([]),
        base: PaletteBase::Index(0),
        colors: Arc::from([]),
    };
    report.block(
        body,
        |_, name, i| match name {
            "font-family" => {
                values.families = families(i)?.into();
                Ok(())
            }
            "base-palette" => {
                let v = if i.eat_ident("light") {
                    Some(PaletteBase::Light)
                } else if i.eat_ident("dark") {
                    Some(PaletteBase::Dark)
                } else {
                    i.integer().and_then(|n| u16::try_from(n).ok()).map(PaletteBase::Index)
                };
                values.base = v
                    .filter(|_| i.at_end())
                    .ok_or("`base-palette` is `light`, `dark` or a palette's number, the first 0")?;
                Ok(())
            }
            "override-colors" => {
                values.colors = colors(i)
                    .ok_or("`override-colors` is a list of an entry's number and its color, such as `0 red, 3 #08f`")?
                    .into();
                Ok(())
            }
            _ => Err(format!("`{name}` isn't an `@font-palette-values` descriptor")),
        },
        |report, name, span, _| {
            report.warn(
                "unsupported-at-rule",
                span,
                format!("`@{name}` doesn't go in `@font-palette-values`"),
            );
        },
    );
    if values.families.is_empty() {
        let why = "`@font-palette-values` needs a `font-family`; the rule has no effect";
        report.warn("invalid-font-palette-values", span, why.into());
        return None;
    }
    Some(PaletteRule {
        media: None,
        layer: None,
        name: name.into(),
        values,
    })
}

/// The rest of `i`: families' names, separated by commas. Generic ones aren't fonts.
fn families(i: &mut Input<'_, '_>) -> Result<Vec<Arc<str>>, String> {
    let bad = "families here are names: strings or words, separated by commas";
    let mut out = Vec::new();
    loop {
        match i.next() {
            Some(Tok::Str(s)) => out.push(Arc::from(&*unescape(s))),
            Some(Tok::Ident(first)) => {
                let mut name = name_value(first).into_owned();
                let mut words = 1;
                while let Some(word) = i.ident() {
                    name.push(' ');
                    name.push_str(&name_value(word));
                    words += 1;
                }
                let generic = [
                    "serif",
                    "sans-serif",
                    "monospace",
                    "cursive",
                    "fantasy",
                    "system-ui",
                    "math",
                ];
                if words == 1 && generic.iter().any(|g| g.eq_ignore_ascii_case(&name)) {
                    return Err(format!("`{name}` is no one font: name the family"));
                }
                out.push(name.into());
            }
            _ => return Err(bad.into()),
        }
        if i.at_end() {
            return Ok(out);
        }
        if !i.eat(Tok::Comma) {
            return Err(bad.into());
        }
    }
}

/// `override-colors`: entries of a palette and colors for them, by entry, the last for one that's there twice.
fn colors(i: &mut Input<'_, '_>) -> Option<Vec<(u16, [u8; 4])>> {
    let mut out: Vec<(u16, [u8; 4])> = Vec::new();
    loop {
        let entry = u16::try_from(i.integer()?).ok()?;
        // One that depends on an element isn't a palette's.
        let ColorValue::Color(c) = i.color()? else {
            return None;
        };
        let color = [c.r, c.g, c.b, c.a].map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8);
        match out.iter_mut().find(|(e, _)| *e == entry) {
            Some((_, old)) => *old = color,
            None => out.push((entry, color)),
        }
        if i.at_end() {
            out.sort_unstable();
            return Some(out);
        }
        if !i.eat(Tok::Comma) {
            return None;
        }
    }
}

/// Parses `@font-feature-values`'s prelude and block, `toks` after the at-keyword.
pub(crate) fn feature_rule(
    toks: &[Token<'_>],
    source: SourceId,
    base: u32,
    span: Span,
    diags: &mut Vec<Diagnostic>,
) -> Option<FeatureRule> {
    let mut report = Report { source, base, diags };
    let Some((prelude, body)) = parts(toks) else {
        let why = "`@font-feature-values` needs a family and a block: \
                   `@font-feature-values Mine { @styleset { fancy: 1 } }`";
        report.warn("invalid-font-feature-values", span, why.into());
        return None;
    };
    let families: Arc<[Arc<str>]> = match families(&mut Input::new(prelude)) {
        Ok(f) => f.into(),
        Err(why) => {
            report.warn("invalid-font-feature-values", span, why);
            return None;
        }
    };
    let mut values = Vec::new();
    report.block(
        body,
        |_, name, _| {
            Err(match name {
                "font-display" => "`font-display` has no effect here: Ruin draws text in the next font while a face \
                                   loads"
                    .into(),
                _ => format!("`{name}` isn't in a block that says what it names, such as `@styleset {{ {name}: 1 }}`"),
            })
        },
        |report, at, span, inner| {
            let Some(kind) = AlternateKind::ALL.into_iter().find(|k| k.at_rule() == at) else {
                let known = AlternateKind::ALL.map(|k| format!("`@{}`", k.at_rule())).join(", ");
                report.warn(
                    "unsupported-at-rule",
                    span,
                    format!("`@{at}` names none of a font's features: they're {known}"),
                );
                return;
            };
            report.block(
                inner,
                |name, _, i| {
                    let mut numbers = Vec::new();
                    while !i.at_end() {
                        let n = i.integer().and_then(|n| u32::try_from(n).ok());
                        numbers.push(n.ok_or_else(|| format!("`{name}` is one or more whole numbers of at least 0"))?);
                    }
                    let most = match kind {
                        AlternateKind::Styleset => usize::MAX,
                        AlternateKind::CharacterVariant => 2,
                        _ => 1,
                    };
                    if numbers.is_empty() || numbers.len() > most {
                        return Err(format!("`@{at}` takes {} for `{name}`", kind.takes()));
                    }
                    values.push(FeatureValues {
                        families: families.clone(),
                        kind,
                        name: name.into(),
                        numbers: numbers.into(),
                    });
                    Ok(())
                },
                |report, name, span, _| {
                    report.warn("unsupported-at-rule", span, format!("`@{name}` doesn't go in `@{at}`"));
                },
            );
        },
    );
    Some(FeatureRule {
        media: None,
        layer: None,
        values,
    })
}

/// What the page's rules in effect name, in cascade order.
#[derive(Clone, Debug, Default)]
pub(crate) struct Registry {
    palettes: FastMap<Arc<str>, Arc<[PaletteValues]>>,
    features: Arc<[FeatureValues]>,
}

impl Registry {
    pub fn for_sheets(sheets: &[StyleSheet], media: &Matches, layers: &LayerOrder) -> Registry {
        let mut out = Registry::default();
        if sheets
            .iter()
            .all(|s| s.font_palettes.is_empty() && s.font_features.is_empty())
        {
            return out;
        }
        let mut palettes = Vec::new();
        let mut features = Vec::new();
        for (si, sheet) in sheets.iter().enumerate() {
            let place = |media_group, layer| {
                media
                    .active(si, media_group)
                    .then(|| (sheet.origin, layers.placement(si, layer)))
            };
            palettes.extend(
                sheet
                    .font_palettes
                    .iter()
                    .filter_map(|r| Some((place(r.media, r.layer)?, r))),
            );
            features.extend(
                sheet
                    .font_features
                    .iter()
                    .filter_map(|r| Some((place(r.media, r.layer)?, r))),
            );
        }
        // In order of cascade, and of source where that's the same.
        palettes.sort_by_key(|(at, _)| *at);
        features.sort_by_key(|(at, _)| *at);
        let mut named: FastMap<Arc<str>, Vec<PaletteValues>> = FastMap::default();
        for (_, r) in palettes {
            named.entry(r.name.clone()).or_default().push(r.values.clone());
        }
        out.palettes = named.into_iter().map(|(name, v)| (name, v.into())).collect();
        out.features = features.iter().flat_map(|(_, r)| r.values.iter().cloned()).collect();
        out
    }

    /// Gives `style`'s named palette and alternates what the page's rules say of them.
    pub fn compute(&self, style: &mut ComputedStyle) {
        let Some(c) = style.font_control.as_deref() else { return };
        let palette = match &c.palette {
            FontPalette::Named(name, had) => {
                let now = self.palettes.get(name).cloned().unwrap_or_default();
                (!Arc::ptr_eq(&now, had) && now != *had).then(|| FontPalette::Named(name.clone(), now))
            }
            _ => None,
        };
        let alternates = !c.alternates.named.is_empty()
            && !Arc::ptr_eq(&c.alternates.values, &self.features)
            && c.alternates.values != self.features;
        if palette.is_none() && !alternates {
            return;
        }
        style.set_font_controls(|c| {
            if let Some(p) = palette {
                c.palette = p;
            }
            if alternates {
                c.alternates.values = self.features.clone();
            }
        });
    }
}

#[cfg(test)]
mod tests;
