//! What an element is called and described as: a simplified accessible name computation (W3C accname), from
//! `aria-labelledby`, `aria-label`, what the host language gives it (a `<label>`, `alt`, `value`, a `<legend>`),
//! its content where its role takes that, then `title` and `placeholder`.

use crate::dom::{NodeId, NodeKind};
use crate::style::computed::{Display, Visibility};

use crate::document::Document;
use crate::document::access::own::Owned;
use crate::document::access::role::Role;

/// How deep `aria-labelledby` and content are followed into each other, so a cycle of references ends.
const DEPTH: u8 = 4;

impl Document {
    /// Whether `node` is hidden from assistive technology: not rendered (`display: none`, `hidden`), or in something
    /// that isn't, or inside an element with `aria-hidden="true"`.
    pub(crate) fn access_hidden(&self, node: NodeId) -> bool {
        let frame = self.current.as_ref().map(|(f, _)| f);
        // A closed select's options aren't drawn, but they're what it has to choose from.
        let choice =
            |n: NodeId| matches!(self.tag_name(n), Some("option" | "optgroup")) && self.attr(n, "hidden").is_none();
        let hides = |n: NodeId| {
            let style = frame.map(|f| f.styles.get(n));
            style.is_some_and(|s| s.is_some_and(|s| s.display == Display::None) && !choice(n))
                || self
                    .attr(n, "aria-hidden")
                    .is_some_and(|v| v.trim().eq_ignore_ascii_case("true"))
        };
        let rendered = frame.is_none_or(|f| match self.tree.node(node).kind {
            NodeKind::Text(_) => (self.tree.node(node).parent())
                .and_then(|p| f.styles.get(p))
                .is_some_and(|s| s.visibility == Visibility::Visible),
            _ => f.styles.get(node).is_some(),
        });
        !rendered || std::iter::once(node).chain(self.tree.ancestors(node)).any(hides)
    }

    /// The text of the elements `ids` (space-separated `id`s) names, each its name or its content.
    fn referenced_text(&self, owned: &Owned, ids: &str, depth: u8) -> String {
        let mut out = String::new();
        for id in ids.split_ascii_whitespace() {
            let Some(n) = self.element_by_id(id) else { continue };
            // A referenced element counts even when hidden, as accname says, by its content.
            let t = self
                .attr(n, "aria-label")
                .map(str::to_owned)
                .filter(|s| !s.trim().is_empty());
            let t = t.unwrap_or_else(|| self.content_text(owned, n, depth, true));
            push_words(&mut out, &t);
        }
        out
    }

    /// The text an element's content makes: its text nodes, and in place of each child element that child's own
    /// name (an image's `alt`, a field's value), hidden content left out unless `hidden_too`.
    pub(crate) fn content_text(&self, owned: &Owned, node: NodeId, depth: u8, hidden_too: bool) -> String {
        let mut out = String::new();
        self.collect_text(owned, node, depth, hidden_too, &mut out);
        out
    }

    fn collect_text(&self, owned: &Owned, node: NodeId, depth: u8, hidden_too: bool, out: &mut String) {
        for c in owned.children(self, node) {
            if !hidden_too && self.access_hidden(c) {
                continue;
            }
            match &self.tree.node(c).kind {
                NodeKind::Text(t) => push_words(out, t),
                NodeKind::Element(_) if depth > 0 => {
                    if self
                        .tag_name(c)
                        .is_some_and(|t| matches!(t, "script" | "style" | "head" | "title"))
                    {
                        continue;
                    }
                    // An embedded control adds its value, not its name: a text field its text, a select its
                    // choice, a checkbox nothing.
                    match self.tag_name(c) {
                        Some("input" | "textarea") => {
                            let kind = self.attr(c, "type").unwrap_or("").to_ascii_lowercase();
                            if !matches!(
                                kind.as_str(),
                                "checkbox" | "radio" | "button" | "submit" | "reset" | "image"
                            ) {
                                push_words(out, self.value(c).unwrap_or(""));
                                continue;
                            }
                            if matches!(kind.as_str(), "checkbox" | "radio") {
                                continue;
                            }
                        }
                        Some("select") => {
                            if let Some(o) = self.selected_option(c) {
                                self.collect_text(owned, o, depth - 1, hidden_too, out);
                            }
                            continue;
                        }
                        _ => {}
                    }
                    let own = self
                        .explicit_name(owned, c, depth - 1)
                        .or_else(|| self.host_name(owned, c, depth - 1));
                    match own {
                        Some(name) => push_words(out, &name),
                        None => self.collect_text(owned, c, depth - 1, hidden_too, out),
                    }
                }
                _ => {}
            }
        }
    }

    /// The name `aria-labelledby` or `aria-label` gives `node`.
    fn explicit_name(&self, owned: &Owned, node: NodeId, depth: u8) -> Option<String> {
        if let Some(ids) = self.attr(node, "aria-labelledby")
            && depth > 0
        {
            let t = self.referenced_text(owned, ids, depth - 1);
            if !t.is_empty() {
                return Some(t);
            }
        }
        self.attr(node, "aria-label").map(collapse).filter(|s| !s.is_empty())
    }

    /// The name HTML gives `node` itself: an `img`'s `alt`, a field's `<label>`s, a button input's `value`, a
    /// `fieldset`'s `legend`, a `figure`'s `figcaption`, a `math`'s `alttext` or what it says.
    fn host_name(&self, owned: &Owned, node: NodeId, depth: u8) -> Option<String> {
        let tag = self.tag_name(node)?;
        let kind = self.attr(node, "type").unwrap_or("").to_ascii_lowercase();
        let named = match tag {
            // A button's picture says which button it is, unless the page does (or `alt=""` says to leave it out).
            "img" => self.attr(node, "alt").map(collapse).or_else(|| self.pad_label(node)),
            "math" => {
                let alt = self.attr(node, "alttext").map(collapse).filter(|a| !a.is_empty());
                alt.or_else(|| Some(self.content_text(owned, node, depth, false)))
            }
            "input" if matches!(kind.as_str(), "button" | "submit" | "reset") => {
                let v = self.attr(node, "value").map(collapse).filter(|v| !v.is_empty());
                v.or_else(|| match kind.as_str() {
                    "submit" => Some("Submit".into()),
                    "reset" => Some("Reset".into()),
                    _ => None,
                })
            }
            "input" if kind == "image" => {
                let own = self.attr(node, "alt").map(collapse).filter(|a| !a.is_empty());
                own.or_else(|| self.label_text(owned, node, depth))
            }
            // What it's for, and what was chosen.
            "input" if kind == "file" => {
                let mut name = self.label_text(owned, node, depth).unwrap_or_default();
                push_words(&mut name, &self.text_of(node));
                Some(name)
            }
            "input" | "select" | "textarea" | "button" => self.label_text(owned, node, depth),
            "fieldset" => self.first_child_text(owned, node, "legend", depth),
            "figure" => self.first_child_text(owned, node, "figcaption", depth),
            "table" => self.first_child_text(owned, node, "caption", depth),
            _ => None,
        };
        named.filter(|s| !s.is_empty())
    }

    /// The text of the `<label>`s for `field`: those whose `for` names its `id`, and the one holding it.
    fn label_text(&self, owned: &Owned, field: NodeId, depth: u8) -> Option<String> {
        let mut out = String::new();
        let id = self
            .tree
            .element(field)
            .and_then(|e| e.id)
            .map(|a| self.atoms.name(a).to_owned());
        if let Some(id) = id
            && let Some(body) = self.body()
        {
            for n in self.tree.descendants(body) {
                if self.tag_name(n) == Some("label") && self.attr(n, "for") == Some(id.as_str()) {
                    push_words(&mut out, &self.label_content(owned, n, field, depth));
                }
            }
        }
        if out.is_empty()
            && let Some(l) = self.tree.ancestors(field).find(|&a| self.tag_name(a) == Some("label"))
            && self.attr(l, "for").is_none()
        {
            push_words(&mut out, &self.label_content(owned, l, field, depth));
        }
        (!out.is_empty()).then_some(out)
    }

    /// A label's text, without the field it names when it holds it.
    fn label_content(&self, owned: &Owned, label: NodeId, field: NodeId, depth: u8) -> String {
        let mut out = String::new();
        for c in owned.children(self, label) {
            if c == field || self.access_hidden(c) {
                continue;
            }
            match &self.tree.node(c).kind {
                NodeKind::Text(t) => push_words(&mut out, t),
                NodeKind::Element(_) if self.tree.is_inside(field, c) => {
                    push_words(&mut out, &self.label_content(owned, c, field, depth))
                }
                NodeKind::Element(_) => push_words(&mut out, &self.content_text_of(owned, c, depth)),
                _ => {}
            }
        }
        out
    }

    fn content_text_of(&self, owned: &Owned, node: NodeId, depth: u8) -> String {
        self.explicit_name(owned, node, depth)
            .or_else(|| self.host_name(owned, node, depth))
            .unwrap_or_else(|| self.content_text(owned, node, depth, false))
    }

    fn first_child_text(&self, owned: &Owned, node: NodeId, tag: &str, depth: u8) -> Option<String> {
        let c = self.tree.children(node).find(|&c| self.tag_name(c) == Some(tag))?;
        Some(self.content_text_of(owned, c, depth))
    }

    /// `node`'s accessible name as `role` takes it, and whether `title` went into it (so it isn't its
    /// description too).
    pub(crate) fn access_name(&self, owned: &Owned, node: NodeId, role: Role) -> (String, bool) {
        if let NodeKind::Text(t) = &self.tree.node(node).kind {
            return (collapse(t), false);
        }
        if let Some(n) = self.scroll_part_name(node) {
            return (n, false);
        }
        if let Some(n) = self
            .explicit_name(owned, node, DEPTH)
            .or_else(|| self.host_name(owned, node, DEPTH))
        {
            return (n, false);
        }
        if role.named_by_content() && !matches!(role, Role::Generic | Role::Paragraph | Role::ListItem) {
            let t = self.content_text(owned, node, DEPTH, false);
            if !t.is_empty() {
                return (t, false);
            }
        }
        if let Some(t) = self.attr(node, "title").map(collapse).filter(|t| !t.is_empty()) {
            return (t, true);
        }
        if role.is_text_input()
            && let Some(p) = self.attr(node, "placeholder").map(collapse).filter(|t| !t.is_empty())
        {
            return (p, false);
        }
        (String::new(), false)
    }

    /// `node`'s description: what `aria-describedby` names, else `aria-description`, else its `title` when that
    /// didn't name it.
    pub(crate) fn access_description(&self, owned: &Owned, node: NodeId, title_named: bool) -> String {
        if let Some(ids) = self.attr(node, "aria-describedby") {
            let t = self.referenced_text(owned, ids, DEPTH);
            if !t.is_empty() {
                return t;
            }
        }
        if let Some(d) = self
            .attr(node, "aria-description")
            .map(collapse)
            .filter(|t| !t.is_empty())
        {
            return d;
        }
        // The hint it shows when it's pointed at says it too.
        if let Some(n) = self.hint_of(node) {
            let t = collapse(&self.content_text(owned, n, DEPTH, true));
            if !t.is_empty() {
                return t;
            }
        }
        if title_named {
            return String::new();
        }
        self.attr(node, "title").map(collapse).unwrap_or_default()
    }
}

/// `s` with its runs of white space made one space, and none at the ends.
pub(crate) fn collapse(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    push_words(&mut out, s);
    out
}

/// Adds `s`'s words to `out`, a space between them and what `out` ends with.
pub(super) fn push_words(out: &mut String, s: &str) {
    for w in s.split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(w);
    }
}
