//! Stylesheet occurrences retain their markup owner, condition and source order through host edits.

use super::*;
use crate::dom::SourceText;
use crate::style::media::QueryList;
use crate::style::token::tokenize;
use crate::style::{GRID_CSS, SheetText, read_sheet_in};
use ruin_css::sort::Sort as _;

pub(crate) fn condition(
    tree: &Tree,
    atoms: &Atoms,
    owner: NodeId,
    source: SourceId,
) -> (Option<QueryList>, Vec<Diagnostic>) {
    let attr = atoms.get("media").and_then(|name| tree.element(owner)?.attr(name));
    let mut diagnostics = Vec::new();
    let query = attr.map(|a| QueryList::parse_reported(&tokenize(&a.value), source, a.value_span, &mut diagnostics));
    (query, diagnostics)
}

impl Document {
    /// Insert a distinct link occurrence, or replace every occurrence of a named source.
    pub(crate) fn put_stylesheet(&mut self, name: &str, css: SourceText, linked: Option<&StyleLink>, origin: Origin) {
        if linked.is_none() {
            let named = self.sheet_info.iter().filter(|s| s.name == name);
            let named: Vec<u32> = named.map(|s| s.id).collect();
            if !named.is_empty() {
                let source = self.sources.add(name, css);
                for id in named {
                    self.replace_sheet(id, source, origin);
                }
                return;
            }
        }
        let source = self.sources.add(name, css);
        let mut diagnostics = Vec::new();
        let place = linked
            .map_or_else(Place::default, |l| Place::at(&l.href))
            .on_web(self.imports.web);
        let (mut sheet, shared) = read_sheet_in(
            self.imports.cooked(),
            &place,
            &SheetText::whole(&self.sources.get(source).text),
            source,
            0,
            origin,
            &mut self.atoms,
            &mut diagnostics,
        );
        let id = self.imports.id();
        let mut info = SheetInfo {
            place: Arc::new(place),
            ..SheetInfo::new(id, name, diagnostics, shared)
        };
        let mut at = self.sheets.len();
        if let Some(link) = linked {
            let owner = link.node;
            let order: SlimMap<_, _> = self
                .tree
                .descendants(self.tree.root())
                .enumerate()
                .map(|(i, n)| (n, i))
                .collect();
            let position = order[&owner];
            at = self
                .sheet_info
                .iter()
                .position(|s| s.owner.is_some_and(|n| order[&n] > position))
                .unwrap_or_else(|| {
                    self.sheet_info
                        .iter()
                        .rposition(|s| s.owner.is_some())
                        .map_or(1, |i| i + 1)
                })
                .min(at);
            (sheet.condition, info.media_diagnostics) = self.current_media_condition(owner, name);
            sheet.owner = Some(owner);
            info.owner = Some(owner);
        }
        self.sheets.insert(at, sheet);
        self.sheet_info.insert(at, info);
        self.index = None;
        self.follow_imports(id, &SlimMap::default());
    }

    /// Installs what the user agent's sheet has besides on a character grid, right after it.
    pub(crate) fn add_grid_styles(&mut self) {
        const NAME: &str = "<user-agent-grid>";
        if self.has_stylesheet(NAME) {
            return;
        }
        let source = self.sources.add(NAME, SourceText::BuiltIn(GRID_CSS));
        let mut diagnostics = Vec::new();
        let (sheet, shared) = read_sheet_in(
            crate::cook::own(),
            &Place::default(),
            &SheetText::whole(&self.sources.get(source).text),
            source,
            0,
            Origin::UserAgent,
            &mut self.atoms,
            &mut diagnostics,
        );
        debug_assert!(diagnostics.is_empty(), "{diagnostics:?}");
        self.sheets.insert(1, sheet);
        let id = self.imports.id();
        self.sheet_info.insert(1, SheetInfo::new(id, NAME, diagnostics, shared));
        self.index = None;
    }

    /// Attribute changes keep the old effective mask so the next update starts transitions normally.
    pub(crate) fn stylesheet_media_changed(&mut self, owner: NodeId) {
        let own = |s: &SheetInfo| s.owner == Some(owner) && s.import.is_none();
        let Some(i) = self.sheet_info.iter().position(own) else {
            return;
        };
        let name = self.sheet_info[i].name.clone();
        let (query, diagnostics) = self.current_media_condition(owner, &name);
        self.sheet_info[i].media_diagnostics = diagnostics;
        // And those it imports.
        for (sheet, info) in self.sheets.iter_mut().zip(&self.sheet_info) {
            if info.owner == Some(owner) {
                sheet.condition.clone_from(&query);
            }
        }
        if let Some(index) = &mut self.index {
            index.invalidate_media();
        }
    }

    fn current_media_condition(&mut self, owner: NodeId, name: &str) -> (Option<QueryList>, Vec<Diagnostic>) {
        let raw = self
            .atoms
            .get("media")
            .and_then(|name| self.tree.element(owner)?.attr(name))
            .map(|a| a.value.to_string());
        let mut diagnostics = Vec::new();
        let query = raw.map(|text| {
            let source = self
                .sources
                .add(format!("{name}#media-{}", owner.to_bits()), text.clone());
            QueryList::parse_reported(&tokenize(&text), source, Span::new(0, text.len()), &mut diagnostics)
        });
        (query, diagnostics)
    }

    /// Called after removing markup. Host-added sheets have no owner and remain installed.
    pub(crate) fn prune_stylesheets(&mut self) {
        for i in (0..self.sheet_info.len()).rev() {
            if self.sheet_info[i].owner.is_some_and(|n| self.tree.get(n).is_none()) {
                self.sheet_info.remove(i);
                self.sheets.remove(i);
                self.index = None;
            }
        }
        self.pending_links.retain(|l| self.tree.get(l.node).is_some());
        self.prune_imports();
    }

    /// Reorder markup-owned sheets among their slots, leaving host-installed sheets in place.
    pub(crate) fn reorder_stylesheets(&mut self) {
        // An `@scope` without a selector is of the element its sheet is in, which may be another now.
        let implicit = |s: &StyleSheet| s.owner.is_some() && s.scopes.iter().any(|s| s.start.is_none());
        if self.sheets.iter().any(implicit) {
            self.index = None;
        }
        let slots: Vec<_> = self
            .sheet_info
            .iter()
            .enumerate()
            .filter_map(|(i, s)| s.owner.map(|_| i))
            .collect();
        if slots.len() < 2 {
            return;
        }
        let order: SlimMap<_, _> = self
            .tree
            .descendants(self.tree.root())
            .enumerate()
            .map(|(i, n)| (n, i))
            .collect();
        let mut sorted = slots.clone();
        sorted.order_by_key(|&i| {
            self.sheet_info[i]
                .owner
                .and_then(|n| order.get(&n))
                .copied()
                .unwrap_or(usize::MAX)
        });
        if sorted == slots {
            return;
        }
        let mut pairs: Vec<_> = std::mem::take(&mut self.sheets)
            .into_iter()
            .zip(std::mem::take(&mut self.sheet_info))
            .map(Some)
            .collect();
        let owned: Vec<_> = sorted
            .into_iter()
            .map(|i| pairs[i].take().expect("owned sheet"))
            .collect();
        for (slot, pair) in slots.into_iter().zip(owned) {
            pairs[slot] = Some(pair);
        }
        (self.sheets, self.sheet_info) = pairs.into_iter().map(|p| p.expect("sheet slot")).unzip();
        self.index = None;
    }
}
