//! Pages cooked ahead: what parsing a page and its style sheets gives, as bytes, so that a game that has them reads
//! its page's tree and rules rather than parse their text.
//!
//! [`page`] parses a page as a document would and writes what came of it. [`Cooked`] is that again: asked for the tree
//! or the rules of a text, it has them only for a text it was made from, to the byte, where that text was then (a
//! sheet's address, what an `@import` puts around it), and only for the build of Ruin that wrote it. Without them the
//! text is parsed as it always is. So the text always goes along, nothing here changes what a page looks like, and
//! a page that changed since, or a fix to the parser, never meets something old.
//!
//! The bytes are data rather than Rust code that builds the rules: a declaration is a few bytes, read by one reader for
//! all pages, and most strings are places in the page's own text.

mod types;
pub(crate) mod wire;

#[cfg(test)]
pub(crate) mod tests;

use std::borrow::Cow;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock};

use crate::dom::{self, Atoms, Diagnostic, Markup, SourceId, Sources};
use crate::hash::FastSet;
use crate::style::sheet::parse_sheet_at;
#[cfg(any(test, debug_assertions))]
use crate::style::{GRID_CSS, USER_AGENT_CSS};
use crate::style::{Import, MOST_IMPORTS, Origin, Place, StyleSheet};
use wire::{Reader, Wire, Writer};

/// Which build of Ruin's parser this is: a hash of its code. What another cooked is left alone.
pub const BUILD: &str = env!("RUIN_CSS_BUILD");

const MAGIC: [u8; 8] = *b"RuinPage";
/// [`MAGIC`], [`BUILD`]'s number, and the digest of the rest.
const HEAD: usize = 8 + 16 + 8;
/// How long a piece's entry in the list is.
const ENTRY: usize = 8 + 8 + 4 * 4;

fn build() -> [u8; 16] {
    number(BUILD)
}

/// A hash of the lists of what a sheet is made of (`types.rs`), as [`OWN`] starts with.
fn types() -> [u8; 16] {
    number(env!("RUIN_CSS_TYPES"))
}

fn number(hex: &str) -> [u8; 16] {
    u128::from_str_radix(hex, 16)
        .expect("build.rs writes a number")
        .to_le_bytes()
}

/// A number for `bytes` that others hardly ever have: the same in every build and on every machine, unlike the standard
/// library's.
fn digest(bytes: &[u8]) -> u64 {
    fn mix(a: u64, b: u64) -> u64 {
        let wide = u128::from(a ^ 0xa076_1d64_78bd_642f) * u128::from(b ^ 0xe703_7ed1_a0b4_28db);
        wide as u64 ^ (wide >> 64) as u64
    }
    let mut hash = bytes.len() as u64;
    let (words, rest) = bytes.as_chunks::<8>();
    for &w in words {
        hash = mix(hash, u64::from_le_bytes(w));
    }
    let mut last = [0; 8];
    last[..rest.len()].copy_from_slice(rest);
    mix(hash, u64::from_le_bytes(last))
}

/// What a piece was parsed from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Key {
    /// Whether it's a page or a sheet, and a sheet's origin and place, as a digest.
    what: u64,
    text: u64,
    len: u32,
    base: u32,
}

impl Key {
    fn page(text: &str) -> Key {
        Key {
            what: 0,
            text: digest(text.as_bytes()),
            len: text.len() as u32,
            base: 0,
        }
    }

    fn sheet(place: &Place, origin: Origin, text: &str, base: u32) -> Key {
        Key {
            what: what(place, origin),
            text: digest(text.as_bytes()),
            len: text.len() as u32,
            base,
        }
    }
}

/// [`Key::what`] of a sheet.
fn what(place: &Place, origin: Origin) -> u64 {
    // A place holds no names and nothing that can't be written.
    let Written { extra, mut data } = seal("", &Atoms::default(), place).expect("a place can be written");
    data.push(origin as u8);
    digest(&data) ^ digest(extra.as_bytes()).rotate_left(1) | 1
}

/// Why bytes aren't a cooked page that this build of Ruin reads. The page is parsed then, as one that isn't cooked is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotCooked {
    /// They're something else.
    Other,
    /// Another build of Ruin wrote them.
    Build,
    /// They were cut short, or changed since they were written.
    Damaged,
}

impl std::fmt::Display for NotCooked {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            NotCooked::Other => "it isn't a cooked page",
            NotCooked::Build => "another build of Ruin cooked it",
            NotCooked::Damaged => "it's damaged",
        })
    }
}

impl std::error::Error for NotCooked {}

/// A page's tree and rules, as [`page`] wrote them.
pub struct Cooked {
    bytes: Cow<'static, [u8]>,
    pieces: Vec<Piece>,
    used: AtomicUsize,
}

/// One of the page's texts, parsed.
#[derive(Clone, Debug)]
struct Piece {
    key: Key,
    /// Where its strings that aren't in the text start in the bytes, how long they are, and how long its data is, which
    /// is right after them.
    at: usize,
    extra: usize,
    data: usize,
}

impl std::fmt::Debug for Cooked {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Cooked({} pieces, {} bytes)", self.pieces.len(), self.bytes.len())
    }
}

impl Cooked {
    /// The cooked page that `bytes` are.
    ///
    /// # Errors
    ///
    /// When they aren't one, or not one for this build of Ruin.
    pub fn read(bytes: impl Into<Cow<'static, [u8]>>) -> Result<Cooked, NotCooked> {
        let bytes = bytes.into();
        let rest = bytes.strip_prefix(&MAGIC).ok_or(NotCooked::Other)?;
        let (from, rest) = rest.split_first_chunk::<16>().ok_or(NotCooked::Damaged)?;
        if *from != build() {
            return Err(NotCooked::Build);
        }
        let (check, rest) = rest.split_first_chunk::<8>().ok_or(NotCooked::Damaged)?;
        if u64::from_le_bytes(*check) != digest(rest) {
            return Err(NotCooked::Damaged);
        }
        let pieces = pieces(rest, HEAD).ok_or(NotCooked::Damaged)?;
        Ok(Cooked {
            bytes,
            pieces,
            used: AtomicUsize::new(0),
        })
    }

    /// How many texts it has, and how many times one was read from it rather than parsed: for a check that it's used.
    pub fn used(&self) -> (usize, usize) {
        (self.pieces.len(), self.used.load(Ordering::Relaxed))
    }

    /// What parsing `text`, a whole page, gives: its names are interned into `atoms` in the same order. `None` when this
    /// is of another text.
    pub fn markup(&self, source: SourceId, text: &str, atoms: &mut Atoms) -> Option<Markup> {
        let piece = self.find(0, 0, text)?;
        self.open(piece, text, source, atoms)
    }

    /// What parsing `text` as a sheet in `place` gives, and its diagnostics.
    pub(crate) fn sheet(
        &self,
        place: &Place,
        text: &str,
        source: SourceId,
        base: u32,
        origin: Origin,
        atoms: &mut Atoms,
    ) -> Option<(StyleSheet, Vec<Diagnostic>)> {
        // Most often there's none of its length at all, and nothing to work out.
        if !self.pieces.iter().any(|p| p.key.len as usize == text.len()) {
            return None;
        }
        let piece = self.find(what(place, origin), base, text)?;
        self.open(piece, text, source, atoms)
    }

    /// Whether reading [`OWN_SHEETS`] from it gives what parsing them does. `own.bin` is written by a build with the
    /// inspector, and may have more than this one keeps: so it's what was read that's compared.
    #[cfg(any(test, debug_assertions))]
    fn is_own(&self) -> bool {
        let oven = own_sheets();
        self.pieces.len() == OWN_SHEETS.len()
            && OWN_SHEETS.iter().zip(&oven.pieces).all(|(css, (key, written))| {
                let mut atoms = Atoms::default();
                self.sheet(
                    &Place::default(),
                    css,
                    SourceId(0),
                    key.base,
                    Origin::UserAgent,
                    &mut atoms,
                )
                .is_some_and(|sheet| seal(css, &atoms, &sheet).as_ref() == Ok(written))
            })
    }

    fn find(&self, what: u64, base: u32, text: &str) -> Option<&Piece> {
        let mut like = self
            .pieces
            .iter()
            .filter(|p| p.key.what == what && p.key.base == base && p.key.len as usize == text.len())
            .peekable();
        like.peek()?;
        let text = digest(text.as_bytes());
        like.find(|p| p.key.text == text)
    }

    fn open<T: Wire>(&self, piece: &Piece, text: &str, source: SourceId, atoms: &mut Atoms) -> Option<T> {
        let (extra, data) = self.bytes.get(piece.at..)?.split_at_checked(piece.extra)?;
        let value = read(
            text,
            str::from_utf8(extra).ok()?,
            data.get(..piece.data)?,
            source,
            atoms,
        )?;
        self.used.fetch_add(1, Ordering::Relaxed);
        Some(value)
    }
}

/// The list of pieces at the start of `rest`, what's `from` bytes into a cooked page, after its head.
fn pieces(rest: &[u8], from: usize) -> Option<Vec<Piece>> {
    let (count, list) = rest.split_first_chunk::<4>()?;
    let count = u32::from_le_bytes(*count) as usize;
    let list = list.get(..count.checked_mul(ENTRY)?)?;
    let mut at = from + 4 + list.len();
    let end = from + rest.len();
    let mut pieces = Vec::with_capacity(count);
    for entry in list.as_chunks::<ENTRY>().0 {
        let long = |at: usize| u64::from_le_bytes(std::array::from_fn(|i| entry[at + i]));
        let short = |at: usize| u32::from_le_bytes(std::array::from_fn(|i| entry[at + i]));
        let piece = Piece {
            key: Key {
                what: long(0),
                text: long(8),
                len: short(16),
                base: short(20),
            },
            at,
            extra: short(24) as usize,
            data: short(28) as usize,
        };
        at = at.checked_add(piece.extra)?.checked_add(piece.data)?;
        pieces.push(piece);
    }
    (at == end).then_some(pieces)
}

/// The user agent's sheets, which every page has.
#[cfg(any(test, debug_assertions))]
const OWN_SHEETS: [&str; 2] = [USER_AGENT_CSS, GRID_CSS];

/// [`OWN_SHEETS`] cooked, after [`types`] in place of a head: they're in the program with the code that reads them. This
/// crate can't cook
/// anything while it's compiled, and compiling it twice so that it could would slow every build of Ruin, so the file is
/// kept with its code. `cargo xtask own-sheets` makes it, and a test says when it's old.
static OWN: &[u8] = include_bytes!("own.bin");

#[cfg(test)]
const STALE: &str = "Ruin's own style sheets aren't what `crates/ruin-css/src/cook/own.bin` has: they changed, or what the \
    parser makes of them did. Run `cargo xtask own-sheets` and commit that file. After a merge conflict in it, take \
    either side and do the same";

/// Ruin's own sheets cooked, for [`read_sheet_in`](crate::style::read_sheet_in).
pub fn own() -> Option<&'static Cooked> {
    static READ: LazyLock<Option<Cooked>> = LazyLock::new(|| {
        let own = open_own(OWN)?;
        // While Ruin's parser is worked on it may be old, and the sheets are parsed. A build without these checks has no
        // time for that: the test is what keeps an old one off main.
        #[cfg(debug_assertions)]
        if !own.is_own() {
            return None;
        }
        Some(own)
    });
    READ.as_ref()
}

/// What [`OWN`] is, unless a build whose sheets are made of something else wrote it: its numbers would stand for other
/// variants here, and be read as rules that nobody wrote.
fn open_own(own: &'static [u8]) -> Option<Cooked> {
    let rest = own.strip_prefix(&types())?;
    Some(Cooked {
        pieces: pieces(rest, own.len() - rest.len())?,
        bytes: Cow::Borrowed(own),
        used: AtomicUsize::new(0),
    })
}

/// [`OWN_SHEETS`], cooked now.
#[cfg(any(test, debug_assertions))]
fn own_sheets() -> Oven {
    let mut oven = Oven::default();
    for css in OWN_SHEETS {
        oven.sheet(&Place::default(), css, SourceId(0), 0, Origin::UserAgent);
    }
    oven
}

/// A value as bytes: the strings that aren't in its text, and the rest.
#[derive(Debug, PartialEq)]
struct Written {
    extra: String,
    data: Vec<u8>,
}

/// `value`, parsed from `text`, with the names in `atoms`. `Err` with what it has that can't be written.
fn seal(text: &str, atoms: &Atoms, value: &impl Wire) -> Result<Written, &'static str> {
    let mut w = Writer::new(text);
    // The names first: a selector has its names' places in the list.
    w.count(atoms.len() as u32);
    atoms.names().for_each(|name| w.str(name));
    w.back_to_start();
    value.write(&mut w);
    if let Some(what) = w.refused {
        return Err(what);
    }
    // The strings go before all that, and are known only after it.
    let Writer { out, extra, places, .. } = w;
    let mut head = Writer::new("");
    head.count(places.len() as u32);
    for (start, len) in places {
        head.count(start as u32);
        head.count(len as u32);
    }
    head.out.extend(out);
    Ok(Written { extra, data: head.out })
}

/// What [`seal`] was given.
fn read<T: Wire>(text: &str, extra: &str, data: &[u8], source: SourceId, atoms: &mut Atoms) -> Option<T> {
    let mut r = Reader::new(data, source, atoms);
    r.strings(text, extra)?;
    let value = T::read(&mut r)?;
    r.at_end().then_some(value)
}

/// Where a cooked page goes, for an engine that keeps it as a file: beside the page at `path`, as `menu.html.cooked`.
pub fn beside(path: &str) -> String {
    format!("{path}.cooked")
}

/// A page cooked: [`page`].
#[derive(Debug)]
pub struct Page {
    /// What [`Cooked::read`] reads.
    pub bytes: Vec<u8>,
    /// The page, then component files and style sheets, by the addresses the page calls them.
    pub sources: Sources,
    /// What's wrong with them, each in its source.
    pub diagnostics: Vec<Diagnostic>,
}

/// Cooks the page `html`, called `name`, with component files, linked sheets and those they import.
/// `read` gives a file's text from its address as the page would write it, or why it can't.
pub fn page(name: &str, html: &str, mut read: impl FnMut(&str) -> Result<String, String>) -> Page {
    let mut oven = Oven::default();
    let source = oven.sources.add(name, html);
    let mut atoms = Atoms::default();
    let markup = dom::parse(source, html, &mut atoms);
    oven.put(Key::page(html), html, source, &atoms, &markup);
    let mut blocks: Vec<_> = markup.style_blocks.iter().map(|b| (source, b.clone())).collect();
    for (link, href) in markup.component_links(&atoms) {
        match read(&href) {
            Ok(text) => {
                let file = oven.sources.add(href, text.as_str());
                let mut names = Atoms::default();
                let definitions = dom::parse(file, &text, &mut names);
                oven.put(Key::page(&text), &text, file, &names, &definitions);
                blocks.extend(definitions.style_blocks.iter().map(|b| (file, b.clone())));
                if let Err(error) = definitions.component_roots(&names, file) {
                    oven.diagnostics.push(error);
                }
                oven.diagnostics.extend(definitions.diagnostics);
            }
            Err(why) => oven.diagnostics.push(Diagnostic::error(
                "missing-components",
                source,
                markup.tree.node(link).span,
                format!("can't read component file `{href}`: {why}"),
            )),
        }
    }
    let mut todo = Vec::new();
    for (source, block) in blocks {
        let sheet = oven.sheet(&Place::default(), &block.text, source, block.offset, Origin::Author);
        todo.extend(sheet.imports.into_iter().map(|import| (source, import, Vec::new())));
    }
    for link in &markup.style_links {
        let import = Import {
            address: link.href.as_str().into(),
            span: link.span,
            place: Arc::new(Place::at(&link.href)),
        };
        todo.push((source, import, Vec::new()));
    }
    oven.diagnostics.splice(0..0, markup.diagnostics);
    let most = markup.style_links.len() + MOST_IMPORTS;
    let mut done = 0;
    while let Some((from, import, mut around)) = todo.pop() {
        // Ruin's own sheets are in it, and are the ones of the system it runs on.
        if import.address.starts_with("ruin:") || around.contains(&import.address) || done == most {
            continue;
        }
        done += 1;
        match read(&import.address) {
            Ok(css) => {
                let source = oven.sources.add(&*import.address, &*css);
                let sheet = oven.sheet(&import.place, &css, source, 0, Origin::Author);
                around.push(import.address);
                todo.extend(sheet.imports.into_iter().map(|i| (source, i, around.clone())));
            }
            Err(why) => oven.diagnostics.push(Diagnostic::error(
                "missing-stylesheet",
                from,
                import.span,
                format!("can't read the style sheet `{}`: {why}", import.address),
            )),
        }
    }
    oven.done()
}

/// The page being cooked.
#[derive(Default)]
struct Oven {
    sources: Sources,
    diagnostics: Vec<Diagnostic>,
    pieces: Vec<(Key, Written)>,
    has: FastSet<Key>,
}

impl Oven {
    fn sheet(&mut self, place: &Place, css: &str, source: SourceId, base: u32, origin: Origin) -> StyleSheet {
        let mut atoms = Atoms::default();
        let mut diagnostics = Vec::new();
        let sheet = parse_sheet_at(place, css, source, base, origin, &mut atoms, &mut diagnostics);
        let sheet = (sheet, diagnostics);
        self.put(Key::sheet(place, origin, css, base), css, source, &atoms, &sheet);
        self.diagnostics.extend(sheet.1);
        sheet.0
    }

    /// Adds what parsing `text` gave, unless it doesn't read back the same: the text is parsed then.
    fn put<T: Wire>(&mut self, key: Key, text: &str, source: SourceId, atoms: &Atoms, value: &T) {
        if !self.has.insert(key) {
            return;
        }
        let Ok(written) = seal(text, atoms, value) else {
            return;
        };
        let mut again = Atoms::default();
        let back: Option<T> = read(text, &written.extra, &written.data, source, &mut again);
        let same = back.is_some_and(|b| seal(text, &again, &b).as_ref() == Ok(&written));
        debug_assert!(same, "a page's text doesn't read back as it was parsed");
        if same {
            self.pieces.push((key, written));
        }
    }

    /// The list of the pieces, and then each.
    fn pieces(&self) -> Vec<u8> {
        let mut rest = (self.pieces.len() as u32).to_le_bytes().to_vec();
        for (key, piece) in &self.pieces {
            rest.extend(key.what.to_le_bytes());
            rest.extend(key.text.to_le_bytes());
            for n in [key.len, key.base, piece.extra.len() as u32, piece.data.len() as u32] {
                rest.extend(n.to_le_bytes());
            }
        }
        for (_, piece) in &self.pieces {
            rest.extend(piece.extra.as_bytes());
            rest.extend(&piece.data);
        }
        rest
    }

    fn done(self) -> Page {
        let rest = self.pieces();
        let mut bytes = MAGIC.to_vec();
        bytes.extend(build());
        bytes.extend(digest(&rest).to_le_bytes());
        bytes.extend(rest);
        Page {
            bytes,
            sources: self.sources,
            diagnostics: self.diagnostics,
        }
    }
}

impl Wire for StyleSheet {
    fn write(&self, w: &mut Writer<'_>) {
        // Whole, so that a new field has to be written too.
        let StyleSheet {
            condition,
            origin,
            source,
            address,
            imports,
            // The document's, set when it opens.
            owner: _,
            component: _,
            rules,
            layers,
            layer_declarations,
            media,
            containers,
            scopes,
            container_units,
            keyframes,
            counter_styles,
            properties,
            position_tries,
            functions,
            font_faces,
            font_values,
        } = self;
        condition.write(w);
        origin.write(w);
        source.write(w);
        address.write(w);
        imports.write(w);
        rules.write(w);
        layers.write(w);
        layer_declarations.write(w);
        media.write(w);
        containers.write(w);
        scopes.write(w);
        container_units.write(w);
        keyframes.write(w);
        counter_styles.write(w);
        properties.write(w);
        position_tries.write(w);
        functions.write(w);
        font_faces.write(w);
        font_values.write(w);
    }

    fn read(r: &mut Reader<'_>) -> Option<Self> {
        Some(StyleSheet {
            condition: <_>::read(r)?,
            origin: <_>::read(r)?,
            source: <_>::read(r)?,
            address: <_>::read(r)?,
            imports: <_>::read(r)?,
            owner: None,
            component: None,
            rules: <_>::read(r)?,
            layers: <_>::read(r)?,
            layer_declarations: <_>::read(r)?,
            media: <_>::read(r)?,
            containers: <_>::read(r)?,
            scopes: <_>::read(r)?,
            container_units: <_>::read(r)?,
            keyframes: <_>::read(r)?,
            counter_styles: <_>::read(r)?,
            properties: <_>::read(r)?,
            position_tries: <_>::read(r)?,
            functions: <_>::read(r)?,
            font_faces: <_>::read(r)?,
            font_values: <_>::read(r)?,
        })
    }
}
