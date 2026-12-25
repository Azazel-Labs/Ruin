//! Style sheets parsed when your program is compiled: `ruin::css!` hands a [`CompiledSheet`] to the document, which
//! reads its rules rather than parse its text.
//!
//! The macro parses the sheet with the parser a document has, then writes what it got (rules, selectors, values) as
//! bytes ([`wire`]). Reading them makes the same [`StyleSheet`], with the same names interned in the same order, as
//! parsing the text would. The bytes are data rather than Rust code that builds the rules: a declaration is a few
//! bytes read by one reader every sheet shares, and rustc has a byte string to compile, not thousands of calls.
//!
//! The text goes along, for diagnostics, the inspector and whatever else reads a page's sources, and most of the
//! sheet's strings are places in it.

mod types;
pub(crate) mod wire;

use std::borrow::Cow;
use std::sync::Arc;

use crate::dom::{Atoms, SourceId};
use crate::style::sheet::{Origin, StyleSheet};
use wire::{Reader, Wire, Writer};

/// The version of the parser and the format: bytes from another are left alone, and the text parsed.
pub(super) const VERSION: &str = env!("CARGO_PKG_VERSION");

/// A style sheet parsed when the program was compiled, which `ruin::css!` makes. It's the sheet's text too, as a
/// `&str`, wherever one is asked for.
#[derive(Clone, Copy)]
pub struct CompiledSheet {
    text: &'static str,
    extra: &'static str,
    rules: &'static [u8],
    version: &'static str,
    /// Reads the rules. From here, so that a program with no compiled sheet has no reader in it: what takes a sheet
    /// takes text too, and calls only this.
    read: fn(&CompiledSheet, SourceId, &mut Atoms) -> StyleSheet,
}

impl CompiledSheet {
    /// What `ruin::css!` expands to. Only what [`write`] gives reads back: other bytes panic, or make another sheet.
    #[doc(hidden)]
    pub const fn new(
        text: &'static str,
        extra: &'static str,
        rules: &'static [u8],
        version: &'static str,
    ) -> CompiledSheet {
        CompiledSheet {
            text,
            extra,
            rules,
            version,
            read: |s, source, atoms| read_from(s.text, s.extra, s.rules, source, atoms),
        }
    }

    /// The sheet as it was written.
    pub const fn text(&self) -> &'static str {
        self.text
    }

    /// How many bytes its rules take, besides its text.
    pub const fn compiled_len(&self) -> usize {
        self.rules.len() + self.extra.len()
    }

    /// Its rules, as [`parse_sheet`](super::parse_sheet) with no `base` gives them from its text, its names interned
    /// into `atoms` in the same order. `None` when another version of Ruin compiled it, or for a user-agent sheet,
    /// a few of whose values mean something else.
    pub fn read(&self, source: SourceId, origin: Origin, atoms: &mut Atoms) -> Option<StyleSheet> {
        if self.version != VERSION || origin == Origin::UserAgent {
            return None;
        }
        let mut sheet = (self.read)(self, source, atoms);
        sheet.origin = origin;
        Some(sheet)
    }
}

/// The text.
impl std::ops::Deref for CompiledSheet {
    type Target = str;

    fn deref(&self) -> &str {
        self.text
    }
}

impl AsRef<str> for CompiledSheet {
    fn as_ref(&self) -> &str {
        self.text
    }
}

/// The text.
impl std::fmt::Display for CompiledSheet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.text)
    }
}

impl std::fmt::Debug for CompiledSheet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CompiledSheet")
            .field("text", &self.text)
            .field("compiled_len", &self.compiled_len())
            .finish()
    }
}

impl PartialEq<str> for CompiledSheet {
    fn eq(&self, other: &str) -> bool {
        self.text == other
    }
}

/// A style sheet to give a document: CSS text, or one `ruin::css!` compiled. Whatever takes one takes either as it
/// is: `doc.set_stylesheet("app.css", css! { ... })`, `doc.set_stylesheet("app.css", &text)`.
#[derive(Clone, Copy, Debug)]
pub enum Css<'a> {
    Text(&'a str),
    Compiled(&'static CompiledSheet),
}

impl<'a> Css<'a> {
    pub fn text(self) -> &'a str {
        match self {
            Css::Text(text) => text,
            Css::Compiled(sheet) => sheet.text,
        }
    }
}

impl From<&'static CompiledSheet> for Css<'_> {
    fn from(sheet: &'static CompiledSheet) -> Self {
        Css::Compiled(sheet)
    }
}

macro_rules! from_text {
    ($($t:ty)*) => {$(
        impl<'a> From<&'a $t> for Css<'a> {
            fn from(text: &'a $t) -> Self {
                Css::Text(text)
            }
        }
    )*};
}
from_text! { str &str String &String Box<str> Arc<str> Cow<'_, str> }

/// A sheet as `ruin::css!` writes it into the program: the strings that aren't in its text, and its rules' bytes.
#[doc(hidden)]
#[derive(Clone, Debug, PartialEq)]
pub struct Written {
    pub extra: String,
    pub rules: Vec<u8>,
    pub version: &'static str,
}

/// Writes `sheet`, parsed from `text` with no `base` as an author's into an empty `atoms`, for [`CompiledSheet`].
/// `Err` with what it can't write, which no parsed sheet has.
#[doc(hidden)]
pub fn write(text: &str, sheet: &StyleSheet, atoms: &Atoms) -> Result<Written, &'static str> {
    seal(text, atoms, sheet)
}

/// `value`, of `text`, with the strings it has and the names in `atoms`, for [`read_from`].
pub(super) fn seal(text: &str, atoms: &Atoms, value: &impl Wire) -> Result<Written, &'static str> {
    let mut w = Writer::new(text);
    // The names first: a selector has its names' places in the list.
    w.count(atoms.len() as u32);
    atoms.names().for_each(|name| w.str(name));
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
    Ok(Written {
        extra,
        rules: head.out,
        version: VERSION,
    })
}

/// What [`seal`] was given.
pub(super) fn read_from<T: Wire>(
    text: &'static str,
    extra: &'static str,
    data: &'static [u8],
    source: SourceId,
    atoms: &mut Atoms,
) -> T {
    let mut r = Reader::new(data, source, atoms);
    r.strings(text, extra);
    let value = T::read(&mut r);
    debug_assert!(r.at_end(), "compiled CSS has more than was read");
    value
}

impl Wire for StyleSheet {
    fn write(&self, w: &mut Writer<'_>) {
        // Whole, so that a new field has to be written too.
        let StyleSheet {
            condition,
            origin: _,
            source,
            rules,
            layers,
            layer_declarations,
            media,
            containers,
            scopes,
            // The document's that reads it.
            owner: _,
            container_units,
            keyframes,
            counter_styles,
            properties,
            position_tries,
            font_faces,
            font_palettes,
            font_features,
            functions,
        } = self;
        condition.write(w);
        source.write(w);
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
        font_faces.write(w);
        font_palettes.write(w);
        font_features.write(w);
        functions.write(w);
    }

    /// An author's, which [`CompiledSheet::read`] changes.
    fn read(r: &mut Reader<'_>) -> Self {
        StyleSheet {
            origin: Origin::Author,
            condition: <_>::read(r),
            source: <_>::read(r),
            rules: <_>::read(r),
            layers: <_>::read(r),
            layer_declarations: <_>::read(r),
            media: <_>::read(r),
            containers: <_>::read(r),
            scopes: <_>::read(r),
            owner: None,
            container_units: <_>::read(r),
            keyframes: <_>::read(r),
            counter_styles: <_>::read(r),
            properties: <_>::read(r),
            position_tries: <_>::read(r),
            font_faces: <_>::read(r),
            font_palettes: <_>::read(r),
            font_features: <_>::read(r),
            functions: <_>::read(r),
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
