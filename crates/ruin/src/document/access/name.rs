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

/// How an element is read for a name.
#[derive(Clone, Copy)]
struct Reading {
    /// How many elements further in it goes.
    depth: u8,
    /// Hidden content too.
    hidden: bool,
    /// A label is being read: what's in it isn't named by a label, which may be the same one.
    label: bool,
}

impl Reading {
    const NAME: Reading = Reading {
        depth: DEPTH,
        hidden: false,
        label: false,
    };

    /// One element further in.
    fn inner(self) -> Reading {
        Reading {
            depth: self.depth.saturating_sub(1),
            ..self
        }
    }
}

impl Document {
    /// Whether `node` is hidden from assistive technology: not rendered (`display: none`, `hidden`), or in something
    /// that isn't, or inside an element with `aria-hidden="true"`.
    pub(crate) fn access_hidden(&self, node: NodeId) -> bool {
        let rendered = self
            .current
            .as_ref()
            .is_none_or(|(frame, _)| match self.tree.node(node).kind {
                NodeKind::Text(_) => (self.tree.node(node).parent())
                    .and_then(|p| frame.styles.get(p))
                    .is_some_and(|s| s.visibility == Visibility::Visible),
                // A closed select's options have no box, and are its choices still. What's in any other
                // `display: none` element has no style at all.
                _ => frame.styles.get(node).is_some_and(|s| {
                    s.display != Display::None
                        || (matches!(self.tag_name(node), Some("option" | "optgroup"))
                            && self.attr(node, "hidden").is_none())
                }),
            });
        !rendered
            || std::iter::once(node).chain(self.tree.ancestors(node)).any(|a| {
                self.attr(a, "aria-hidden")
                    .is_some_and(|v| v.trim().eq_ignore_ascii_case("true"))
            })
    }

    /// The text of the elements `ids` (space-separated `id`s) names, each its name or its content.
    fn referenced_text(&self, owned: &Owned, ids: &str, how: Reading) -> String {
        let mut out = String::new();
        let how = Reading { hidden: true, ..how };
        for id in ids.split_ascii_whitespace() {
            let Some(n) = self.element_by_id(id) else { continue };
            // A referenced element counts even when hidden, as accname says, by its content.
            let t = self
                .attr(n, "aria-label")
                .map(str::to_owned)
                .filter(|s| !s.trim().is_empty());
            let t = t.unwrap_or_else(|| self.content(owned, n, how));
            push_words(&mut out, &t);
        }
        out
    }

    /// The text an element's content makes: its text nodes, and in place of each child element that child's own
    /// name (an image's `alt`, a field's value), hidden content left out unless `hidden_too`.
    pub(crate) fn content_text(&self, owned: &Owned, node: NodeId, depth: u8, hidden_too: bool) -> String {
        let how = Reading {
            depth,
            hidden: hidden_too,
            label: false,
        };
        self.content(owned, node, how)
    }

    fn content(&self, owned: &Owned, node: NodeId, how: Reading) -> String {
        let mut out = String::new();
        self.collect_text(owned, node, how, &mut out);
        out
    }

    fn collect_text(&self, owned: &Owned, node: NodeId, how: Reading, out: &mut String) {
        if let Some(alt) = self.content_alt(node) {
            push_words(out, &alt);
            return;
        }
        for c in owned.children(self, node) {
            self.collect_child(owned, c, how, out);
        }
    }

    /// Adds what `c` says as part of what holds it.
    fn collect_child(&self, owned: &Owned, c: NodeId, how: Reading, out: &mut String) {
        if !how.hidden && self.access_hidden(c) {
            return;
        }
        if let NodeKind::Text(t) = &self.tree.node(c).kind {
            push_words(out, t);
            return;
        }
        let Some(tag) = self.tag_name(c) else { return };
        if how.depth == 0 || matches!(tag, "script" | "style" | "head" | "title") {
            return;
        }
        let inner = how.inner();
        // An embedded control adds its value, not its name: a text field its text, a select its
        // choice, a checkbox nothing. A password isn't said, nor how long it is.
        match tag {
            // That's a file, not a word of what it's in.
            "code-editor" if self.is_code_editor(c) => return,
            "input" | "textarea" => {
                let kind = self.attr(c, "type").unwrap_or("").to_ascii_lowercase();
                if !matches!(
                    kind.as_str(),
                    "checkbox" | "radio" | "button" | "submit" | "reset" | "image"
                ) {
                    if !self.field_is_password(c) {
                        push_words(out, self.value(c).unwrap_or(""));
                    }
                    return;
                }
                if matches!(kind.as_str(), "checkbox" | "radio") {
                    return;
                }
            }
            "select" => {
                if let Some(o) = self.selected_option(c) {
                    self.collect_text(owned, o, inner, out);
                }
                return;
            }
            _ => {}
        }
        let own = self
            .explicit_name(owned, c, inner)
            .or_else(|| self.host_name(owned, c, inner));
        match own {
            Some(name) => push_words(out, &name),
            None => self.collect_text(owned, c, inner, out),
        }
    }

    /// The name `aria-labelledby` or `aria-label` gives `node`.
    fn explicit_name(&self, owned: &Owned, node: NodeId, how: Reading) -> Option<String> {
        if let Some(ids) = self.attr(node, "aria-labelledby")
            && how.depth > 0
        {
            let t = self.referenced_text(owned, ids, how.inner());
            if !t.is_empty() {
                return Some(t);
            }
        }
        self.attr(node, "aria-label").map(collapse).filter(|s| !s.is_empty())
    }

    /// What the page says for the image it puts in the place of element `node`: `content: url(logo.svg) / "Acme"`.
    pub(crate) fn content_alt(&self, node: NodeId) -> Option<String> {
        let content = &self.current.as_ref()?.0.styles.get(node)?.content;
        content.replacement()?;
        crate::document::generated::said_instead(&self.tree, &self.atoms, node, content).map(|t| collapse(&t))
    }

    /// The name HTML gives `node` itself: an `img`'s `alt`, a field's `<label>`s, a button input's `value`, a
    /// `fieldset`'s `legend`, a `figure`'s `figcaption`, a `math`'s `alttext` or what it says.
    fn host_name(&self, owned: &Owned, node: NodeId, how: Reading) -> Option<String> {
        let tag = self.tag_name(node)?;
        if let Some(alt) = self.content_alt(node) {
            return Some(alt).filter(|s| !s.is_empty());
        }
        let kind = self.attr(node, "type").unwrap_or("").to_ascii_lowercase();
        let named = match tag {
            // A button's picture says which button it is, unless the page does (or `alt=""` says to leave it out).
            "img" => self.attr(node, "alt").map(collapse).or_else(|| self.pad_label(node)),
            "math" => {
                let alt = self.attr(node, "alttext").map(collapse).filter(|a| !a.is_empty());
                alt.or_else(|| Some(self.content(owned, node, Reading { hidden: false, ..how })))
            }
            "input" if matches!(kind.as_str(), "button" | "submit" | "reset") => {
                let v = self.attr(node, "value").map(collapse).filter(|v| !v.is_empty());
                v.or_else(|| match kind.as_str() {
                    "submit" => Some("Submit".into()),
                    "reset" => Some("Reset".into()),
                    _ => None,
                })
            }
            "input" | "select" | "textarea" | "button" | "code-editor" if how.label => None,
            "input" | "select" | "textarea" | "button" | "code-editor" => self.label_text(owned, node, how),
            "fieldset" => self.first_child_text(owned, node, "legend", how),
            "figure" => self.first_child_text(owned, node, "figcaption", how),
            "table" => self.first_child_text(owned, node, "caption", how),
            _ => None,
        };
        named.filter(|s| !s.is_empty())
    }

    /// The text of the `<label>`s for `field`: those whose `for` names its `id`, and the one holding it.
    fn label_text(&self, owned: &Owned, field: NodeId, how: Reading) -> Option<String> {
        // What's right in a label is read as far in as the field itself would be.
        let how = Reading {
            depth: how.depth + 1,
            hidden: false,
            label: true,
        };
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
                    push_words(&mut out, &self.label_content(owned, n, field, how));
                }
            }
        }
        if out.is_empty()
            && let Some(l) = self.tree.ancestors(field).find(|&a| self.tag_name(a) == Some("label"))
            && self.attr(l, "for").is_none()
        {
            push_words(&mut out, &self.label_content(owned, l, field, how));
        }
        (!out.is_empty()).then_some(out)
    }

    /// A label's text, without the field it names when it holds it. Another field in it adds its value: its name may
    /// come from this label too.
    fn label_content(&self, owned: &Owned, label: NodeId, field: NodeId, how: Reading) -> String {
        let mut out = String::new();
        for c in owned.children(self, label) {
            if c == field || self.access_hidden(c) {
                continue;
            }
            if self.tree.is_inside(field, c) {
                push_words(&mut out, &self.label_content(owned, c, field, how));
            } else {
                self.collect_child(owned, c, how, &mut out);
            }
        }
        out
    }

    fn first_child_text(&self, owned: &Owned, node: NodeId, tag: &str, how: Reading) -> Option<String> {
        let c = self.tree.children(node).find(|&c| self.tag_name(c) == Some(tag))?;
        let how = Reading { hidden: false, ..how };
        let named = self
            .explicit_name(owned, c, how)
            .or_else(|| self.host_name(owned, c, how));
        Some(named.unwrap_or_else(|| self.content(owned, c, how)))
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
            .explicit_name(owned, node, Reading::NAME)
            .or_else(|| self.host_name(owned, node, Reading::NAME))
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
            let t = self.referenced_text(owned, ids, Reading::NAME);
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
