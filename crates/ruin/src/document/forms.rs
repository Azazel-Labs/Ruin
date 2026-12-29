//! What a form does with all its controls at once: puts them back to what the page says ([`Document::reset_form`]) and
//! shows which aren't filled in as they ask ([`Document::report_validity`]).

use crate::Change;
use crate::dom::{ElementState, Namespace, NodeId, USERS};

use crate::document::buttons::ButtonKind;
use crate::document::focus::FocusFrom;
use crate::document::{Document, User};

impl Document {
    /// Whether form control `node` can't be used: it has `disabled`, or a `fieldset` it's in does (but for what's in
    /// that one's first `legend`), as `:disabled` matches. Anything else is when it has `disabled`.
    pub(crate) fn is_disabled(&self, node: NodeId) -> bool {
        crate::style::selector::disabled(&self.tree, node, &self.atoms)
    }

    /// Restyles what's in `fieldset` `node`, whose `disabled` changed, and lets go of the focus in it.
    pub(crate) fn fieldset_changed(&mut self, node: NodeId) {
        self.queue_restyle(node, true);
        for number in 1..=USERS {
            let user = User::new(number).expect("a user");
            if let Some(n) = self.focused(user)
                && self.tree.is_inside(n, node)
            {
                self.check_focus(n);
            }
        }
        self.form_changed(node, true);
    }

    /// Whether adding or taking away `node`, with what's in it, may change which form a control names
    /// ([`Document::link_forms`]).
    pub(crate) fn names_forms(&self, node: NodeId) -> bool {
        let Some(form) = self.atoms.get("form") else {
            return false;
        };
        let linked = !self.tree.form_links().is_empty();
        self.tree.descendants(node).chain([node]).any(|n| {
            self.tree.element(n).is_some_and(|e| {
                (e.attr(form).is_some() && e.namespace == Namespace::Html)
                    || (linked && e.id.is_some() && e.tag == form)
            })
        })
    }

    /// Finds the form each control with a `form` attribute names, and restyles those that changed and their forms.
    pub(crate) fn link_forms(&mut self) {
        let Some(form) = self.atoms.get("form") else { return };
        let mut links = Vec::new();
        for n in self.tree.descendants(self.tree.root()) {
            let Some(e) = self.tree.element(n).filter(|e| e.namespace == Namespace::Html) else {
                continue;
            };
            if let Some(name) = e.attr(form)
                && matches!(self.tag_name(n), Some("input" | "textarea" | "select" | "button"))
            {
                let named = self.element_by_id(&name.value);
                links.push((n, named.filter(|&f| self.tag_name(f) == Some("form"))));
            }
        }
        if self.tree.form_links() == links {
            return;
        }
        let all: Vec<NodeId> = (self.tree.form_links().iter().chain(&links)).map(|l| l.0).collect();
        let before: Vec<_> = all.iter().map(|&n| self.form_of(n)).collect();
        self.tree.set_form_links(links);
        for (n, before) in all.into_iter().zip(before) {
            let now = self.form_of(n);
            if now != before {
                for f in [before, now].into_iter().flatten() {
                    self.form_changed(f, true);
                }
                self.form_changed(n, true);
                self.queue_restyle(n, false);
            }
        }
        self.check_radios();
    }

    /// The controls of form `form`, in their order: those in it that name no other, and those anywhere that
    /// name it.
    pub(crate) fn controls_of(&self, form: NodeId) -> Vec<NodeId> {
        // Those that name it (`form="id"`) are anywhere.
        let named = self.tree.form_links().iter().any(|&(_, f)| f == Some(form));
        let around = if named { self.tree.root() } else { form };
        self.tree
            .descendants(around)
            .filter(|&n| matches!(self.tag_name(n), Some("input" | "textarea" | "select" | "button")))
            .filter(|&n| self.form_of(n) == Some(form))
            .collect()
    }

    /// Puts the controls of form `form` back to what the page says, as HTML's `reset()` does: a text field to its
    /// `value`, a checkbox to its `checked`, a select to its `selected`, and no files; none shows its validity
    /// (`:user-valid`, `:user-invalid`) until a user changes it again. A user activating its `type="reset"` button does
    /// this. Each control that changed is an [`EventKind::Edited`](crate::document::EventKind::Edited) of `user`'s in
    /// the event log. Fails when `form` isn't a `form`.
    ///
    /// ```
    /// use ruin::{Document, User};
    ///
    /// let page = r#"<form id="f"><input id="name" value="Ada"><input id="mail" type="checkbox" checked></form>"#;
    /// let mut doc = Document::from_html("form.html", page);
    /// let [form, name, mail] = ["f", "name", "mail"].map(|id| doc.element_by_id(id).unwrap());
    /// doc.set_value(name, "Grace");
    /// doc.set_checked(mail, false);
    /// assert!(doc.reset_form(User::FIRST, form).changed());
    /// assert_eq!((doc.value(name), doc.checked(mail)), (Some("Ada"), Some(true)));
    /// ```
    pub fn reset_form(&mut self, user: User, form: NodeId) -> Change {
        if self.tag_name(form) != Some("form") {
            return Change::Failed(self.why_not(form));
        }
        let mut any = false;
        for node in self.controls_of(form) {
            let changed = self.reset_field(node)
                || self.reset_control(node)
                || self.reset_select(node)
                || self.reset_color(node)
                || self.clear_files(node);
            self.set_state(node, ElementState::USER_INTERACTED, false);
            if changed {
                self.log_edit(user, node);
                any = true;
            }
        }
        Change::when(any)
    }

    /// Whether `node`, a form or a control, is filled in as it asks ([`Document::is_valid`]), showing `user` when it
    /// isn't, as HTML's `reportValidity()` does: every control in it that isn't matches `:user-invalid`, and the first
    /// takes the focus. [`Document::why_invalid`] says what to tell them.
    pub fn report_validity(&mut self, user: User, node: NodeId) -> bool {
        if self.is_valid(node) != Some(false) {
            return true;
        }
        let invalid: Vec<NodeId> = match self.tag_name(node) {
            Some("form") => (self.controls_of(node).into_iter())
                .filter(|&n| self.is_valid(n) == Some(false))
                .collect(),
            _ => vec![node],
        };
        for &n in &invalid {
            self.set_state(n, ElementState::USER_INTERACTED, true);
        }
        if let Some(&first) = invalid.iter().find(|&&n| self.is_focusable(n)) {
            self.focus(user, Some(first), FocusFrom::Keyboard);
            self.scroll_into_view(first);
        }
        false
    }

    /// Resets the form that button `node` is a `type="reset"` of. Returns whether it's one.
    pub(crate) fn reset_by(&mut self, user: User, node: NodeId) -> bool {
        if !self.is_form_button(node, ButtonKind::Reset) {
            return false;
        }
        if let Some(form) = self.form_of(node) {
            self.reset_form(user, form);
        }
        true
    }
}

#[cfg(test)]
mod tests;
