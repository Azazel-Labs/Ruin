//! Constraint validation: whether a form control's value meets what its attributes ask, kept in its element's
//! states for `:valid`, `:invalid`, `:in-range`, `:out-of-range`, `:user-valid` and `:user-invalid` to read.
//!
//! The constraints checked are `required`; a text field's `type="email"` and `type="url"`, its `pattern` and its
//! `minlength` (once a user edits it, as HTML has it); a number or date field's value being one, and its `min`, `max`
//! and `step`; and what the app says of any of them ([`Document::set_custom_validity`]).

use crate::Change;
use crate::dom::{ElementState, Namespace, NodeId};
use crate::style::cascade::Feature;
use crate::style::selector::dates::DateKind;

use crate::document::Document;
use crate::document::field::pattern::Pattern;
use crate::document::focus::KeyOutcome;

/// What's wrong with a form control's value: see [`Document::why_invalid`]. The names are those of HTML's
/// `ValidityState`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Invalid {
    /// It's `required`, and empty, unchecked or not chosen.
    ValueMissing,
    /// It isn't a number, or a date or time as `type` has them.
    BadInput,
    /// It isn't an e-mail address, or a URL.
    TypeMismatch,
    /// It doesn't match its `pattern`.
    PatternMismatch,
    /// It's shorter than its `minlength`.
    TooShort,
    /// It's under its `min`.
    RangeUnderflow,
    /// It's over its `max`.
    RangeOverflow,
    /// It isn't one of its `step`s.
    StepMismatch,
    /// The app says so: [`Document::set_custom_validity`].
    Custom,
}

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

    /// What's wrong with form control `node`'s value, for the app to say in its own words; `None` when nothing is, or
    /// it isn't a control that's validated. When several things are, this is the first of them as [`Invalid`] lists
    /// them.
    ///
    /// ```
    /// use ruin::{Document, Invalid};
    ///
    /// let mut doc = Document::from_html("code.html", r#"<input id="code" pattern="[A-Z]{3}-\d+" required>"#);
    /// let code = doc.element_by_id("code").unwrap();
    /// assert_eq!(doc.why_invalid(code), Some(Invalid::ValueMissing));
    /// doc.set_value(code, "abc");
    /// assert_eq!(doc.why_invalid(code), Some(Invalid::PatternMismatch));
    /// doc.set_value(code, "ABC-42");
    /// assert_eq!(doc.why_invalid(code), None);
    /// doc.set_custom_validity(code, "That code was used already");
    /// assert_eq!(doc.why_invalid(code), Some(Invalid::Custom));
    /// ```
    pub fn why_invalid(&self, node: NodeId) -> Option<Invalid> {
        if self.is_valid(node) != Some(false) || self.tag_name(node) == Some("form") {
            return None;
        }
        self.broken(node).or(Some(Invalid::Custom))
    }

    /// Says that form control `node` is invalid, whatever its value, with `message` to tell why
    /// ([`Document::custom_validity`]); an empty one takes that back. For what the page's attributes can't ask: a name
    /// that's taken, or a second password that isn't the first. Fails when `node` is no form control.
    pub fn set_custom_validity(&mut self, node: NodeId, message: &str) -> Change {
        let custom = &mut self.fields.custom;
        let at = custom.iter().position(|(n, _)| *n == node);
        match at {
            Some(i) if custom[i].1 == message => return Change::Unchanged,
            Some(i) if message.is_empty() => {
                custom.swap_remove(i);
            }
            Some(i) => custom[i].1 = message.to_string(),
            None if self.tag_name(node) == Some("form") || self.is_valid(node).is_none() => {
                return Change::Failed(self.why_not(node));
            }
            None if message.is_empty() => return Change::Unchanged,
            None => self.fields.custom.push((node, message.to_string())),
        }
        self.check_validity(node);
        Change::Changed
    }

    /// What the app last said is wrong with form control `node` ([`Document::set_custom_validity`]); empty when it
    /// said nothing.
    pub fn custom_validity(&self, node: NodeId) -> &str {
        (self.fields.custom.iter())
            .find(|(n, _)| *n == node)
            .map_or("", |(_, m)| m.as_str())
    }

    /// What's wrong with control `node`'s value by its attributes.
    fn broken(&self, node: NodeId) -> Option<Invalid> {
        if let Some(i) = self.field_index(node) {
            return self.field_validity(i);
        }
        let missing = (self.control_validity(node).map(|(missing, _)| missing))
            .or_else(|| self.select_invalid(node))
            .or_else(|| self.input_button_missing(node))?;
        missing.then_some(Invalid::ValueMissing)
    }

    /// Re-reads whether form control `node` (a text field, checkbox, radio button, slider or select) meets its
    /// constraints, and shows it in its states; a form with `:valid` or `:invalid` rules is restyled when it
    /// changes.
    pub(crate) fn check_validity(&mut self, node: NodeId) {
        if let Some(i) = self.field_index(node) {
            self.read_pattern(i);
        }
        let known = self.tag_name(node) == Some("button")
            || self.field_index(node).is_some()
            || self.control_kind(node).is_some()
            || self.select_shape(node).is_some()
            || self.input_button_kind(node).is_some();
        if !known {
            return;
        }
        let broken = self.broken(node);
        let invalid = broken.is_some() || !self.custom_validity(node).is_empty();
        let out_of_range = matches!(broken, Some(Invalid::RangeUnderflow | Invalid::RangeOverflow));
        let indeterminate = self.control_validity(node).is_some_and(|(_, between)| between);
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
            // Its controls elsewhere: which button is its first may have changed.
            for i in 0..self.tree.form_links().len() {
                let (n, f) = self.tree.form_links()[i];
                if f == Some(form) {
                    self.queue_restyle(n, false);
                }
            }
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
            "pattern" => {
                if let Some(i) = self.field_index(node) {
                    self.fields.list[i].pattern = None;
                }
            }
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

    /// Reads field `i`'s `pattern`, when it has one that isn't read yet.
    fn read_pattern(&mut self, i: usize) {
        let f = &self.fields.list[i];
        if f.pattern.is_some() || f.multiline {
            return;
        }
        let Some(source) = self.attr(f.node, "pattern") else {
            return;
        };
        // One that can't be read checks nothing, and is a diagnostic where the page has it.
        let read = Pattern::new(source).ok();
        self.fields.list[i].pattern = Some(read);
    }

    /// What's wrong with text field `i`'s value.
    fn field_validity(&self, i: usize) -> Option<Invalid> {
        let f = &self.fields.list[i];
        let (node, value) = (f.node, f.value.as_str());
        if value.is_empty() {
            return self.attr(node, "required").map(|_| Invalid::ValueMissing);
        }
        let short = f.by_user
            && self
                .attr(node, "minlength")
                .and_then(|m| m.trim().parse::<usize>().ok())
                .is_some_and(|m| value.encode_utf16().count() < m);
        let short = short.then_some(Invalid::TooShort);
        if f.multiline {
            return short;
        }
        let kind = self.attr(node, "type").map_or("", str::trim);
        let is = |t: &str| kind.eq_ignore_ascii_case(t);
        if is("number") {
            return self
                .number_validity(node, value, parse_number, (1.0, 1.0), 0.0)
                .or(short);
        }
        if let Some(date) = DateKind::of(kind) {
            return self.date_problem(node, date, value);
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
        // Of an e-mail field with `multiple`, each address.
        let fits = |p: &Pattern| match is("email") && self.attr(node, "multiple").is_some() {
            true => value.split(',').all(|e| p.matches(e.trim_matches(ascii_space))),
            false => p.matches(value),
        };
        if bad {
            Some(Invalid::TypeMismatch)
        } else if f.pattern.as_ref().and_then(Option::as_ref).is_some_and(|p| !fits(p)) {
            Some(Invalid::PatternMismatch)
        } else {
            short
        }
    }

    /// What's wrong with `value` for `node`, an input of `kind`.
    pub(crate) fn date_problem(&self, node: NodeId, kind: DateKind, value: &str) -> Option<Invalid> {
        self.number_validity(node, value, |v| kind.number(v), kind.step(), kind.base())
    }

    /// What's wrong with `value`, of a field `node` that takes a number `read` reads: being one, and its `min`, `max`
    /// and `step`, whose default and unit `step` has, counted from `base` when the page doesn't say from where.
    fn number_validity(
        &self,
        node: NodeId,
        value: &str,
        read: impl Fn(&str) -> Option<f64>,
        step: (f64, f64),
        base: f64,
    ) -> Option<Invalid> {
        let num = |n: &str| self.attr(node, n).and_then(|v| read(v.trim_matches(ascii_space)));
        let Some(v) = read(value) else {
            return Some(Invalid::BadInput);
        };
        let (min, max) = (num("min"), num("max"));
        let (under, over) = (min.is_some_and(|m| v < m), max.is_some_and(|m| v > m));
        // From ten at night to six in the morning: a time's range goes around midnight.
        let around = matches!((min, max), (Some(a), Some(b)) if a > b)
            && self.attr(node, "type").and_then(DateKind::of) == Some(DateKind::Time);
        if under && (!around || over) {
            return Some(Invalid::RangeUnderflow);
        }
        if over && !around {
            return Some(Invalid::RangeOverflow);
        }
        let step = match self.attr(node, "step").map(str::trim) {
            Some(s) if s.eq_ignore_ascii_case("any") => return None,
            s => s
                .and_then(parse_number)
                .filter(|&s| s > 0.0)
                .map_or(step.0, |s| s * step.1),
        };
        let n = (v - min.or_else(|| num("value")).unwrap_or(base)) / step;
        ((n - n.round()).abs() > 1e-9 * n.abs().max(1.0)).then_some(Invalid::StepMismatch)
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
