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
use crate::cook::wire::{Chain, Reader, Wire, Writer, read_chain, write_chain};
use crate::hash::FastSet;
use crate::style::WEB;
use crate::style::address;
use crate::style::media::{Group, QueryList};

/// What an import's layer is called when the rule doesn't name it, before a number of its own.
const UNNAMED: &str = "-ruin-import-";

/// How many sheets one sheet can import, and a whole page.
pub const MOST_IMPORTS: usize = 256;

/// A layer's name, from the outermost it's in.
type LayerPath = Vec<Arc<str>>;

/// A media query around a sheet's rules, and how it's written.
#[derive(Debug)]
pub(super) struct Condition {
    query: QueryList,
    text: Arc<str>,
}

/// What an `@import` puts around its sheet's rules, in what's around the sheet it's in: shared by all that are in it.
#[derive(Debug)]
struct Around {
    outer: Option<Arc<Around>>,
    media: Option<Arc<Condition>>,
    /// The layer's name, empty for none.
    layer: Vec<Arc<str>>,
    /// What it comes to written out, with what's around it.
    size: u64,
}

/// A layer declared before a sheet's own, after those before it: a chain, which all sheets after it share.
struct Earlier {
    before: Option<Arc<Earlier>>,
    /// Around the sheet that declares it.
    around: Option<Arc<Around>>,
    media: Option<Arc<Condition>>,
    path: Vec<Arc<str>>,
    /// What it comes to written out, with those before it.
    size: u64,
}

/// Where a sheet is: its address, and what's around its rules when another sheet imports it.
#[derive(Clone, Debug, Default)]
pub struct Place {
    address: Option<Arc<str>>,
    around: Option<Arc<Around>>,
    /// The last layer declared before the sheet's own.
    earlier: Option<Arc<Earlier>>,
    /// See [`Place::on_web`].
    web: bool,
}

/// About what a layer's name and a media query come to written out, in bytes.
fn size(layer: &[Arc<str>], media: Option<&Arc<Condition>>) -> u64 {
    let words = layer.iter().chain(media.map(|m| &m.text));
    words.map(|w| w.len() as u64 + 8).sum()
}

impl Around {
    fn new(outer: Option<Arc<Around>>, media: Option<Arc<Condition>>, layer: Vec<Arc<str>>) -> Around {
        Around {
            size: size(&layer, media.as_ref()).saturating_add(outer.as_ref().map_or(0, |a| a.size)),
            outer,
            media,
            layer,
        }
    }

    /// `around` and what's around it, the outermost first.
    fn all(around: Option<&Arc<Around>>) -> Vec<&Around> {
        let mut all: Vec<_> = std::iter::successors(around, |a| a.outer.as_ref())
            .map(|a| &**a)
            .collect();
        all.reverse();
        all
    }
}

impl Earlier {
    fn new(
        before: Option<Arc<Earlier>>,
        around: Option<Arc<Around>>,
        media: Option<Arc<Condition>>,
        path: Vec<Arc<str>>,
    ) -> Earlier {
        Earlier {
            size: size(&path, media.as_ref())
                .saturating_add(around.as_ref().map_or(0, |a| a.size))
                .saturating_add(before.as_ref().map_or(0, |e| e.size)),
            before,
            around,
            media,
            path,
        }
    }

    /// `last` and the layers before it, the first first.
    fn all(last: Option<&Arc<Earlier>>) -> Vec<&Earlier> {
        let mut all: Vec<_> = std::iter::successors(last, |e| e.before.as_ref())
            .map(|e| &**e)
            .collect();
        all.reverse();
        all
    }

    /// The media queries it's in and its whole name.
    fn written(&self) -> (Vec<&Condition>, Vec<Arc<str>>) {
        let around = Around::all(self.around.as_ref());
        let media = around
            .iter()
            .filter_map(|a| a.media.as_deref())
            .chain(self.media.as_deref());
        let path = around.iter().flat_map(|a| &a.layer).chain(&self.path);
        (media.collect(), path.cloned().collect())
    }
}

impl std::fmt::Debug for Earlier {
    /// Without those before it, which may be very many.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Earlier({}, {})", Path(&self.path), self.size)
    }
}

impl Drop for Earlier {
    /// One at a time: a long chain must not consume the call stack.
    fn drop(&mut self) {
        let mut next = self.before.take();
        while let Some(e) = next {
            next = Arc::into_inner(e).and_then(|mut e| e.before.take());
        }
    }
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

    /// The same place, on a page of the web's when `web`, which takes the feature of that name: one that the browser component shows, and that was written for
    /// browsers. Its sheets, and those they import, may have rules that no standard has but such pages count on, such as
    /// those for `::-webkit-scrollbar`. A page written for Ruin is told what to write instead.
    pub fn on_web(self, web: bool) -> Place {
        Place {
            web: web && WEB,
            ..self
        }
    }

    /// Whether the sheet's page is one of the web's ([`Place::on_web`]).
    pub fn is_on_web(&self) -> bool {
        WEB && self.web
    }

    /// The sheet's address, which the addresses in it are from. `None` for the page's own, and for a sheet a host made.
    pub fn address(&self) -> Option<&Arc<str>> {
        self.address.as_ref()
    }

    /// Whether nothing is around the sheet's rules.
    pub(super) fn is_plain(&self) -> bool {
        self.around.is_none() && self.earlier.is_none()
    }

    /// About how long what's around the sheet's rules, and before them, is written out, in bytes: it's in each sheet that
    /// has it around it.
    pub fn size(&self) -> u64 {
        let around = self.around.as_ref().map_or(0, |a| a.size);
        around.saturating_add(self.earlier.as_ref().map_or(0, |e| e.size))
    }

    /// The media queries around the sheet's rules, all of which have to match, and the layer they're in, empty for none.
    fn around(&self) -> (Vec<&Condition>, Vec<Arc<str>>) {
        let around = Around::all(self.around.as_ref());
        (
            around.iter().filter_map(|a| a.media.as_deref()).collect(),
            around.iter().flat_map(|a| a.layer.iter().cloned()).collect(),
        )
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
        let mut put = |(media, path): (Vec<&Condition>, Vec<Arc<str>>), body: Option<&str>| {
            for m in &media {
                let _ = write!(out, "@media {} {{ ", m.text);
            }
            match (&*path, body) {
                ([], body) => out.push_str(body.unwrap_or_default()),
                (path, None) => drop(write!(out, "@layer {};", Path(path))),
                (path, Some(body)) => drop(write!(out, "@layer {} {{\n{body}\n}}", Path(path))),
            }
            out.extend(media.iter().map(|_| "\n}"));
            out.push('\n');
        };
        for e in Earlier::all(self.earlier.as_ref()) {
            put(e.written(), None);
        }
        put(self.around(), Some(&text));
        out.into()
    }
}

crate::cook::wire::wire! {
    struct Import { address, span, place }
}

impl Wire for Place {
    fn write(&self, w: &mut Writer<'_>) {
        let Place {
            address,
            around,
            earlier,
            web,
        } = self;
        address.write(w);
        write_chain(around.as_ref(), w);
        write_chain(earlier.as_ref(), w);
        web.write(w);
    }
    fn read(r: &mut Reader<'_>) -> Option<Self> {
        Some(Place {
            address: <_>::read(r)?,
            around: read_chain(r)?,
            earlier: read_chain(r)?,
            web: <_>::read(r)?,
        })
    }
}

impl Chain for Condition {
    fn before(&self) -> Option<&Arc<Self>> {
        None
    }
    fn write_own(&self, w: &mut Writer<'_>) {
        let Condition { query, text } = self;
        query.write(w);
        text.write(w);
    }
    fn read_own(_: Option<Arc<Self>>, r: &mut Reader<'_>) -> Option<Self> {
        Some(Condition {
            query: <_>::read(r)?,
            text: <_>::read(r)?,
        })
    }
}

impl Chain for Around {
    fn before(&self) -> Option<&Arc<Self>> {
        self.outer.as_ref()
    }
    fn write_own(&self, w: &mut Writer<'_>) {
        // `new` works the size out.
        let Around {
            outer: _,
            media,
            layer,
            size: _,
        } = self;
        write_chain(media.as_ref(), w);
        layer.write(w);
    }
    fn read_own(outer: Option<Arc<Self>>, r: &mut Reader<'_>) -> Option<Self> {
        Some(Around::new(outer, read_chain(r)?, <_>::read(r)?))
    }
}

impl Chain for Earlier {
    fn before(&self) -> Option<&Arc<Self>> {
        self.before.as_ref()
    }
    fn write_own(&self, w: &mut Writer<'_>) {
        let Earlier {
            before: _,
            around,
            media,
            path,
            size: _,
        } = self;
        write_chain(around.as_ref(), w);
        write_chain(media.as_ref(), w);
        path.write(w);
    }
    fn read_own(before: Option<Arc<Self>>, r: &mut Reader<'_>) -> Option<Self> {
        Some(Earlier::new(before, read_chain(r)?, read_chain(r)?, <_>::read(r)?))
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
    named: crate::hash::SlimMap<(Option<u32>, Arc<str>), u32>,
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
    earlier: Option<Arc<Earlier>>,
    /// The layers the sheet has declared, each with the media query it was in: once is enough.
    declared: FastSet<(LayerPath, Option<Arc<str>>)>,
    /// Whether an `@import` may still come: only `@layer` names may be before it.
    open: bool,
    /// Whether there were more than a sheet can have.
    full: bool,
    pub list: Vec<Import>,
}

/// Puts `media`, all of which have to match, into a sheet's groups: the innermost.
fn within<'a>(
    media: impl IntoIterator<Item = &'a Condition>,
    groups: &mut Vec<Group>,
    mut parent: Option<u32>,
) -> Option<u32> {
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
        for e in Earlier::all(place.earlier.as_ref()) {
            let (media, path) = e.written();
            let media = within(media, groups, None);
            layers.register(None, media, path);
        }
        let (media, path) = place.around();
        let media = within(media, groups, None);
        let layer = (!path.is_empty()).then(|| layers.register(None, media, path));
        let mut imports = Imports {
            place,
            earlier: place.earlier.clone(),
            declared: FastSet::default(),
            open: true,
            full: false,
            list: Vec::new(),
        };
        if layer.is_some() {
            imports.declare(&[], None);
        }
        (imports, layer, media)
    }

    /// No more may come: another rule did.
    pub fn close(&mut self) {
        self.open = false;
    }

    /// A layer declared in the sheet, for the imports after it.
    pub fn declare(&mut self, path: &[Arc<str>], media: Option<&Arc<Condition>>) {
        if !self.open || self.full {
            return;
        }
        let whenever = (path.to_vec(), None);
        if self.declared.contains(&whenever) {
            return;
        }
        let new = self.declared.insert(match media {
            Some(m) => (path.to_vec(), Some(Arc::clone(&m.text))),
            None => whenever,
        });
        if !new {
            return;
        }
        let around = self.place.around.clone();
        let before = self.earlier.take();
        self.earlier = Some(Arc::new(Earlier::new(before, around, media.cloned(), path.to_vec())));
    }

    /// Reads the `@import` of `toks`, its tokens up to the `;`.
    #[expect(clippy::too_many_arguments, reason = "a sheet's parser in parts")]
    pub fn rule(
        &mut self,
        text: &str,
        toks: &[Token<'_>],
        (source, base, span): (SourceId, u32, Span),
        top: bool,
        outer: (Option<u32>, Option<u32>),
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
        let (supported, rest) = supported(text, rest, atoms, self.place.web);
        let media = rest.first().zip(rest.last()).map(|(a, b)| {
            Arc::new(Condition {
                query: QueryList::parse_reported(rest, source, at, diags),
                text: text[a.span.start as usize..b.span.end as usize].into(),
            })
        });
        if supported && self.list.len() == MOST_IMPORTS {
            if !self.full {
                diags.push(
                    Diagnostic::error(
                        "too-many-imports",
                        source,
                        at,
                        format!("a style sheet imports {MOST_IMPORTS} others at most; the rest aren't read"),
                    )
                    .with_help("put some of the sheets together"),
                );
            }
            self.full = true;
        } else if supported {
            let mut around = self.place.around.clone();
            if media.is_some() || path.is_some() {
                let layer = path.clone().unwrap_or_default();
                around = Some(Arc::new(Around::new(around, media.clone(), layer)));
            }
            self.list.push(Import {
                address: Arc::clone(&address),
                span: Span {
                    end: at.end + u32::from(text.as_bytes().get(whole.end as usize) == Some(&b';')),
                    ..at
                },
                place: Arc::new(Place {
                    address: Some(address),
                    around,
                    earlier: self.earlier.clone(),
                    web: self.place.web,
                }),
            });
        }
        // The layer is there whether or not its sheet ever is.
        if let Some(path) = path {
            self.declare(&path, media.as_ref());
            let group = within(media.as_deref(), groups, outer.1);
            layers.register(outer.0, group, path);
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
fn supported<'t, 'a>(text: &str, toks: &'t [Token<'a>], atoms: &mut Atoms, web: bool) -> (bool, &'t [Token<'a>]) {
    match toks.first().map(|t| t.tok) {
        Some(Tok::Function(f)) if lowercase(f) == "supports" => {}
        _ => return (true, toks),
    }
    match arguments(toks) {
        Some((inner, rest)) => {
            let yes = supports::evaluate(text, inner, atoms, web);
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
