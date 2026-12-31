//! Constraint validation: whether a form control's value meets what its attributes ask, kept in its element's
//! states for `:valid`, `:invalid`, `:in-range`, `:out-of-range`, `:user-valid` and `:user-invalid` to read.
//!
//! The constraints checked are `required`; a text field's `type="email"` and `type="url"` and its `minlength`
//! (once a user edits it, as HTML has it); a number field's value being a number, and its `min`, `max` and
//! `step`. `pattern` isn't checked.

use crate::dom::{ElementState, Namespace, NodeId};
use crate::style::cascade::Feature;

use crate::document::Document;
use crate::document::focus::KeyOutcome;

impl Document {
    /// Whether a form control, or a form with all its controls, is filled in as it asks: false where `:invalid`
    /// matches, as HTML's `checkValidity()` answers. A control that's never validated (a disabled or read-only one,
    /// a plain button) is valid. `None` when `node` is neither a control nor a `form`. A select whose options were
    /// added or removed is judged again at the next update.
    ///
    /// Ruin has no form submission: a click activates an invalid form's button like any other. So ask here before
    /// sending what the form says:
    ///
    /// ```
    /// use ruin::Document;
    ///
    /// let page = r#"<form id="join"><input id="mail" type="email" required><button>Join</button></form>"#;
    /// let mut doc = Document::from_html("join.html", page);
    /// let [form, mail] = ["join", "mail"].map(|id| doc.element_by_id(id).unwrap());
    /// assert_eq!(doc.is_valid(form), Some(false));
    /// doc.set_value(mail, "ada@example.com");
    /// assert_eq!(doc.is_valid(form), Some(true));
    /// ```
    pub fn is_valid(&self, node: NodeId) -> Option<bool> {
        crate::style::selector::validity(&self.tree, node, &self.atoms)
    }

    /// Re-reads whether form control `node` (a text field, checkbox, radio button, slider or select) meets its
    /// constraints, and shows it in its states; a form with `:valid` or `:invalid` rules is restyled when it
    /// changes.
    pub(crate) fn check_validity(&mut self, node: NodeId) {
        let (invalid, out_of_range, indeterminate) = if let Some(i) = self.field_index(node) {
            let (invalid, out) = self.field_validity(i);
            (invalid, out, false)
        } else if let Some((invalid, indeterminate)) = self.control_validity(node) {
            (invalid, false, indeterminate)
        } else if let Some(invalid) = self.select_invalid(node) {
            (invalid, false, false)
        } else {
            return;
        };
        self.set_state(node, ElementState::OUT_OF_RANGE, out_of_range);
        self.set_state(node, ElementState::INDETERMINATE, indeterminate);
        if self.set_state(node, ElementState::INVALID, invalid).changed() {
            self.form_changed(node, false);
        }
    }

    /// Restyles the form `node` is in, when selectors test what's in forms (`:default`, `:valid`, `:invalid`):
    /// with all it holds when `deep` (what's in it, or which of its buttons is first, changed).
    pub(crate) fn form_changed(&mut self, node: NodeId, deep: bool) {
        if !self.index.as_ref().is_some_and(|i| i.reads_forms()) {
            return;
        }
        let Some(form) = std::iter::once(node)
            .filter(|&n| self.tag_name(n) == Some("form"))
            .chain(self.form_of(node))
            .next()
        else {
            return;
        };
        self.restyle_from(form, &[Feature::State]);
        if deep {
            self.queue_restyle(form, true);
        }
    }

    /// Restyles `parent` when a child was added or removed: for `:empty`, its form when selectors test what's
    /// in forms, and in a formula its children, a script being one by its place.
    pub(crate) fn children_changed(&mut self, parent: NodeId) {
        if self
            .tree
            .element(parent)
            .is_some_and(|e| e.namespace == Namespace::MathMl)
        {
            self.queue_restyle(parent, true);
        }
        self.emptiness_changed(parent);
        self.form_changed(parent, true);
    }

    /// Restyles `parent` when whether it's `:empty` may have changed and a selector tests that: a text area too,
    /// when it's its starting text's box.
    pub(crate) fn emptiness_changed(&mut self, parent: NodeId) {
        if !self.index.as_ref().is_some_and(|i| i.reads_children()) {
            return;
        }
        let area = (self.tag_name(parent) == Some("ruin-default"))
            .then(|| self.tree.node(parent).parent())
            .flatten();
        for n in std::iter::once(parent).chain(area) {
            if n != self.tree.root() && self.tree.element(n).is_some() {
                self.restyle_from(n, &[Feature::State]);
            }
        }
    }

    /// Takes in a change to an attribute that a control's validity, or its form's, reads.
    pub(crate) fn constraint_attr_changed(&mut self, node: NodeId, name: &str) {
        match name {
            // A radio button's group is by its name.
            "name" => self.check_radios(),
            "disabled" | "readonly" | "type" => self.form_changed(node, true),
            _ => {}
        }
        self.check_validity(node);
    }

    /// Marks what a user's input changed as theirs: a checkbox, radio button, slider or select shows its
    /// validity from then on (`:user-valid`, `:user-invalid`). A text field's shows once the focus leaves it.
    pub(crate) fn user_changed(&mut self, outcome: KeyOutcome) {
        if let KeyOutcome::Edited(n) = outcome
            && self.field_index(n).is_none()
        {
            self.set_state(n, ElementState::USER_INTERACTED, true);
        }
    }

    /// Whether text field `i`'s value breaks a constraint, and whether it's a number out of its range.
    fn field_validity(&self, i: usize) -> (bool, bool) {
        let f = &self.fields.list[i];
        let (node, value) = (f.node, f.value.as_str());
        if value.is_empty() {
            return (self.attr(node, "required").is_some(), false);
        }
        let short = f.by_user
            && self
                .attr(node, "minlength")
                .and_then(|m| m.trim().parse::<usize>().ok())
                .is_some_and(|m| value.encode_utf16().count() < m);
        if f.multiline {
            return (short, false);
        }
        let kind = self.attr(node, "type").map_or("", str::trim);
        let is = |t: &str| kind.eq_ignore_ascii_case(t);
        if is("number") {
            let num = |n: &str| self.attr(node, n).and_then(parse_number);
            let Some(v) = parse_number(value) else {
                return (true, false);
            };
            let (min, max) = (num("min"), num("max"));
            let out = min.is_some_and(|m| v < m) || max.is_some_and(|m| v > m);
            let step = match self.attr(node, "step").map(str::trim) {
                Some(s) if s.eq_ignore_ascii_case("any") => None,
                s => Some(s.and_then(parse_number).filter(|&s| s > 0.0).unwrap_or(1.0)),
            };
            let mismatch = step.is_some_and(|step| {
                let base = min.or_else(|| num("value")).unwrap_or(0.0);
                let n = (v - base) / step;
                (n - n.round()).abs() > 1e-9 * n.abs().max(1.0)
            });
            return (out || mismatch || short, out);
        }
        let bad = if is("email") {
            let multiple = self.attr(node, "multiple").is_some();
            !if multiple {
                value.split(',').all(|e| valid_email(e.trim_matches(ascii_space)))
            } else {
                valid_email(value)
            }
        } else if is("url") {
            !valid_url(value.trim_matches(ascii_space))
        } else {
            false
        };
        (bad || short, false)
    }
}

fn ascii_space(c: char) -> bool {
    c.is_ascii_whitespace()
}

/// A number as HTML's valid floating-point number writes it: `-`, digits, a `.` and digits, an exponent.
pub(crate) fn parse_number(s: &str) -> Option<f64> {
    let s = s.trim_matches(ascii_space);
    let b = s.as_bytes();
    let mut i = usize::from(b.first() == Some(&b'-'));
    let digits = |i: &mut usize| {
        let start = *i;
        while b.get(*i).is_some_and(u8::is_ascii_digit) {
            *i += 1;
        }
        *i > start
    };
    let whole = digits(&mut i);
    // A `.` needs digits after it.
    let fraction = b.get(i) == Some(&b'.') && {
        let mut j = i + 1;
        digits(&mut j) && {
            i = j;
            true
        }
    };
    if b.get(i) == Some(&b'.') {
        return None;
    }
    if !whole && !fraction {
        return None;
    }
    if matches!(b.get(i), Some(b'e' | b'E')) {
        i += 1;
        if matches!(b.get(i), Some(b'+' | b'-')) {
            i += 1;
        }
        if !digits(&mut i) {
            return None;
        }
    }
    (i == b.len())
        .then(|| s.parse::<f64>().ok())
        .flatten()
        .filter(|v| v.is_finite())
}

/// Whether `s` is an e-mail address as HTML's `type="email"` takes one: a local part of letters, digits and
/// ``.!#$%&'*+/=?^_`{|}~-``, an `@`, and a domain of labels of letters, digits and inner hyphens.
pub(crate) fn valid_email(s: &str) -> bool {
    let Some((local, domain)) = s.split_once('@') else {
        return false;
    };
    let local_ok = !local.is_empty()
        && local
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".!#$%&'*+/=?^_`{|}~-".contains(&b));
    let label = |l: &str| {
        let b = l.as_bytes();
        (1..=63).contains(&b.len())
            && b[0].is_ascii_alphanumeric()
            && b[b.len() - 1].is_ascii_alphanumeric()
            && b.iter().all(|&c| c.is_ascii_alphanumeric() || c == b'-')
    };
    local_ok && domain.split('.').all(label)
}

/// Whether `s` reads as an absolute URL: a scheme, `:`, and for the schemes of the web, a host after it. The
/// rest of the URL is taken as written.
pub(crate) fn valid_url(s: &str) -> bool {
    let Some((scheme, rest)) = s.split_once(':') else {
        return false;
    };
    let scheme_ok = scheme.starts_with(|c: char| c.is_ascii_alphabetic())
        && scheme.bytes().all(|b| b.is_ascii_alphanumeric() || b"+-.".contains(&b));
    if !scheme_ok || s.chars().any(|c| c.is_ascii_whitespace() && c != ' ') {
        return false;
    }
    let special = ["http", "https", "ws", "wss", "ftp"]
        .iter()
        .any(|w| scheme.eq_ignore_ascii_case(w));
    if !special {
        return true;
    }
    let rest = rest.trim_start_matches(['/', '\\']);
    let authority = rest.split(['/', '\\', '?', '#']).next().unwrap_or("");
    let host = authority.rsplit('@').next().unwrap_or("");
    let host = match host.rsplit_once(':') {
        Some((h, port)) if !h.starts_with('[') || h.ends_with(']') => {
            if !port.bytes().all(|b| b.is_ascii_digit()) {
                return false;
            }
            h
        }
        _ => host,
    };
    !host.is_empty() && !host.bytes().any(|b| b" <>^|%".contains(&b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_emails_and_urls_read_as_html_reads_them() {
        for (s, v) in [
            ("1", Some(1.0)),
            ("-2.5", Some(-2.5)),
            (".5", Some(0.5)),
            ("1e3", Some(1000.0)),
        ] {
            assert_eq!(parse_number(s), v, "{s}");
        }
        for s in ["", "+1", "1.", "e3", "1e", "inf", "NaN", "0x10", "1,5", "--1"] {
            assert_eq!(parse_number(s), None, "{s}");
        }
        for s in ["a@b", "first.last+tag@mail.example.com", "x@a-b.c"] {
            assert!(valid_email(s), "{s}");
        }
        for s in ["", "a", "@b.c", "a@", "a@-b.c", "a@b..c", "a b@c.d", "a@b_c.d"] {
            assert!(!valid_email(s), "{s}");
        }
        for s in [
            "https://example.com",
            "http://a:8080/x?y#z",
            "mailto:me",
            "file:///x",
            "HTTP://h",
        ] {
            assert!(valid_url(s), "{s}");
        }
        for s in [
            "",
            "example.com",
            "http://",
            "https://?q",
            "1http://x",
            "http://a b",
            "http://h:x",
        ] {
            assert!(!valid_url(s), "{s}");
        }
    }
}
