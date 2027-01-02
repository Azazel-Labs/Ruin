//! Adding, moving and removing elements: the page's structure, changed after it's read.

use crate::dom::{Atom, Atoms, Attr, Diagnostic, Element, NodeId, NodeKind, Span};

use crate::document::{Document, find_lotties, has_svg};

/// `name`'s atom, lowercased first when it has an uppercase letter (names are lowercase, as markup makes them).
pub(super) fn intern_lowercase(atoms: &mut Atoms, name: &str) -> Atom {
    if name.bytes().any(|b| b.is_ascii_uppercase()) {
        atoms.intern(&name.to_ascii_lowercase())
    } else {
        atoms.intern(name)
    }
}

/// The structure edits since the last update, which the next takes in place: it styles what was added or moved,
/// and splices it into the kept layout tree (see [`ruin::layout::Layouter::splice`]).
#[derive(Debug, Default)]
pub(crate) struct Splices {
    /// The elements whose children were added, moved or removed.
    pub parents: Vec<NodeId>,
    /// The removed nodes, every one of their subtrees', with the ids they had.
    pub removed: Vec<NodeId>,
    /// The roots of what was added: styled and laid out whole.
    pub inserted: Vec<NodeId>,
    /// The roots of what was moved: styled again, its boxes kept.
    pub moved: Vec<NodeId>,
}

impl Splices {
    pub fn is_empty(&self) -> bool {
        self.parents.is_empty()
    }

    pub fn clear(&mut self) {
        self.parents.clear();
        self.removed.clear();
        self.inserted.clear();
        self.moved.clear();
    }

    pub(crate) fn parent(&mut self, p: NodeId) {
        if self.parents.last() != Some(&p) {
            self.parents.push(p);
        }
    }
}

/// Markup parsed once by [`Document::template`], to copy into the page with [`Document::insert_template`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Template(NodeId);

impl Template {
    /// The template's element: kept out of the page, and the same for each copy.
    pub fn node(self) -> NodeId {
        self.0
    }
}

/// Why a structure edit was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditError {
    /// The parent, the node, the template or the node to insert before is no longer in the tree (or never was
    /// from it).
    Stale,
    /// The parent is a text node, which holds no children.
    NotAParent,
    /// The node to insert before isn't a child of the parent.
    NotAChild,
    /// The node would be moved into itself, or under itself.
    IntoItself,
    /// The document node can't be moved, copied or removed.
    Root,
    /// A template's markup made no element, or more than one.
    NotOneElement,
}

impl std::fmt::Display for EditError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            EditError::Stale => "the node is no longer in the document",
            EditError::NotAParent => "a text node holds no children",
            EditError::NotAChild => "the node to insert before isn't a child of the parent",
            EditError::IntoItself => "a node can't be moved under itself",
            EditError::Root => "the document node can't be moved, copied or removed",
            EditError::NotOneElement => "a template's markup makes exactly one element",
        })
    }
}

impl std::error::Error for EditError {}

impl Document {
    /// Parses `html` and puts what it makes into `parent`, before its child `before` (`None`: after its last
    /// child). Returns the top-level nodes it made, in order. The next update takes them in.
    ///
    /// Markup errors in `html` are reported with the page's diagnostics, under the name "inserted html". A
    /// `<style>` or a `<link>` in it is reported and not applied: add style sheets with
    /// [`Document::set_stylesheet`]. The source is retained for inspection and later diagnostics, including
    /// those in inline styles. Templates and clones keep their original markup location.
    pub fn insert_html(
        &mut self,
        parent: NodeId,
        before: Option<NodeId>,
        html: &str,
    ) -> Result<Vec<NodeId>, EditError> {
        self.check_place(parent, before)?;
        let context = crate::dom::Namespace::children_of(self.tree.element(parent), &self.atoms);
        let made = self.parse_fragment(html, "inserted html", context);
        for &copy in &made {
            match before {
                Some(b) => self.tree.insert_before(b, copy),
                None => self.tree.append(parent, copy),
            }
        }
        for &n in &made {
            self.find_fields(n, false);
            self.added(parent, n, false);
        }
        Ok(made)
    }

    /// Makes an element `tag` with the attributes `attrs`, puts it into `parent`, before its child `before`
    /// (`None`: after its last child), and returns it. The next update takes it in.
    ///
    /// This is how a front end builds the page without markup: nothing is parsed, and what's made is what
    /// [`Document::insert_html`] makes of the same element. Names are lowercase, as markup's are; one written
    /// otherwise is lowercased. An `input` made here is a text field as one in markup is.
    ///
    /// A name Ruin doesn't know is in [`Document::diagnostics`], as markup's are, at the line that made it when that's
    /// said ([`Document::set_site`]). Of an attribute given twice the first counts.
    pub fn create_element(
        &mut self,
        parent: NodeId,
        before: Option<NodeId>,
        tag: &str,
        attrs: &[(&str, &str)],
    ) -> Result<NodeId, EditError> {
        let node = self.make_element(parent, before, tag, attrs)?;
        self.check_made(node, attrs);
        Ok(node)
    }

    /// [`Document::create_element`] without a word of what's wrong with it: for Ruin's own, and what was checked where
    /// it came from.
    pub(crate) fn make_element(
        &mut self,
        parent: NodeId,
        before: Option<NodeId>,
        tag: &str,
        attrs: &[(&str, &str)],
    ) -> Result<NodeId, EditError> {
        self.check_place(parent, before)?;
        let context = crate::dom::Namespace::children_of(self.tree.element(parent), &self.atoms);
        let node = self.build_element(tag, attrs);
        let e = self.tree.element_mut(node).expect("new element");
        e.namespace = context.element(self.atoms.name(e.tag));
        self.place(parent, before, node);
        self.find_fields(node, false);
        self.added(parent, node, false);
        Ok(node)
    }

    /// Makes a text node of `text`, puts it into `parent`, before its child `before` (`None`: after its last
    /// child), and returns it. [`Document::set_text`] changes its text. The next update takes it in.
    pub fn create_text(&mut self, parent: NodeId, before: Option<NodeId>, text: &str) -> Result<NodeId, EditError> {
        self.check_place(parent, before)?;
        let node = self.tree.create(NodeKind::Text(text.into()), Span::default());
        self.place(parent, before, node);
        self.added(parent, node, false);
        Ok(node)
    }

    /// Mount a single node of a compiled binding block. Its children have
    /// their own instructions, so inactive branches are never cloned.
    #[cfg(feature = "bind")]
    pub(crate) fn insert_bound(
        &mut self,
        parent: NodeId,
        before: Option<NodeId>,
        kind: NodeKind,
        span: Span,
        source: Option<crate::dom::SourceId>,
    ) -> Result<NodeId, EditError> {
        self.check_place(parent, before)?;
        let node = self.tree.create(kind, span);
        self.tree.get_mut(node).unwrap().source = source;
        self.place(parent, before, node);
        if self.tree.element(node).is_some() {
            self.find_fields(node, false);
        }
        self.added(parent, node, false);
        Ok(node)
    }

    /// An element in no parent yet, its names interned lowercase.
    pub(crate) fn build_element(&mut self, tag: &str, attrs: &[(&str, &str)]) -> NodeId {
        let mut e = Element::new(intern_lowercase(&mut self.atoms, tag));
        for &(name, value) in attrs {
            let atom = intern_lowercase(&mut self.atoms, name);
            // As in markup, the first counts.
            if e.attr(atom).is_some() {
                continue;
            }
            // Kept read as markup keeps them, for selectors and lookups.
            if name.eq_ignore_ascii_case("id") {
                e.id = Some(self.atoms.intern(value.trim()));
            } else if name.eq_ignore_ascii_case("class") {
                e.classes = value.split_ascii_whitespace().map(|c| self.atoms.intern(c)).collect();
            }
            e.attrs.push(Attr {
                name: atom,
                value: value.into(),
                value_span: Span::default(),
            });
        }
        self.tree.create(NodeKind::Element(e), Span::default())
    }

    fn place(&mut self, parent: NodeId, before: Option<NodeId>, node: NodeId) {
        match before {
            Some(b) => self.tree.insert_before(b, node),
            None => self.tree.append(parent, node),
        }
    }

    /// Parses `html`, one element and what's in it, into a template: kept out of the page, to put copies of
    /// into it with [`Document::insert_template`], each as cheap as [`Document::insert_clone`] and with no
    /// parsing. A template belongs to the document that made it; [`Document::drop_template`] frees it.
    ///
    /// Markup errors in `html` are reported as [`Document::insert_html`]'s are, under the name "template".
    /// Refused with [`EditError::NotOneElement`] unless `html` makes exactly one element (whitespace around it
    /// is dropped).
    pub fn template(&mut self, html: &str) -> Result<Template, EditError> {
        let made = self.parse_fragment(html, "template", crate::dom::Namespace::Html);
        let mut element = None;
        let mut others = false;
        for &n in &made {
            match self.tree.get(n).map(|n| &n.kind) {
                Some(NodeKind::Element(_)) if element.is_none() => element = Some(n),
                Some(NodeKind::Text(t)) if t.trim().is_empty() => {}
                _ => others = true,
            }
        }
        let keep = element.filter(|_| !others);
        for &n in &made {
            if Some(n) != keep {
                self.tree.remove(n);
            }
        }
        keep.map(Template).ok_or(EditError::NotOneElement)
    }

    /// Puts a copy of `template` into `parent`, before its child `before` (`None`: after its last child), and
    /// returns it. The next update takes it in.
    pub fn insert_template(
        &mut self,
        parent: NodeId,
        before: Option<NodeId>,
        template: &Template,
    ) -> Result<NodeId, EditError> {
        self.insert_clone(parent, before, template.0)
    }

    /// Takes `node` and its subtree out of the page as a template, as [`Document::remove`] would, and returns it
    /// to copy back in with [`Document::insert_template`]: the template has its markup as it is now, without
    /// any user's interaction state. (What data binding does with a list's item.)
    pub fn take_template(&mut self, node: NodeId) -> Result<Template, EditError> {
        if self.tree.get(node).is_none() {
            return Err(EditError::Stale);
        }
        if node == self.tree.root() {
            return Err(EditError::Root);
        }
        let template = self.tree.clone_subtree(node);
        self.remove(node)?;
        Ok(Template(template))
    }

    /// Frees `template`'s nodes. Copies of it already in the page stay.
    pub fn drop_template(&mut self, template: Template) {
        if self.tree.get(template.0).is_some() && self.tree.node(template.0).parent().is_none() {
            self.tree.remove(template.0);
        }
    }

    /// Parses `html` into nodes of the tree that are in no parent yet, and returns its top-level ones in order.
    /// What's wrong in it is reported under `name`.
    pub(super) fn parse_fragment(&mut self, html: &str, name: &str, context: crate::dom::Namespace) -> Vec<NodeId> {
        // Parse with the document's source ID before grafting, so nodes and deferred diagnostics refer to
        // the fragment rather than to unrelated bytes in the original page.
        let source = self.sources.add(name, html);
        let markup = crate::dom::markup::parse_in(source, html, &mut self.atoms, context);
        let type_name = self.atoms.intern("type");
        let input = self.atoms.get("input");
        let mut found: Vec<Diagnostic> = markup.diagnostics;
        let tree = &markup.tree;
        if let Some(input) = input {
            for n in tree.descendants(tree.root()) {
                if tree.element(n).is_some_and(|e| e.tag == input)
                    && let Some(d) = crate::document::field::planned_type(tree, n, type_name, source)
                {
                    found.push(d);
                }
            }
        }
        crate::document::field::hint_problems(tree, &self.atoms, tree.root(), source, &mut found);
        for block in &markup.style_blocks {
            let at = block.offset as usize;
            found.push(
                Diagnostic::warning(
                    "inserted-style",
                    source,
                    Span::new(at, at + block.text.len()),
                    "a `<style>` in inserted markup isn't applied",
                )
                .with_help("add the sheet with `Document::set_stylesheet`"),
            );
        }
        for link in &markup.style_links {
            found.push(
                Diagnostic::warning(
                    "inserted-style",
                    source,
                    link.span,
                    format!("the style sheet `{}` linked in inserted markup isn't loaded", link.href),
                )
                .with_help("add the sheet with `Document::set_stylesheet`"),
            );
        }
        self.parse_diagnostics.extend(found);
        tree.children(tree.root()).map(|n| self.tree.graft(tree, n)).collect()
    }

    /// Puts a copy of `template` and its subtree into `parent`, before its child `before` (`None`: after its last
    /// child), and returns it. The copy has the template's markup without any user's interaction state. The next
    /// update takes it in.
    pub fn insert_clone(
        &mut self,
        parent: NodeId,
        before: Option<NodeId>,
        template: NodeId,
    ) -> Result<NodeId, EditError> {
        self.check_place(parent, before)?;
        if self.tree.get(template).is_none() {
            return Err(EditError::Stale);
        }
        if template == self.tree.root() {
            return Err(EditError::Root);
        }
        let copy = self.tree.clone_subtree(template);
        #[cfg(feature = "cast")]
        self.copy_passwords(template, copy);
        match before {
            Some(b) => self.tree.insert_before(b, copy),
            None => self.tree.append(parent, copy),
        }
        self.find_fields(copy, false);
        self.added(parent, copy, false);
        Ok(copy)
    }

    /// Moves `node` and its subtree into `parent`, before its child `before` (`None`: after its last child). It
    /// keeps its interaction state, and the users' pointers, presses and focus stay on what they were on. The next
    /// update takes it in.
    pub fn move_node(&mut self, node: NodeId, parent: NodeId, before: Option<NodeId>) -> Result<(), EditError> {
        self.check_place(parent, before)?;
        if self.tree.get(node).is_none() {
            return Err(EditError::Stale);
        }
        if node == self.tree.root() {
            return Err(EditError::Root);
        }
        if self.tree.is_inside(parent, node) {
            return Err(EditError::IntoItself);
        }
        if before == Some(node) {
            return Ok(());
        }
        let stylesheet_moved = self
            .sheet_info
            .iter()
            .any(|s| s.owner.is_some_and(|owner| self.tree.is_inside(owner, node)));
        // The states it holds for users are taken off the old ancestors and put on the new ones.
        self.chain_above(node, false);
        if let Some(old) = self.tree.node(node).parent() {
            self.splices.parent(old);
            self.svgs_changed
                .extend(crate::document::svg::svg_root(&self.tree, &self.atoms, old));
            self.children_changed(old);
        }
        match before {
            Some(b) => self.tree.insert_before(b, node),
            None => self.tree.append(parent, node),
        }
        self.chain_above(node, true);
        self.added(parent, node, true);
        if stylesheet_moved {
            self.reorder_stylesheets();
        }
        Ok(())
    }

    /// Removes `node` and its subtree from the page; their ids go stale. Users' pointers, presses and focus on
    /// any of them are let go of, as are the text fields, scroll offsets, translates and transitions they had.
    /// The next update takes it in.
    pub fn remove(&mut self, node: NodeId) -> Result<(), EditError> {
        if self.tree.get(node).is_none() {
            return Err(EditError::Stale);
        }
        if node == self.tree.root() {
            return Err(EditError::Root);
        }
        let leaves = self.leaves(node);
        // Something may be named by it, though it isn't drawn.
        self.access_edits += 1;
        self.select_content_changed(node);
        self.area_content_changed(node);
        self.release_inside(node);
        self.release_scroll_parts(node);
        // What's removed is let go of by the next update; its styles now, as its ids' slots may take new nodes.
        if let Some(parent) = self.tree.node(node).parent() {
            self.splices.parent(parent);
            self.svgs_changed
                .extend(crate::document::svg::svg_root(&self.tree, &self.atoms, parent));
        }
        let (svg, lottie, img) = (self.atoms.svg(), self.atoms.get("lottie"), self.atoms.get("img"));
        let (mut svgs, mut lotties, mut imgs) = (false, false, false);
        let mut styles = self.current.as_mut().map(|c| &mut c.0.styles);
        let generated = self.tree.has_generated();
        for n in self.tree.descendants(node) {
            self.splices.removed.push(n);
            if let Some(styles) = styles.as_deref_mut() {
                styles.forget(n);
            }
            // Its generated boxes go with it.
            if generated {
                let own = self.tree.generated(n).into_iter().flatten();
                for g in own.chain(self.tree.leaving(n).iter().copied()) {
                    for d in self.tree.with_generated(g) {
                        self.splices.removed.push(d);
                        if let Some(styles) = styles.as_deref_mut() {
                            styles.forget(d);
                        }
                    }
                }
            }
            if let Some(e) = self.tree.element(n) {
                svgs |= Some(e.tag) == svg;
                lotties |= Some(e.tag) == lottie;
                imgs |= Some(e.tag) == img;
            }
        }
        let parent = self.tree.node(node).parent();
        self.tree.remove(node);
        if let Some(p) = parent {
            self.children_changed(p);
            // A page flows as its `body` does until that's gone.
            if (self.current.as_ref()).is_some_and(|(frame, _)| frame.styles.flows_as_body(p)) {
                self.queue_restyle(p, false);
            }
        }
        if let Some(leaves) = leaves {
            self.send_off(node, leaves);
        }
        self.prune_stylesheets();
        self.media_changed(svgs, lotties);
        let tree = &self.tree;
        let live = |n: &NodeId| tree.get(*n).is_some();
        if imgs {
            self.imgs.retain(live);
            self.media.images.retain(|n, _| live(n));
        }
        #[cfg(feature = "cast")]
        self.passwords.retain(live);
        self.media.scroll.retain(|n, _| live(n));
        self.carousels.scrolled.retain(|n, _| live(n));
        self.media.translate.retain(|n, _| live(n));
        self.media.effect_inputs.retain(|n, _| live(n));
        self.looks.retain(live);
        self.media.views.retain(|n, _| live(n));
        self.input.turns_drawn.retain(|n, _| live(n));
        if let Some(commands) = &mut self.input.commands {
            commands.retain(live);
        }
        self.media.leaving.retain(|n, _| live(n));
        self.leaving.retain(|l| live(&l.node));
        self.scenes.retain(|n, _| live(n));
        self.overlays.retain(live);
        self.fits.retain(|n, _| live(n));
        self.orbits.retain(|(n, _), _| live(n));
        self.pins.retain(|n, p| live(n) && live(&p.view));
        self.pin_ranks.retain(|n, _| live(n));
        self.animating.retain(
            &self.media,
            &self.tree,
            #[cfg(feature = "event-trace")]
            (&self.atoms, self.events.frame),
        );
        self.media.tracks.retain(|t| live(&t.node));
        self.media.properties.retain(|t| live(&t.node));
        self.restyle.retain(|r| live(&r.node));
        self.restyle_at.clear();
        let at = self.restyle.iter().enumerate().map(|(i, r)| (r.node, i as u32));
        self.restyle_at.extend(at);
        self.texts_changed.retain(live);
        self.svgs_changed.retain(live);
        self.scrolled.retain(live);
        self.translated.retain(live);
        self.forget_fields();
        self.forget_events();
        self.forget_drags();
        Ok(())
    }

    /// Records that `node` was added to `parent`, or `moved` there, for the next update to take in.
    pub(crate) fn added(&mut self, parent: NodeId, node: NodeId, moved: bool) {
        self.splices.parent(parent);
        self.access_edits += 1;
        self.svgs_changed
            .extend(crate::document::svg::svg_root(&self.tree, &self.atoms, parent));
        if moved {
            self.splices.moved.push(node);
            // Under an element that isn't rendered it's unstyled, as it would be from the start.
            if parent != self.tree.root()
                && let Some((frame, _)) = &mut self.current
                && frame.styles.get(parent).is_none()
            {
                for n in self.tree.with_generated(node) {
                    frame.styles.forget(n);
                }
            }
        } else {
            self.splices.inserted.push(node);
        }
        self.select_content_changed(node);
        self.area_content_changed(node);
        self.children_changed(parent);
        // A radio button moved can join another group.
        if moved && self.tree.descendants(node).any(|n| self.tag_name(n) == Some("input")) {
            self.check_radios();
        }
        let (svg, lottie, img) = (self.atoms.svg(), self.atoms.get("lottie"), self.atoms.get("img"));
        let (mut svgs, mut lotties) = (false, false);
        let known = self.imgs.len();
        if svg.is_some() || lottie.is_some() || img.is_some() {
            for n in self.tree.descendants(node) {
                if let Some(e) = self.tree.element(n) {
                    svgs |= Some(e.tag) == svg;
                    lotties |= Some(e.tag) == lottie;
                    // One that's moved is known already.
                    if !moved && Some(e.tag) == img {
                        self.imgs.push(n);
                    }
                }
            }
        }
        self.show_images(known);
        self.named_file |= lotties || self.imgs.len() > known;
        if moved {
            // It may have moved into another player's UI.
            self.pads_changed();
        }
        self.media_changed(svgs, lotties);
    }

    /// After a structure edit: what's measured of scrolled containers' content is measured again, and the svg and
    /// `lottie` elements are found again when the edit had any.
    fn media_changed(&mut self, svgs: bool, lotties: bool) {
        self.scroll_ranges.clear();
        self.extents.clear();
        self.extents_stale = true;
        if svgs {
            self.has_svg = has_svg(&self.tree, &self.atoms);
        }
        if lotties {
            self.lotties = find_lotties(&self.tree, &self.atoms);
            self.find_playing();
        }
    }

    /// Whether `parent` can take a child before `before`.
    fn check_place(&self, parent: NodeId, before: Option<NodeId>) -> Result<(), EditError> {
        let p = self.tree.get(parent).ok_or(EditError::Stale)?;
        if matches!(p.kind, NodeKind::Text(_)) {
            return Err(EditError::NotAParent);
        }
        if let Some(b) = before {
            let b = self.tree.get(b).ok_or(EditError::Stale)?;
            if b.parent() != Some(parent) {
                return Err(EditError::NotAChild);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
