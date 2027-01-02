//! The sheets that sheets import. Each is a sheet of the page like any other, kept right before the one that names it:
//! it's read again when that one changes, and goes with it.

use super::*;
use crate::cook::Cooked;
use crate::hash::FastSet;
use crate::style::{Import, MOST_IMPORTS as MOST, SheetText, read_sheet_in};

// A sheet that two others import is there twice, so a few small ones could otherwise make any number: a page has at most
// `MOST`, and there's a limit to what else each brings again.

/// How long the media queries and layers around a page's imported sheets can be, written out for each, in bytes.
const MOST_AROUND: u64 = 1 << 21;
/// How long the sheets can be that a page has imported already, together, in bytes.
const MOST_AGAIN: usize = 1 << 23;

/// The name and text of sheets that are here already, by address.
type Known = SlimMap<Arc<str>, (String, String)>;

/// An imported sheet that isn't loaded yet.
#[derive(Debug)]
pub(super) struct Waiting {
    pub importer: u32,
    /// Which of its importer's it is.
    nth: u32,
    pub import: Import,
}

impl Waiting {
    /// The sheet's address, as the page would write it.
    pub fn address(&self) -> &str {
        &self.import.address
    }
}

/// What a page knows of its imports besides the sheets themselves.
#[derive(Default)]
pub(super) struct Imports {
    pub waiting: Vec<Waiting>,
    /// Component links still to load, and the sources kept for cooking.
    pub components: Vec<(NodeId, String)>,
    pub component_sources: Vec<(String, SourceId)>,
    /// The last [`SheetInfo::id`] given.
    last: u32,
    /// The page cooked, until its sheets are read.
    cooked: Option<Arc<Cooked>>,
    /// Whether the page's markup was read from it.
    pub was_cooked: bool,
    /// Whether the page is one of the web's ([`Place::on_web`]).
    pub web: bool,
}

impl Imports {
    /// Read the page and collect its component links before loading any sheets.
    pub(super) fn reading(
        page: SourceId,
        html: &str,
        atoms: &mut Atoms,
        cooked: Option<&Arc<Cooked>>,
        web: bool,
    ) -> (crate::dom::Markup, Imports) {
        let markup = cooked.and_then(|c| c.markup(page, html, atoms));
        let was_cooked = markup.is_some();
        let markup = markup.unwrap_or_else(|| crate::dom::parse(page, html, atoms));
        let imports = Imports {
            components: if web { Vec::new() } else { markup.component_links(atoms) },
            cooked: cooked.cloned(),
            was_cooked,
            web,
            ..Imports::default()
        };
        (markup, imports)
    }

    /// Where to read a sheet from rather than parse it.
    pub fn cooked(&self) -> Option<&Cooked> {
        self.cooked.as_deref()
    }

    /// An id for a sheet.
    pub fn id(&mut self) -> u32 {
        self.last += 1;
        self.last
    }

    /// The addresses of those not loaded yet, each once.
    pub fn wanted(&self) -> impl Iterator<Item = &str> {
        let mut seen = FastSet::default();
        self.waiting
            .iter()
            .map(Waiting::address)
            .filter(move |a| seen.insert(*a))
    }
}

impl Document {
    /// Lets the cooked page go once the page's sheets are all here.
    pub(super) fn done_reading(&mut self) {
        if self.imports.cooked.is_some()
            && self.pending_links.is_empty()
            && self.imports.waiting.is_empty()
            && self.imports.components.is_empty()
        {
            self.imports.cooked = None;
        }
    }

    pub(super) fn sheet_at(&self, id: u32) -> Option<usize> {
        self.sheet_info.iter().position(|s| s.id == id)
    }

    /// Reports something about an `@import` of sheet `importer`.
    fn import_problem(&mut self, importer: usize, span: Span, code: &'static str, message: String, help: &str) {
        let d = Diagnostic::error(code, self.sheets[importer].source, span, message);
        let d = if help.is_empty() { d } else { d.with_help(help) };
        self.sheet_info[importer].diagnostics.push(d);
    }

    /// Whether sheet `at`, or one it's imported by in turn, is the sheet at `address`.
    fn is_or_is_in(&self, mut at: usize, address: &str) -> bool {
        loop {
            let info = &self.sheet_info[at];
            if info.place.address().is_some_and(|a| &**a == address) {
                return true;
            }
            match info.import.and_then(|(importer, _)| self.sheet_at(importer)) {
                Some(next) => at = next,
                None => return false,
            }
        }
    }

    /// Has the page wait for the sheets that sheet `id` imports. Those in `known` and Ruin's own are put in now.
    pub(super) fn follow_imports(&mut self, id: u32, known: &Known) {
        let mut todo = vec![id];
        while let Some(id) = todo.pop() {
            let Some(at) = self.sheet_at(id).filter(|&i| !self.sheets[i].imports.is_empty()) else {
                continue;
            };
            let imports = self.sheets[at].imports.clone();
            for (nth, import) in imports.into_iter().enumerate() {
                let nth = nth as u32;
                // Moved by the ones put before it.
                let Some(at) = self.sheet_at(id) else { break };
                let address = Arc::clone(&import.address);
                if self.is_or_is_in(at, &address) {
                    let message = format!("`{address}` is being read already, and imports itself this way");
                    let help = "remove one of the `@import`s: its rules apply once";
                    self.import_problem(at, import.span, "circular-import", message, help);
                    continue;
                }
                let here = self.sheet_info.iter().filter(|s| s.import.is_some()).count();
                if here + self.imports.waiting.len() >= MOST {
                    let message = format!("a page imports {MOST} style sheets at most; the rest aren't read");
                    let help = "a sheet counts each time it's imported: import it once, from one sheet";
                    self.import_problem(at, import.span, "too-many-imports", message, help);
                    break;
                }
                if self.around_imports() + import.place.size() > MOST_AROUND {
                    let message =
                        "the layers and media queries around this page's imports are too long; the rest aren't read";
                    let help = "each imported sheet has all layers named before it: name fewer before the `@import`s";
                    self.import_problem(at, import.span, "too-many-imports", message.into(), help);
                    break;
                }
                if native::is_builtin(&address) {
                    match native::builtin(self.platform, &address) {
                        Some(css) => todo.extend(self.put_import(at, nth, &import, &address, css)),
                        None => {
                            let message = format!("Ruin has no style sheet `{address}`");
                            self.import_problem(at, import.span, "missing-stylesheet", message, native::BUILTIN_HELP);
                        }
                    }
                } else if let Some((name, css)) = known.get(&address) {
                    todo.extend(self.put_import(at, nth, &import, name, css));
                } else {
                    self.imports.waiting.push(Waiting {
                        importer: id,
                        nth,
                        import,
                    });
                }
            }
        }
    }

    /// Where the sheet goes that is import `nth` of sheet `at`: before `at`, and before what its later imports brought.
    fn import_slot(&self, at: usize, nth: u32) -> usize {
        // Which import of `at` each sheet before it came with.
        let mut came: SlimMap<u32, u32> = SlimMap::default();
        let mut slot = at;
        for i in (0..at).rev() {
            let info = &self.sheet_info[i];
            let Some((importer, n)) = info.import else { continue };
            let n = match importer == self.sheet_info[at].id {
                true => n,
                false => match came.get(&importer) {
                    Some(&n) => n,
                    None => continue,
                },
            };
            came.insert(info.id, n);
            if n > nth {
                slot = i;
            }
        }
        slot
    }

    /// How long what's around the page's imported sheets is, written out for each.
    fn around_imports(&self) -> u64 {
        let here = self.sheet_info.iter().filter(|s| s.import.is_some()).map(|s| &s.place);
        let places = here.chain(self.imports.waiting.iter().map(|w| &w.import.place));
        places.map(|p| p.size()).sum()
    }

    /// How long the page's imported sheets are that it had already, with one more at `address`.
    fn imported_again(&self, address: &str, css: &str) -> usize {
        let mut seen = FastSet::default();
        let mut again = 0;
        for (sheet, info) in self
            .sheets
            .iter()
            .zip(&self.sheet_info)
            .filter(|(_, i)| i.import.is_some())
        {
            if !info.place.address().is_some_and(|a| seen.insert(&**a)) {
                again += self.sources.get(sheet.source).text.len();
            }
        }
        again + if seen.contains(address) { css.len() } else { 0 }
    }

    /// Puts in the sheet that is import `nth` of sheet `at`. Returns its id, or nothing when the page has had it too often.
    fn put_import(&mut self, at: usize, nth: u32, import: &Import, name: &str, css: &str) -> Option<u32> {
        if self.imported_again(&import.address, css) > MOST_AGAIN {
            let message = format!(
                "`{}` and others are imported again and again, and are too long for it",
                import.address
            );
            let help = "a sheet is read each time it's imported: import it once, from one sheet";
            self.import_problem(at, import.span, "too-many-imports", message, help);
            return None;
        }
        let place = Arc::clone(&import.place);
        let slot = self.import_slot(at, nth);
        let source = self.sources.add(name, css);
        let mut diagnostics = Vec::new();
        let origin = self.sheets[at].origin;
        let cooked = self.imports.cooked.as_deref();
        let (mut sheet, shared) = read_sheet_in(
            cooked,
            &place,
            &SheetText::whole(&self.sources.get(source).text),
            source,
            0,
            origin,
            &mut self.atoms,
            &mut diagnostics,
        );
        sheet.condition = self.sheets[at].condition.clone();
        sheet.component = self.sheets[at].component;
        let id = self.imports.id();
        let info = SheetInfo {
            owner: self.sheet_info[at].owner,
            import: Some((self.sheet_info[at].id, nth)),
            place,
            ..SheetInfo::new(id, name, diagnostics, shared)
        };
        self.sheets.insert(slot, sheet);
        self.sheet_info.insert(slot, info);
        self.index = None;
        Some(id)
    }

    /// Puts in the sheet at `address`, its name and text, for all that wait for it, or says why there's none.
    pub(super) fn import_read(&mut self, address: &str, sheet: &Result<(String, String), String>) {
        // One at a time, so that the others still count as the page's while this one's own are found.
        while let Some(i) = self.imports.waiting.iter().position(|w| w.address() == address) {
            let Waiting { importer, nth, import } = self.imports.waiting.remove(i);
            let Some(at) = self.sheet_at(importer) else { continue };
            match sheet {
                Ok((name, css)) => {
                    if let Some(id) = self.put_import(at, nth, &import, name, css) {
                        self.follow_imports(id, &Known::default());
                    }
                }
                Err(e) => {
                    let message = format!("can't read the style sheet `{address}`: {e}");
                    self.import_problem(at, import.span, "missing-stylesheet", message, "");
                }
            }
        }
    }

    /// Replaces sheet `id` by `css`, named `source`, with the same place and condition. What it imported and still does
    /// is kept.
    pub(super) fn replace_sheet(&mut self, id: u32, source: SourceId, origin: Origin) {
        // It may have gone with another one replaced.
        let Some(at) = self.sheet_at(id) else { return };
        let mut known = Known::default();
        let mut gone = FastSet::default();
        gone.insert(id);
        let mut left = at;
        for i in (0..at).rev() {
            let info = &self.sheet_info[i];
            if !info.import.is_some_and(|(importer, _)| gone.contains(&importer)) {
                continue;
            }
            gone.insert(info.id);
            if let Some(address) = info.place.address() {
                let text = self.sources.get(self.sheets[i].source).text.to_string();
                known.insert(Arc::clone(address), (info.name.clone(), text));
            }
            self.sheets.remove(i);
            self.sheet_info.remove(i);
            left -= 1;
        }
        self.imports.waiting.retain(|w| !gone.contains(&w.importer));
        let place = Arc::clone(&self.sheet_info[left].place);
        let mut diagnostics = Vec::new();
        let cooked = self.imports.cooked.as_deref();
        let (mut sheet, shared) = read_sheet_in(
            cooked,
            &place,
            &SheetText::whole(&self.sources.get(source).text),
            source,
            0,
            origin,
            &mut self.atoms,
            &mut diagnostics,
        );
        sheet.condition = self.sheets[left].condition.take();
        sheet.owner = self.sheets[left].owner;
        sheet.component = self.sheets[left].component;
        self.sheets[left] = sheet;
        let info = &mut self.sheet_info[left];
        info.diagnostics = diagnostics;
        info.shared = shared;
        #[cfg(feature = "cast")]
        {
            info.within = None;
        }
        self.index = None;
        self.follow_imports(id, &known);
    }

    /// Stops waiting for what sheets that are gone import.
    pub(super) fn prune_imports(&mut self) {
        let mut waiting = std::mem::take(&mut self.imports.waiting);
        waiting.retain(|w| self.sheet_at(w.importer).is_some());
        self.imports.waiting = waiting;
    }

    /// The tag of the component that sheet `i` styles, if it styles one alone.
    #[cfg(feature = "cast")]
    pub(crate) fn sheet_component(&self, i: usize) -> Option<&str> {
        self.sheets[i].component.map(|c| self.atoms.name(c.tag))
    }

    /// The text of sheet `i` as a page would have it that's given each of its sheets, in order.
    #[cfg(feature = "cast")]
    pub(crate) fn sheet_alone(&self, i: usize) -> std::borrow::Cow<'_, str> {
        let (sheet, info) = (&self.sheets[i], &self.sheet_info[i]);
        let text = &self.sources.get(sheet.source).text;
        let from = info.within.as_ref().map_or(0, |r| r.start);
        let css = info.within.clone().map_or(&**text, |r| text.get(r).unwrap_or(""));
        let imports: Vec<_> = sheet
            .imports
            .iter()
            .map(|i| i.span.start as usize - from..i.span.end as usize - from)
            .collect();
        info.place.written(css, &imports)
    }
}
