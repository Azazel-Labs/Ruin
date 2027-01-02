//! Parsed sheets shared between documents: a big sheet that many documents use, such as an app's stylesheet
//! linked from every panel, is parsed once while any of them is open. Each document still gets a sheet of its
//! own, with its own source, its own atoms and its own copy of the diagnostics; what parsing gave every
//! document is the same, so that is what's shared.

use std::ops::Range;
use std::sync::{Arc, Mutex, OnceLock, PoisonError, Weak};

use crate::cook::Cooked;
use crate::dom::{Atom, AtomMap, Atoms, Diagnostic, SourceId, SourceText};

use super::{Origin, Place, StyleSheet, parse_sheet_at};
use crate::style::selector::{AttrSel, Compound, FilteredNth, Has, Language, Logical, Pseudo, Selector};

/// Sheets shorter than this are parsed in each document: sharing them would save less than it costs.
const SHARED_FROM: usize = 2048;

/// A sheet's text: a source's, or the part of it that a `<style>` has.
#[derive(Clone, Debug)]
pub struct SheetText {
    of: SourceText,
    range: Range<usize>,
}

impl SheetText {
    pub fn whole(of: &SourceText) -> SheetText {
        SheetText::part(of, 0..of.len())
    }

    /// `range` of it, in bytes.
    pub fn part(of: &SourceText, range: Range<usize>) -> SheetText {
        SheetText { of: of.clone(), range }
    }
}

impl std::ops::Deref for SheetText {
    type Target = str;

    fn deref(&self) -> &str {
        &self.of[self.range.clone()]
    }
}

/// A sheet's text, and what it parses to once a second document uses it. Documents keep the ones they use; it
/// is forgotten when the last of them closes or lets the sheet go.
pub struct SharedSheet {
    text: SheetText,
    base: u32,
    origin: Origin,
    /// The sheet's address: its own are from there.
    address: Option<Arc<str>>,
    /// Whether it's on a page of the web's, where it may have rules that others don't.
    web: bool,
    parsed: OnceLock<Parsed>,
}

impl std::fmt::Debug for SharedSheet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SharedSheet")
            .field("bytes", &self.text.len())
            .field("base", &self.base)
            .field("origin", &self.origin)
            .field("parsed", &self.parsed.get().is_some())
            .finish()
    }
}

/// A sheet parsed with a table of names of its own, and its diagnostics.
struct Parsed {
    sheet: StyleSheet,
    atoms: Atoms,
    diagnostics: Vec<Diagnostic>,
}

/// The sheets documents keep: each is looked for by its text.
static SHEETS: Mutex<Vec<Weak<SharedSheet>>> = Mutex::new(Vec::new());

/// [`parse_sheet`](super::parse_sheet), sharing the work with other documents using the same text at the same place: the sheet,
/// the names it interns and the diagnostics are what `parse_sheet` would give. Keep the [`SharedSheet`] it
/// returns as long as the sheet is in use, so the next document can find it; there is none for a short sheet.
///
/// The first document to use a text parses it as `parse_sheet` does. The second parses it again, with a table
/// of names of its own, and keeps that; it and each one after get a copy, with its atoms moved into theirs.
pub fn parse_sheet_shared(
    text: &str,
    source: SourceId,
    base: u32,
    origin: Origin,
    atoms: &mut Atoms,
    diags: &mut Vec<Diagnostic>,
) -> (StyleSheet, Option<Arc<SharedSheet>>) {
    parse_sheet_in(&Place::default(), text, source, base, origin, atoms, diags)
}

/// [`parse_sheet_shared`], for a sheet in `place`: one with an address, or one that another imports.
pub fn parse_sheet_in(
    place: &Place,
    text: &str,
    source: SourceId,
    base: u32,
    origin: Origin,
    atoms: &mut Atoms,
    diags: &mut Vec<Diagnostic>,
) -> (StyleSheet, Option<Arc<SharedSheet>>) {
    read_sheet_in(
        None,
        place,
        &SheetText::whole(&text.into()),
        source,
        base,
        origin,
        atoms,
        diags,
    )
}

/// [`parse_sheet_in`], reading the sheet from `cooked` when it's there.
#[expect(clippy::too_many_arguments, reason = "a sheet, where it is and what it goes into")]
pub fn read_sheet_in(
    cooked: Option<&Cooked>,
    place: &Place,
    text: &SheetText,
    source: SourceId,
    base: u32,
    origin: Origin,
    atoms: &mut Atoms,
    diags: &mut Vec<Diagnostic>,
) -> (StyleSheet, Option<Arc<SharedSheet>>) {
    let read = |atoms: &mut Atoms, diags: &mut Vec<Diagnostic>| {
        if let Some((sheet, found)) = cooked.and_then(|c| c.sheet(place, text, source, base, origin, atoms)) {
            diags.extend(found);
            return sheet;
        }
        parse_sheet_at(place, text, source, base, origin, atoms, diags)
    };
    if text.len() < SHARED_FROM || !place.is_plain() {
        return (read(atoms, diags), None);
    }
    let (address, web) = (place.address(), place.is_on_web());
    let found = {
        let mut sheets = SHEETS.lock().unwrap_or_else(PoisonError::into_inner);
        sheets.retain(|s| s.strong_count() > 0);
        sheets.iter().filter_map(Weak::upgrade).find(|s| {
            (s.base, s.origin, s.web) == (base, origin, web) && s.address.as_ref() == address && *s.text == **text
        })
    };
    let Some(shared) = found else {
        let shared = Arc::new(SharedSheet {
            text: text.clone(),
            base,
            origin,
            address: address.cloned(),
            web,
            parsed: OnceLock::new(),
        });
        SHEETS
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(Arc::downgrade(&shared));
        return (read(atoms, diags), Some(shared));
    };
    let parsed = shared.parsed.get_or_init(|| {
        let mut atoms = Atoms::default();
        let mut diagnostics = Vec::new();
        let sheet = read(&mut atoms, &mut diagnostics);
        Parsed {
            sheet,
            atoms,
            diagnostics,
        }
    });
    let sheet = parsed.copy(source, atoms);
    diags.extend(parsed.diagnostics.iter().map(|d| Diagnostic { source, ..d.clone() }));
    (sheet, Some(shared))
}

impl Parsed {
    /// The sheet for a document: from `source`, its names interned into `atoms` in the order parsing would
    /// have interned them.
    fn copy(&self, source: SourceId, atoms: &mut Atoms) -> StyleSheet {
        let map = atoms.adopt(&self.atoms);
        let mut sheet = self.sheet.clone();
        // Whole, so that a new field has to say whether it holds a source or atoms.
        let StyleSheet {
            condition: _,
            origin: _,
            source: sheet_source,
            address: _,
            imports: _,
            rules,
            layers: _,
            layer_declarations: _,
            media: _,
            containers: _,
            owner: _,
            component: _,
            scopes,
            container_units: _,
            keyframes: _keyframes,
            counter_styles: _,
            properties: _,
            position_tries: _,
            functions: _,
            font_faces,
            font_values: _,
        } = &mut sheet;
        *sheet_source = source;
        for f in font_faces {
            f.source = source;
        }
        #[cfg(feature = "inspect")]
        for k in _keyframes.iter_mut() {
            k.source.source = source;
        }
        if !map.is_identity() {
            for rule in rules {
                selectors(&mut rule.selectors, &map);
            }
            for scope in scopes {
                for list in scope.start.iter_mut().chain([&mut scope.end]) {
                    let mut moved = list.to_vec();
                    selectors(&mut moved, &map);
                    *list = moved.into();
                }
            }
        }
        sheet
    }
}

/// Moves selectors' atoms into another table.
fn selectors(list: &mut [Selector], map: &AtomMap) {
    let get = |a: &mut Atom| *a = map.get(*a);
    for s in list {
        for (compound, _) in &mut s.parts {
            // Whole, so that a new field has to say whether it holds atoms.
            let Compound {
                tag,
                id,
                classes,
                attrs,
                pseudos,
                logical,
                filtered_nth,
                languages,
                has,
                impossible: _,
            } = compound;
            tag.iter_mut()
                .chain(id.iter_mut())
                .chain(classes.iter_mut())
                .for_each(get);
            for AttrSel { name, op: _, case: _ } in attrs {
                get(name);
            }
            for Language { attribute, .. } in languages {
                get(attribute);
            }
            for p in pseudos {
                if let Pseudo::State(name) = p {
                    get(name);
                }
            }
            for l in logical {
                let (Logical::Not(list) | Logical::Is(list) | Logical::Where(list)) = l;
                selectors(list, map);
            }
            for FilteredNth { of, .. } in filtered_nth {
                selectors(of, map);
            }
            for Has(list) in has {
                selectors(list, map);
            }
        }
    }
}

#[cfg(test)]
mod tests;
