//! `@import`: the sheets a sheet names, and the place each one's rules go.
//!
//! An imported sheet is read like any other and stays a sheet of its own, before the one that names it. What the rule
//! says of it (a media query, a layer) is put around its rules as it's read, as is what was around the sheet that names
//! it. It also declares the layers the sheets before it had declared by then, so that all layers keep the order they'd
//! have in one sheet.

use std::borrow::Cow;
use std::fmt::Write as _;
use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};

use super::*;
use crate::style::address;
use crate::style::media::{Group, QueryList};

/// What an import's layer is called when the rule doesn't name it, before a number of its own.
const UNNAMED: &str = "-ruin-import-";

/// A media query around a sheet's rules, and how it's written.
#[derive(Clone, Debug)]
pub(super) struct Condition {
    query: QueryList,
    text: Arc<str>,
}

/// A layer declared before a sheet's own, and the media queries it was declared in.
#[derive(Clone, Debug)]
struct Earlier {
    path: Vec<Arc<str>>,
    media: Vec<Condition>,
}

/// Where a sheet is: its address, and what's around its rules when another sheet imports it.
#[derive(Clone, Debug, Default)]
pub struct Place {
    address: Option<Arc<str>>,
    /// All of them have to match.
    media: Vec<Condition>,
    /// The layer its rules are in, from the outermost; empty for none.
    layer: Vec<Arc<str>>,
    earlier: Arc<Vec<Earlier>>,
}

/// An `@import`: a sheet to be read, and its place.
#[derive(Clone, Debug)]
pub struct Import {
    /// The sheet's address, as the page would write it.
    pub address: Arc<str>,
    /// The rule, in the source of the sheet that has it.
    pub span: Span,
    pub place: Arc<Place>,
}

impl Place {
    /// The place of a sheet at `address` that no other imports.
    pub fn at(address: &str) -> Place {
        Place {
            address: Some(address.into()),
            ..Place::default()
        }
    }

    /// The sheet's address, which the addresses in it are from. `None` for the page's own, and for a sheet a host made.
    pub fn address(&self) -> Option<&Arc<str>> {
        self.address.as_ref()
    }

    /// Whether nothing is around the sheet's rules.
    pub(super) fn is_plain(&self) -> bool {
        self.media.is_empty() && self.layer.is_empty() && self.earlier.is_empty()
    }

    /// `css`, the text of a sheet in this place, as a sheet that's the same without it: for a copy of a page whose
    /// sheets are all given to it. `imports` is the text of each of its `@import`s, whose sheets are given too.
    pub fn written<'a>(&self, css: &'a str, imports: &[std::ops::Range<usize>]) -> Cow<'a, str> {
        let mut text = Cow::Borrowed(css);
        for r in imports.iter().rev().filter(|r| css.get((*r).clone()).is_some()) {
            text.to_mut().replace_range(r.clone(), "");
        }
        if let Some(sheet) = &self.address {
            match address::rewrite(&text, sheet) {
                Cow::Borrowed(_) => {}
                Cow::Owned(t) => text = t.into(),
            }
        }
        if self.is_plain() {
            return text;
        }
        let mut out = String::new();
        let mut put = |media: &[Condition], path: &[Arc<str>], body: Option<&str>| {
            for m in media {
                let _ = write!(out, "@media {} {{ ", m.text);
            }
            match (path, body) {
                ([], body) => out.push_str(body.unwrap_or_default()),
                (path, None) => drop(write!(out, "@layer {};", Path(path))),
                (path, Some(body)) => drop(write!(out, "@layer {} {{\n{body}\n}}", Path(path))),
            }
            out.extend(media.iter().map(|_| "\n}"));
            out.push('\n');
        };
        for e in &*self.earlier {
            put(&e.media, &e.path, None);
        }
        put(&self.media, &self.layer, Some(&text));
        out.into()
    }
}

/// A layer's name as it's written.
struct Path<'a>(&'a [Arc<str>]);

impl std::fmt::Display for Path<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (i, name) in self.0.iter().enumerate() {
            if i > 0 {
                f.write_char('.')?;
            }
            for (i, c) in name.chars().enumerate() {
                match c {
                    '-' | '_' => f.write_char(c)?,
                    c if c.is_ascii_alphabetic() || !c.is_ascii() || (i > 0 && c.is_ascii_digit()) => {
                        f.write_char(c)?
                    }
                    c => write!(f, "\\{:x} ", c as u32)?,
                }
            }
        }
        Ok(())
    }
}

/// A layer's name, unless it's one that an `@import` without a name was given.
pub fn layer_name(name: Option<&Arc<str>>) -> Option<&Arc<str>> {
    name.filter(|n| !n.starts_with(UNNAMED))
}

/// A sheet's layers as they're declared.
#[derive(Default)]
pub(super) struct Layers {
    pub layers: Vec<Layer>,
    named: crate::hash::FastMap<(Option<u32>, Arc<str>), u32>,
    pub declarations: Vec<LayerDeclaration>,
}

impl Layers {
    pub fn register(&mut self, parent: Option<u32>, media: Option<u32>, path: Vec<Arc<str>>) -> u32 {
        layers::register(
            &mut self.layers,
            &mut self.named,
            &mut self.declarations,
            parent,
            media,
            path,
        )
    }
}

/// The start of a sheet, where its imports are.
pub(super) struct Imports<'p> {
    place: &'p Place,
    earlier: Arc<Vec<Earlier>>,
    /// Whether an `@import` may still come: only `@layer` names may be before it.
    open: bool,
    pub list: Vec<Import>,
}

/// Puts `media`, all of which have to match, into a sheet's groups: the innermost.
fn within(media: &[Condition], groups: &mut Vec<Group>, mut parent: Option<u32>) -> Option<u32> {
    for m in media {
        groups.push(Group {
            parent,
            query: m.query.clone(),
        });
        parent = Some(groups.len() as u32 - 1);
    }
    parent
}

impl<'p> Imports<'p> {
    /// Starts a sheet in `place`: what's around its rules is put into `layers` and `groups`. Returns the layer and the
    /// media group its rules are in.
    pub fn start(
        place: &'p Place,
        layers: &mut Layers,
        groups: &mut Vec<Group>,
    ) -> (Imports<'p>, Option<u32>, Option<u32>) {
        for e in &*place.earlier {
            let media = within(&e.media, groups, None);
            layers.register(None, media, e.path.clone());
        }
        let media = within(&place.media, groups, None);
        let layer = (!place.layer.is_empty()).then(|| layers.register(None, media, place.layer.clone()));
        let mut imports = Imports {
            place,
            earlier: Arc::clone(&place.earlier),
            open: true,
            list: Vec::new(),
        };
        if layer.is_some() {
            imports.declare(&[], &[]);
        }
        (imports, layer, media)
    }

    /// No more may come: another rule did.
    pub fn close(&mut self) {
        self.open = false;
    }

    /// A layer declared in the sheet, for the imports after it.
    pub fn declare(&mut self, path: &[Arc<str>], media: &[Condition]) {
        if self.open {
            Arc::make_mut(&mut self.earlier).push(Earlier {
                path: [&self.place.layer, path].concat(),
                media: [&self.place.media, media].concat(),
            });
        }
    }

    /// Reads the `@import` of `toks`, its tokens up to the `;`.
    #[expect(clippy::too_many_arguments, reason = "a sheet's parser in parts")]
    pub fn rule(
        &mut self,
        text: &str,
        toks: &[Token<'_>],
        (source, base, span): (SourceId, u32, Span),
        top: bool,
        around: (Option<u32>, Option<u32>),
        layers: &mut Layers,
        groups: &mut Vec<Group>,
        atoms: &mut Atoms,
        diags: &mut Vec<Diagnostic>,
    ) {
        let whole = Span {
            start: span.start,
            end: toks.last().map_or(span.end, |t| t.span.end),
        };
        let at = whole.offset(base);
        if !top || !self.open {
            diags.push(
                Diagnostic::error(
                    "misplaced-import",
                    source,
                    at,
                    "`@import` comes before a sheet's other rules; this one is ignored",
                )
                .with_help("move it to the top of the sheet: only `@charset` and `@layer` names may be before it"),
            );
            return;
        }
        let Some((address, rest)) = address(toks) else {
            diags.push(
                Diagnostic::error(
                    "invalid-import",
                    source,
                    at,
                    "`@import` needs a sheet's address first; it's ignored",
                )
                .with_help("for example `@import \"theme.css\" layer(theme) supports(display: grid) (width > 600px);`"),
            );
            return;
        };
        let (path, rest) = self.layer(rest, text, span);
        let (supported, rest) = supported(text, rest, atoms);
        let mut media = Vec::new();
        if let (Some(a), Some(b)) = (rest.first(), rest.last()) {
            media.push(Condition {
                query: QueryList::parse_reported(rest, source, at, diags),
                text: text[a.span.start as usize..b.span.end as usize].into(),
            });
        }
        let place = |layer: &[Arc<str>], earlier| Place {
            address: Some(Arc::clone(&address)),
            media: [&self.place.media, &*media].concat(),
            layer: [&self.place.layer, layer].concat(),
            earlier,
        };
        if supported {
            self.list.push(Import {
                address: Arc::clone(&address),
                span: Span {
                    end: at.end + u32::from(text.as_bytes().get(whole.end as usize) == Some(&b';')),
                    ..at
                },
                place: Arc::new(place(path.as_deref().unwrap_or_default(), Arc::clone(&self.earlier))),
            });
        }
        // The layer is there whether or not its sheet ever is.
        if let Some(path) = path {
            self.declare(&path, &media);
            let group = within(&media, groups, around.1);
            layers.register(around.0, group, path);
        }
    }

    /// `layer` or `layer(name)`, if it's next: the layer's name, and what's after it.
    fn layer<'t, 'a>(&self, toks: &'t [Token<'a>], text: &str, span: Span) -> (Option<Vec<Arc<str>>>, &'t [Token<'a>]) {
        match toks.first().map(|t| t.tok) {
            Some(Tok::Ident(n)) if lowercase(n) == "layer" => {
                // One of its own, which all sheets it imports in turn have to be able to name.
                let hash =
                    BuildHasherDefault::<DefaultHasher>::default().hash_one((text, span.start, &self.place.address));
                (Some(vec![format!("{UNNAMED}{hash:x}").into()]), trim(&toks[1..]))
            }
            Some(Tok::Function(f)) if lowercase(f) == "layer" => {
                let names = arguments(toks).and_then(|(inner, rest)| {
                    let names = layers::names(inner, true)?.pop().filter(|n| !n.is_empty())?;
                    Some((names, rest))
                });
                match names {
                    Some((names, rest)) => (Some(names), rest),
                    // It's a media query then, one that never matches.
                    None => (None, toks),
                }
            }
            _ => (None, toks),
        }
    }
}

/// `supports(...)`, if it's next: whether Ruin does, and what's after it.
fn supported<'t, 'a>(text: &str, toks: &'t [Token<'a>], atoms: &mut Atoms) -> (bool, &'t [Token<'a>]) {
    match toks.first().map(|t| t.tok) {
        Some(Tok::Function(f)) if lowercase(f) == "supports" => {}
        _ => return (true, toks),
    }
    match arguments(toks) {
        Some((inner, rest)) => {
            let yes = supports::evaluate(text, inner, atoms);
            (
                yes.unwrap_or_else(|| supports::supported_declaration(text, inner)),
                rest,
            )
        }
        None => (false, &[]),
    }
}

/// The sheet's address at the start of `toks`, as the page would write it, and what's after it.
fn address<'t, 'a>(toks: &'t [Token<'a>]) -> Option<(Arc<str>, &'t [Token<'a>])> {
    let toks = trim(toks);
    let (written, rest) = match toks.first()?.tok {
        Tok::Str(s) | Tok::Url(s) => (crate::style::token::unescape(s), &toks[1..]),
        Tok::Function(f) if crate::style::token::name_eq(f, "url") => {
            let (inner, rest) = arguments(toks)?;
            let [Token { tok: Tok::Str(s), .. }] = inner else {
                return None;
            };
            (crate::style::token::unescape(s), rest)
        }
        _ => return None,
    };
    if written.is_empty() || rest.iter().any(|t| matches!(t.tok, Tok::LBrace | Tok::RBrace)) {
        return None;
    }
    Some((address::here(written.into()).into(), trim(rest)))
}

/// What's in the parentheses of the function at the start of `toks`, and what's after them.
fn arguments<'t, 'a>(toks: &'t [Token<'a>]) -> Option<(&'t [Token<'a>], &'t [Token<'a>])> {
    let end = *components::ends(toks)?.first()?;
    Some((trim(&toks[1..end]), trim(&toks[end + 1..])))
}

/// `toks` without the space around them.
fn trim<'t, 'a>(toks: &'t [Token<'a>]) -> &'t [Token<'a>] {
    let start = toks.iter().position(|t| t.tok != Tok::Whitespace).unwrap_or(toks.len());
    let end = toks
        .iter()
        .rposition(|t| t.tok != Tok::Whitespace)
        .map_or(start, |i| i + 1);
    &toks[start..end]
}

#[cfg(test)]
mod tests;
