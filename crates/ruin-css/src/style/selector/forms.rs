//! The pseudo-classes that read what HTML says of an element as a link or a form control: `:any-link`,
//! `:required`, `:read-write`, `:default`, `:valid`, `:in-range` and their kin, `:empty` and `:defined`.
//!
//! What an element's attributes say is read here, as it's matched. What its value says (whether it breaks a
//! constraint, is out of its range, or a user changed it) is the document's to keep, in [`ElementState`]s.

use super::dates::DateKind;
use super::*;
use crate::dom::{Element, Namespace};

/// The names these tests read, interned once per document.
#[derive(Clone, Debug)]
pub struct FormAtoms {
    pub(crate) disabled: Atom,
    a: Atom,
    area: Atom,
    href: Atom,
    input: Atom,
    select: Atom,
    textarea: Atom,
    button: Atom,
    option: Atom,
    dialog: Atom,
    open: Atom,
    form: Atom,
    fieldset: Atom,
    legend: Atom,
    type_name: Atom,
    required: Atom,
    readonly: Atom,
    checked: Atom,
    selected: Atom,
    min: Atom,
    max: Atom,
    /// The box a text area keeps its starting text in, which is its content.
    ruin_default: Atom,
    /// The elements that are a view transition's pseudo-elements.
    pub(crate) views: [Atom; 6],
    /// The tags interned so far that are custom element names: `:defined` matches them once the app defines them.
    custom: Vec<Atom>,
}

impl FormAtoms {
    pub fn new(atoms: &mut Atoms) -> FormAtoms {
        let mut f = FormAtoms::with(|s| atoms.intern(s));
        f.custom = atoms
            .names()
            .filter(|n| crate::dom::markup::is_custom_element_name(n))
            .filter_map(|n| atoms.get(n))
            .collect();
        f
    }

    /// The names as they are in a table that's only read, for [`validity`]: one that isn't in it is an atom no
    /// element has. `:defined` can't be told with these.
    fn read(atoms: &Atoms) -> FormAtoms {
        let unused = atoms.unused();
        FormAtoms::with(|s| atoms.get(s).unwrap_or(unused))
    }

    fn with(mut get: impl FnMut(&str) -> Atom) -> FormAtoms {
        FormAtoms {
            disabled: get("disabled"),
            a: get("a"),
            area: get("area"),
            href: get("href"),
            input: get("input"),
            select: get("select"),
            textarea: get("textarea"),
            button: get("button"),
            option: get("option"),
            dialog: get("dialog"),
            open: get("open"),
            form: get("form"),
            fieldset: get("fieldset"),
            legend: get("legend"),
            type_name: get("type"),
            required: get("required"),
            readonly: get("readonly"),
            checked: get("checked"),
            selected: get("selected"),
            min: get("min"),
            max: get("max"),
            ruin_default: get("ruin-default"),
            views: std::array::from_fn(|i| {
                use crate::style::view_transition::{PARTS, PICTURE};
                get(PARTS.get(i).map_or(PICTURE, |p| p.1))
            }),
            custom: Vec::new(),
        }
    }
}

/// `:open`: a select showing its picker, or a dialog with its `open` attribute.
pub(super) fn open(n: &crate::dom::Node, e: &Element, fa: &FormAtoms) -> bool {
    n.state.contains(ElementState::OPEN) || (e.tag == fa.dialog && e.attr(fa.open).is_some())
}

/// What an `input` is, by its `type`, as far as these tests tell kinds apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Input {
    /// One the user types into: the text types, `number`, and any other HTML reads as text.
    Text,
    Number,
    /// `date`, `time` and their kin, whose value is a date's text.
    Date(DateKind),
    Check,
    Radio,
    Range,
    /// `submit` and `image`, which submit their form.
    Submit,
    /// `hidden`, `reset` and `button`, which are never validated.
    Barred,
    /// `color`, which takes no `readonly` or `required`, and `file`, which takes no `readonly`.
    Color,
    File,
}

fn kind(e: &Element, fa: &FormAtoms) -> Input {
    let Some(t) = e.attr(fa.type_name) else {
        return Input::Text;
    };
    let t = t.value.trim();
    let is = |n: &str| t.eq_ignore_ascii_case(n);
    if is("number") {
        Input::Number
    } else if is("checkbox") {
        Input::Check
    } else if is("radio") {
        Input::Radio
    } else if is("range") {
        Input::Range
    } else if is("submit") || is("image") {
        Input::Submit
    } else if is("hidden") || is("reset") || is("button") {
        Input::Barred
    } else if is("color") {
        Input::Color
    } else if is("file") {
        Input::File
    } else if let Some(date) = DateKind::of(t) {
        Input::Date(date)
    } else {
        Input::Text
    }
}

/// A form-associated element, as these tests tell them apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Control {
    Input(Input),
    Select,
    TextArea,
    /// A `button` that submits its form (with no `type`, or `type="submit"`), or that doesn't.
    Button {
        submits: bool,
    },
}

fn control(e: &Element, fa: &FormAtoms) -> Option<Control> {
    if e.namespace != Namespace::Html {
        return None;
    }
    Some(if e.tag == fa.input {
        Control::Input(kind(e, fa))
    } else if e.tag == fa.select {
        Control::Select
    } else if e.tag == fa.textarea {
        Control::TextArea
    } else if e.tag == fa.button {
        let t = e.attr(fa.type_name).map(|t| t.value.trim());
        let other = t.is_some_and(|t| t.eq_ignore_ascii_case("button") || t.eq_ignore_ascii_case("reset"));
        Control::Button { submits: !other }
    } else {
        return None;
    })
}

/// Whether `readonly` applies to it: a text field (or number) or a text area.
fn takes_readonly(c: Control) -> bool {
    matches!(
        c,
        Control::Input(Input::Text | Input::Number | Input::Date(_)) | Control::TextArea
    )
}

/// Whether `required` applies to it (`:required`, `:optional`).
fn takes_required(c: Control) -> bool {
    match c {
        Control::Input(k) => !matches!(k, Input::Range | Input::Submit | Input::Barred | Input::Color),
        Control::Select | Control::TextArea => true,
        Control::Button { .. } => false,
    }
}

/// Whether it's a candidate for constraint validation: a form control that isn't disabled, read-only where that
/// applies, or one that's never validated.
fn candidate(tree: &Tree, node: NodeId, e: &Element, fa: &FormAtoms) -> Option<Control> {
    let c = control(e, fa)?;
    let barred = is_disabled(tree, node, e, fa)
        || (takes_readonly(c) && e.attr(fa.readonly).is_some())
        || matches!(c, Control::Input(Input::Barred) | Control::Button { submits: false });
    (!barred).then_some(c)
}

/// Whether element `node`, `e`, is `:disabled`: it has `disabled`, or it's a form control in a `fieldset` that has,
/// but not in that one's first `legend`.
pub(super) fn is_disabled(tree: &Tree, node: NodeId, e: &Element, fa: &FormAtoms) -> bool {
    if e.attr(fa.disabled).is_some() {
        return true;
    }
    // Most pages have no `fieldset`, and nothing more to look at.
    if !tree.has_had(fa.fieldset) {
        return false;
    }
    if control(e, fa).is_none() && !(e.namespace == Namespace::Html && e.tag == fa.fieldset) {
        return false;
    }
    let mut inside = node;
    tree.ancestors(node).any(|p| {
        let child = std::mem::replace(&mut inside, p);
        let off = tree
            .element(p)
            .is_some_and(|e| e.tag == fa.fieldset && e.namespace == Namespace::Html && e.attr(fa.disabled).is_some());
        let legend = |n: &NodeId| tree.element(*n).is_some_and(|e| e.tag == fa.legend);
        off && tree.children(p).find(legend) != Some(child)
    })
}

/// Whether element `node` can't be used, as [`is_disabled`] tells it.
#[doc(hidden)]
pub fn disabled(tree: &Tree, node: NodeId, atoms: &Atoms) -> bool {
    let Some(e) = tree.element(node) else { return false };
    let Some(disabled) = atoms.get("disabled") else {
        return false;
    };
    if e.attr(disabled).is_some() {
        return true;
    }
    let Some(fieldset) = atoms.get("fieldset").filter(|&f| tree.has_had(f)) else {
        return false;
    };
    let off = |p| (tree.element(p)).is_some_and(|e| e.tag == fieldset && e.attr(disabled).is_some());
    tree.ancestors(node).any(off) && is_disabled(tree, node, e, &FormAtoms::read(atoms))
}

/// Whether `node` is a form whose controls, the candidates for validation among them, are all valid (`true`) or
/// one isn't (`false`); `None` when it isn't a form. Forms in it own their own controls.
fn form_valid(tree: &Tree, node: NodeId, e: &Element, fa: &FormAtoms) -> Option<bool> {
    if e.tag != fa.form || e.namespace != Namespace::Html {
        return None;
    }
    let mut invalid = false;
    walk_form(tree, node, fa, &mut |n, e| {
        invalid = candidate(tree, n, e, fa).is_some() && tree.node(n).state.contains(ElementState::INVALID);
        invalid
    });
    Some(!invalid)
}

/// Whether form control or form `node` meets its constraints, as HTML's `checkValidity()` answers: false where
/// `:invalid` matches. A control that's never validated (disabled, say) meets them. `None` for anything else.
#[doc(hidden)]
pub fn validity(tree: &Tree, node: NodeId, atoms: &Atoms) -> Option<bool> {
    let e = tree.element(node)?;
    let fa = &FormAtoms::read(atoms);
    if control(e, fa).is_none() {
        return form_valid(tree, node, e, fa);
    }
    Some(candidate(tree, node, e, fa).is_none() || !tree.node(node).state.contains(ElementState::INVALID))
}

/// The form `node` belongs to: the one its `form` attribute names, or without one the nearest it's in.
#[doc(hidden)]
pub fn form_owner(tree: &Tree, node: NodeId, form: Atom) -> Option<NodeId> {
    if let Some(&(_, named)) = tree.form_links().iter().find(|&&(n, _)| n == node) {
        return named;
    }
    tree.ancestors(node)
        .find(|&p| tree.element(p).is_some_and(|e| e.tag == form))
}

/// Calls `f` with each element of form `form`'s, in tree order, until it returns true: nested forms and what's in
/// them are their own. On a page where controls name their forms (`form="id"`), it's only the form's controls.
fn walk_form(tree: &Tree, form: NodeId, fa: &FormAtoms, f: &mut impl FnMut(NodeId, &Element) -> bool) {
    if !tree.form_links().is_empty() {
        for n in tree.descendants(tree.root()) {
            if let Some(e) = tree.element(n)
                && control(e, fa).is_some()
                && form_owner(tree, n, fa.form) == Some(form)
                && f(n, e)
            {
                return;
            }
        }
        return;
    }
    let mut next = tree.node(form).first_child();
    while let Some(n) = next {
        let node = tree.node(n);
        let mut down = node.first_child();
        if let Some(e) = node.element() {
            if f(n, e) {
                return;
            }
            if e.tag == fa.form {
                down = None;
            }
        }
        next = down.or_else(|| {
            let mut at = n;
            loop {
                if let Some(s) = tree.node(at).next_sibling() {
                    break Some(s);
                }
                at = tree.node(at).parent().filter(|&p| p != form)?;
            }
        });
    }
}

/// Whether `node` is its form's default button: the first in it, in tree order, that submits.
fn default_button(tree: &Tree, node: NodeId, fa: &FormAtoms) -> bool {
    let Some(form) = form_owner(tree, node, fa.form) else {
        return false;
    };
    let mut first = None;
    walk_form(tree, form, fa, &mut |n, e| {
        let submits = matches!(
            control(e, fa),
            Some(Control::Button { submits: true } | Control::Input(Input::Submit))
        );
        if submits {
            first = Some(n);
        }
        submits
    });
    first == Some(node)
}

/// Whether a number or date field has a `min` or a `max` it can read, so that it's in or out of a range; a slider always
/// has one.
fn limited(e: &Element, fa: &FormAtoms, k: Input) -> bool {
    let number = |a: Atom| {
        e.attr(a)
            .is_some_and(|v| v.value.trim().parse::<f64>().is_ok_and(f64::is_finite))
    };
    match k {
        Input::Range => true,
        Input::Number => number(fa.min) || number(fa.max),
        Input::Date(kind) => [fa.min, fa.max]
            .iter()
            .any(|&a| e.attr(a).is_some_and(|v| kind.number(v.value.trim()).is_some())),
        _ => false,
    }
}

/// Whether element `node` has no children but empty text: an `input` never has any, and a text area's are its
/// starting text.
fn empty(tree: &Tree, node: NodeId, e: &Element, fa: &FormAtoms) -> bool {
    if e.namespace == Namespace::Html && e.tag == fa.input {
        return true;
    }
    let mut parent = node;
    if e.tag == fa.textarea {
        match tree.node(node).first_child() {
            Some(d) if tree.element(d).is_some_and(|d| d.tag == fa.ruin_default) => parent = d,
            _ => {}
        }
    }
    tree.children(parent).all(|c| match &tree.node(c).kind {
        NodeKind::Element(_) => false,
        NodeKind::Text(t) => t.is_empty(),
        NodeKind::Document => true,
    })
}

/// Whether `p`, one of these pseudo-classes, matches element `node`, `e`; `None` for one of the others.
pub(super) fn matches(p: Pseudo, tree: &Tree, node: NodeId, e: &Element, fa: &FormAtoms) -> Option<bool> {
    let state = tree.node(node).state;
    let html = e.namespace == Namespace::Html;
    Some(match p {
        Pseudo::AnyLink => html && (e.tag == fa.a || e.tag == fa.area) && e.attr(fa.href).is_some(),
        Pseudo::Visited => false,
        Pseudo::Empty => empty(tree, node, e, fa),
        Pseudo::Defined => !html || !fa.custom.contains(&e.tag) || tree.is_defined(e.tag),
        Pseudo::Target => state.contains(ElementState::TARGET),
        Pseudo::Required | Pseudo::Optional => {
            let applies = control(e, fa).filter(|&c| takes_required(c));
            match (p, applies) {
                (Pseudo::Required, Some(_)) => e.attr(fa.required).is_some(),
                (Pseudo::Optional, Some(_)) => e.attr(fa.required).is_none(),
                _ => false,
            }
        }
        Pseudo::ReadWrite | Pseudo::ReadOnly => {
            let writable = control(e, fa)
                .is_some_and(|c| takes_readonly(c) && e.attr(fa.readonly).is_none() && !is_disabled(tree, node, e, fa));
            writable == (p == Pseudo::ReadWrite)
        }
        Pseudo::Default => match control(e, fa) {
            Some(Control::Input(Input::Check | Input::Radio)) => e.attr(fa.checked).is_some(),
            Some(Control::Button { submits: true } | Control::Input(Input::Submit)) => default_button(tree, node, fa),
            _ => html && e.tag == fa.option && e.attr(fa.selected).is_some(),
        },
        Pseudo::Unchecked => {
            let off = !state.contains(ElementState::CHECKED);
            match control(e, fa) {
                Some(Control::Input(Input::Check)) => off && !state.contains(ElementState::INDETERMINATE),
                Some(Control::Input(Input::Radio)) => off,
                _ => off && html && e.tag == fa.option,
            }
        }
        Pseudo::Indeterminate => {
            matches!(control(e, fa), Some(Control::Input(Input::Check | Input::Radio)))
                && state.contains(ElementState::INDETERMINATE)
        }
        Pseudo::Valid | Pseudo::Invalid => {
            let valid = match candidate(tree, node, e, fa) {
                Some(_) => Some(!state.contains(ElementState::INVALID)),
                None => form_valid(tree, node, e, fa),
            };
            valid == Some(p == Pseudo::Valid)
        }
        Pseudo::UserValid | Pseudo::UserInvalid => {
            let shown = candidate(tree, node, e, fa).is_some_and(|c| !matches!(c, Control::Button { .. }))
                && state.contains(ElementState::USER_INTERACTED);
            shown && state.contains(ElementState::INVALID) == (p == Pseudo::UserInvalid)
        }
        Pseudo::InRange | Pseudo::OutOfRange => match candidate(tree, node, e, fa) {
            Some(Control::Input(k)) if limited(e, fa, k) => {
                state.contains(ElementState::OUT_OF_RANGE) == (p == Pseudo::OutOfRange)
            }
            _ => false,
        },
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
