//! Changing the tree from code: elements, classes, states, attributes and text.

use super::*;
use crate::dom::Namespace;
use crate::{Change, SetError};

impl Document {
    /// Appends a copy of `template` and its subtree to `parent`. The next update takes it in.
    pub(crate) fn append_clone(&mut self, parent: NodeId, template: NodeId) -> NodeId {
        let copy = self.tree.clone_subtree(template);
        self.tree.append(parent, copy);
        self.added(parent, copy, false);
        copy
    }

    /// Appends a new, empty element to `parent`. The next update takes it in.
    pub(crate) fn append_element(&mut self, parent: NodeId, tag: &str) -> NodeId {
        let node = self.build_element(tag, &[]);
        self.tree.append(parent, node);
        self.added(parent, node, false);
        node
    }

    /// Whether what's in `node` reads right to left, by its own `dir` or an ancestor's, as `:dir()` has it.
    pub(crate) fn reads_rtl(&self, node: NodeId) -> bool {
        let mut at = Some(node);
        while let Some(n) = at {
            match self.attr(n, "dir") {
                Some(d) if d.eq_ignore_ascii_case("rtl") => return true,
                Some(d) if d.eq_ignore_ascii_case("ltr") => return false,
                _ => at = self.tree.get(n).and_then(|n| n.parent()),
            }
        }
        false
    }

    /// Records that nodes were added, moved or removed.
    pub(crate) fn restructured(&mut self) {
        self.restructured = true;
        self.scroll_ranges.clear();
        self.extents.clear();
        self.extents_stale = true;
        self.lotties = find_lotties(&self.tree, &self.atoms);
        self.has_svg = has_svg(&self.tree, &self.atoms);
        self.find_playing();
        self.imgs = find_tagged(&self.tree, &self.atoms, "img");
        self.find_shown();
    }
}

impl Document {
    /// The page's `<body>`, if it has one: a [`Document::new`] one does.
    pub fn body(&self) -> Option<NodeId> {
        let body = self.atoms.get("body")?;
        self.tree
            .descendants(self.tree.root())
            .find(|&n| self.tree.element(n).is_some_and(|e| e.tag == body))
    }

    /// The first element with `id`.
    pub fn element_by_id(&self, id: &str) -> Option<NodeId> {
        let id = self.atoms.get(id)?;
        self.tree
            .descendants(self.tree.root())
            .find(|&n| self.tree.element(n).is_some_and(|e| e.id == Some(id)))
    }

    /// Adds or removes one class token. Fails for an empty name or one containing ASCII whitespace, and when `node`
    /// isn't an element.
    /// For repeated mutations, register a [`crate::document::ClassId`] with [`Document::class`] once.
    pub fn set_class(&mut self, node: NodeId, class: &str, on: bool) -> Change {
        let Ok(class) = self.class(class) else {
            return Change::Failed(SetError::Invalid);
        };
        match self.set_class_id(node, class, on).result() {
            Ok(changed) => Change::when(changed),
            Err(_) => Change::Failed(self.why_not(node)),
        }
    }

    /// Why something can't be set on `node`: it's gone, or it takes no such thing.
    pub(crate) fn why_not(&self, node: NodeId) -> SetError {
        match self.tree.get(node) {
            Some(_) => SetError::NotTaken,
            None => SetError::Gone,
        }
    }

    /// Turns an element's own interaction state on or off (`:hover`, `:active`, `:focus` and the rest), apart
    /// from any user's. Hosts mostly move users' states instead, which keep these in step with them and set
    /// them on ancestors too, as CSS does: see [`Document::set_hovered`], [`Document::set_pressed`] and
    /// [`Document::focus`].
    pub fn set_state(&mut self, node: NodeId, state: ElementState, on: bool) -> Change {
        let Some(n) = self.tree.get_mut(node) else {
            return Change::Failed(SetError::Gone);
        };
        if !matches!(n.kind, NodeKind::Element(_)) {
            return Change::Failed(SetError::NotTaken);
        }
        if n.state.contains(state) == on {
            return Change::Unchanged;
        }
        n.state.set(state, on);
        self.restyle_from(node, &[Feature::State]);
        Change::Changed
    }

    /// Turns custom state `state` of element `node` on or off: what a custom control is (`open`, `busy`,
    /// `dragging`), which its CSS reads with `:state(open)`, as an HTML custom element's states are. Unlike a
    /// class, it isn't in the markup or the `class` attribute, so the page can't set it by mistake. Fails
    /// for a node that isn't an element, and for a `state` that isn't a CSS name (empty, or with a space).
    ///
    /// ```
    /// use ruin::{Change, Document};
    ///
    /// let css = "<style>my-dial:state(open) { color: red }</style><body><my-dial id=d>x</my-dial></body>";
    /// let mut doc = Document::from_html("dial.html", css);
    /// let dial = doc.element_by_id("d").unwrap();
    /// assert_eq!(doc.set_custom_state(dial, "open", true), Change::Changed);
    /// assert_eq!(doc.set_custom_state(dial, "open", true), Change::Unchanged);
    /// assert!(doc.has_custom_state(dial, "open"));
    /// ```
    pub fn set_custom_state(&mut self, node: NodeId, state: &str, on: bool) -> Change {
        if state.is_empty() || state.contains(|c: char| c.is_whitespace() || c == ')' || c == '(') {
            return Change::Failed(SetError::Invalid);
        }
        let state = self.atoms.intern(state);
        let change = self.tree.set_custom_state(node, state, on);
        if change.changed() {
            self.restyle_from(node, &[Feature::State]);
        }
        change
    }

    /// Whether element `node` has custom state `state` on ([`Document::set_custom_state`]).
    pub fn has_custom_state(&self, node: NodeId, state: &str) -> bool {
        self.atoms
            .get(state)
            .is_some_and(|a| self.tree.custom_states(node).contains(&a))
    }

    /// Records that the code at `site` built node `node`, for the inspector to show as where it was built, and for
    /// what's wrong with it to be reported at ([`Document::diagnostics`]): `doc.set_site(node, CodeSite::caller())` in a
    /// `#[track_caller]` function names its caller. Copies keep their original's site. What markup made, a template's
    /// copy too, is still reported at the markup. It changes nothing drawn, and fails when `node` isn't in the page.
    pub fn set_site(&mut self, node: NodeId, site: CodeSite) -> Change {
        if self.tree.get(node).is_none() {
            return Change::Failed(SetError::Gone);
        }
        let change = self.tree.set_site(node, site);
        if change.changed() {
            self.report_at_site(node);
        }
        change
    }

    /// Forgets where code built node `node`.
    pub fn clear_site(&mut self, node: NodeId) {
        if self.tree.site(node).is_some() {
            self.tree.clear_site(node);
            self.report_at_site(node);
        }
    }

    /// Where code built node `node` ([`Document::set_site`]), when code said.
    pub fn site(&self, node: NodeId) -> Option<&CodeSite> {
        self.tree.site(node)
    }

    /// Sets an attribute, or removes it with `None`. `class` and `id` set the element's classes and id too.
    /// Names are kept lowercase, as markup keeps them (SVG's `viewBox` is `viewbox`). Fails when `node`
    /// isn't an element.
    pub fn set_attr(&mut self, node: NodeId, name: &str, value: Option<&str>) -> Change {
        let lower;
        let name = if name.bytes().any(|b| b.is_ascii_uppercase()) {
            lower = name.to_ascii_lowercase();
            lower.as_str()
        } else {
            name
        };
        let name_atom = self.atoms.intern(name);
        let Some(e) = self.tree.element(node) else {
            return Change::Failed(self.why_not(node));
        };
        let was = e.attr(name_atom).map(|a| a.value.as_str());
        if was == value {
            return Change::Unchanged;
        }
        let new = was.is_none();
        #[cfg(feature = "cast")]
        if name == "type" {
            self.type_changes(node);
        }
        self.access_edits += 1;
        let mut features = std::mem::take(&mut self.features);
        features.clear();
        features.push(Feature::Attr(name_atom));
        match name {
            "class" => {
                let new: crate::dom::Classes = value
                    .unwrap_or("")
                    .split_ascii_whitespace()
                    .map(|c| self.atoms.intern(c))
                    .collect();
                let e = self.tree.element_mut(node).expect("an element");
                features.extend(e.classes.iter().chain(&new).map(|&c| Feature::Class(c)));
                e.classes = new;
            }
            "id" => {
                let new = value.map(|v| self.atoms.intern(v));
                let e = self.tree.element_mut(node).expect("an element");
                features.extend(e.id.into_iter().chain(new).map(Feature::Id));
                e.id = new;
            }
            // `:disabled` and `:enabled` read it, and these the form-control and link pseudo-classes.
            "disabled" | "href" | "required" | "readonly" | "checked" | "selected" | "type" | "min" | "max"
            | "open" => features.push(Feature::State),
            _ => {}
        }
        set_attr_value(self.tree.element_mut(node).expect("an element"), name_atom, value);
        if value.is_some() {
            self.check_attr(node, name_atom, new);
        }
        if name == "media" {
            self.stylesheet_media_changed(node);
        }
        self.restyle_from(node, &features);
        self.features = features;
        // These say whether it can have the focus.
        if matches!(name, "disabled" | "tabindex" | "href") {
            self.check_focus(node);
        }
        if self
            .atoms
            .get("lottie")
            .is_some_and(|l| self.tree.element(node).is_some_and(|e| e.tag == l))
        {
            self.svgs_changed.push(node);
            if matches!(name, "width" | "height") {
                self.texts_changed.push(node);
            }
            if matches!(name, "src" | "loop") {
                self.find_playing();
            }
        }
        // How tall a text area is.
        if name == "rows" && self.is_area(node) {
            self.texts_changed.push(node);
        }
        if name == "player" {
            self.pads_changed();
        }
        // A canvas's size comes from these.
        if matches!(name, "width" | "height")
            && self
                .atoms
                .get("canvas")
                .is_some_and(|c| self.tree.element(node).is_some_and(|e| e.tag == c))
        {
            self.texts_changed.push(node);
        }
        // An open dialog or popover without what lets it be open is closed.
        if value.is_none() && matches!(name, "open" | "popover") {
            self.overlay_attr_removed(node, name);
        }
        if matches!(name, "src" | "width" | "height")
            && self
                .atoms
                .get("img")
                .is_some_and(|l| self.tree.element(node).is_some_and(|e| e.tag == l))
        {
            if name == "src" {
                self.find_shown();
            } else {
                self.texts_changed.push(node);
            }
        }
        if self
            .tree
            .element(node)
            .is_some_and(|e| e.namespace == Namespace::MathMl)
        {
            // Its style and its layout read them, and what's over or under it is styled by whether it's an accent.
            self.queue_restyle(node, matches!(name, "accent" | "accentunder"));
            self.texts_changed.push(node);
        }
        // A table's attributes are declarations, some of them of its cells', and others say which columns and rows a cell
        // covers.
        if crate::style::table_hints::ATTRIBUTES.contains(&name) {
            self.queue_restyle(node, matches!(name, "cellpadding" | "border"));
        }
        if matches!(name, "colspan" | "rowspan" | "span") {
            self.texts_changed.push(node);
        }
        if let Some(svg) = svg_root(&self.tree, &self.atoms, node) {
            self.svgs_changed.push(svg);
            // An svg's size comes from these.
            if svg == node && matches!(name, "width" | "height" | "viewbox") {
                self.texts_changed.push(node);
            }
        }
        if matches!(
            name,
            "value"
                | "placeholder"
                | "type"
                | "checked"
                | "min"
                | "max"
                | "step"
                | "src"
                | "alt"
                | "multiple"
                | "pattern"
        ) {
            self.field_attr_changed(node, name);
        }
        if field::is_hint_attr(name) {
            self.hint_attr_changed();
        }
        if matches!(name, "selected" | "label" | "value" | "disabled" | "multiple" | "size") {
            self.select_attr_changed(node, name);
        }
        if matches!(
            name,
            "required"
                | "min"
                | "max"
                | "step"
                | "minlength"
                | "pattern"
                | "multiple"
                | "type"
                | "name"
                | "disabled"
                | "readonly"
        ) {
            self.constraint_attr_changed(node, name);
        }
        if name == "form" || (name == "id" && !self.tree.form_links().is_empty()) {
            self.link_forms();
        }
        if name == "disabled" && self.tag_name(node) == Some("fieldset") {
            self.fieldset_changed(node);
        }
        Change::Changed
    }

    /// Makes `node` the document's target element (`:target`), as a URL's fragment names one, or leaves it with
    /// none. A host following a link to `#id` finds it with [`Document::element_by_id`]. Fails
    /// when `node` isn't an element of the page.
    pub fn set_target(&mut self, node: Option<NodeId>) -> Change {
        if let Some(n) = node.filter(|&n| self.tree.element(n).is_none()) {
            return Change::Failed(self.why_not(n));
        }
        if node == self.target() {
            return Change::Unchanged;
        }
        if let Some(old) = self.target() {
            self.set_state(old, ElementState::TARGET, false);
        }
        self.target = node;
        if let Some(n) = node {
            self.set_state(n, ElementState::TARGET, true);
        }
        Change::Changed
    }

    /// The document's target element, if it has one (see [`Document::set_target`]); none once it's removed.
    pub fn target(&self) -> Option<NodeId> {
        self.target
            .filter(|&n| self.tree.get(n).is_some_and(|n| n.state.contains(ElementState::TARGET)))
    }

    /// Replaces a text node's text, or an element's first text child's; an element with nothing in it gets the text
    /// as its content. A `textarea`'s is its starting value, which shows until a user edits it
    /// ([`Document::set_value`] sets what it holds now). The C API's `ruin_document_set_text` does the same. Fails
    /// for a node that takes no text ([`Document::takes_text`]).
    pub fn set_text(&mut self, node: NodeId, text: &str) -> Change {
        let node = self.area_content(node).unwrap_or(node);
        let node = match self.text_in(node) {
            Some(n) => n,
            None if !self.takes_text(node) => return Change::Failed(self.why_not(node)),
            None if text.is_empty() => return Change::Unchanged,
            None => {
                return match self.create_text(node, None, text) {
                    Ok(_) => Change::Changed,
                    Err(_) => Change::Failed(self.why_not(node)),
                };
            }
        };
        let Some(n) = self.tree.get_mut(node) else {
            return Change::Failed(SetError::Gone);
        };
        let emptied = match &mut n.kind {
            NodeKind::Text(t) if t != text => {
                let was = t.is_empty();
                t.set(text);
                was != text.is_empty()
            }
            _ => return Change::Unchanged,
        };
        self.access_edits += 1;
        // `:empty` reads whether there's text.
        if emptied && let Some(p) = self.tree.node(node).parent() {
            self.emptiness_changed(p);
        }
        // Text in an svg is part of its drawing, which repaints; layout doesn't see it.
        let svg = if self.has_svg {
            svg_root(&self.tree, &self.atoms, node)
        } else {
            None
        };
        match svg {
            Some(svg) => self.svgs_changed.push(svg),
            None => self.texts_changed.push(node),
        }
        self.select_content_changed(node);
        self.area_content_changed(node);
        Change::Changed
    }

    /// Whether [`Document::set_text`] has somewhere to put text: `node` is a text node, an element with text right in
    /// it, or an element with nothing in it at all. An element that holds only other elements takes none (which of
    /// them is meant?), nor does one that never shows text of its own, such as `img`, `input`, `select` or an svg's
    /// `rect`.
    pub fn takes_text(&self, node: NodeId) -> bool {
        let node = self.area_content(node).unwrap_or(node);
        self.text_in(node).is_some()
            || self.tree.element(node).is_some_and(|e| {
                let tag = self.atoms.name(e.tag);
                self.tree.children(node).next().is_none()
                    && match e.namespace {
                        Namespace::Svg => matches!(tag, "text" | "tspan" | "textPath" | "textpath"),
                        _ => {
                            !crate::dom::markup::is_void(tag) && !matches!(tag, "select" | "svg" | "canvas" | "lottie")
                        }
                    }
            })
    }

    /// `node` when it's a text node, or the first text right in it.
    fn text_in(&self, node: NodeId) -> Option<NodeId> {
        let is_text = |&n: &NodeId| matches!(self.tree.get(n).map(|n| &n.kind), Some(NodeKind::Text(_)));
        Some(node)
            .filter(is_text)
            .or_else(|| self.tree.get(node).and_then(|_| self.tree.children(node).find(is_text)))
    }
}

/// Sets or removes an attribute's value, keeping its place.
pub(crate) fn set_attr_value(e: &mut crate::dom::Element, name: Atom, value: Option<&str>) {
    let at = e.attrs.iter().position(|a| a.name == name);
    match (at, value) {
        (Some(i), Some(v)) => e.attrs[i].value.set(v),
        (Some(i), None) => {
            e.attrs.remove(i);
        }
        (None, Some(v)) => e.attrs.push(Attr {
            name,
            value: v.into(),
            value_span: Span::default(),
        }),
        (None, None) => {}
    }
}

pub(crate) fn num(v: f32) -> String {
    let r = (v * 100.0).round() / 100.0;
    if r == r.trunc() {
        format!("{}", r as i64)
    } else {
        format!("{r}")
    }
}

pub(crate) fn clip(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut t: String = s.chars().take(max - 1).collect();
        t.push('…');
        t
    }
}
