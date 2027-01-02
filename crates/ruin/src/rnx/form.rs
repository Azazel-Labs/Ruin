//! What the controls of a form have, as handlers get it.

use ruin::{Document, NodeId};
use rune::Value;
use rune::runtime::Object;

use super::events::{Fields, text};
use super::value::value;

/// What a control has: whether a checkbox is ticked, a slider's number, and a field's text.
pub(super) fn values(doc: &Document, node: NodeId) -> Fields {
    match doc.checked(node) {
        Some(on) => vec![("value", said(doc, node)), ("checked", value(on))],
        None => vec![("value", said(doc, node))],
    }
}

fn is(doc: &Document, node: NodeId, kind: &str) -> bool {
    doc.attr(node, "type")
        .is_some_and(|t| t.trim().eq_ignore_ascii_case(kind))
}

/// Its value: a number for one that's for numbers, and a list for a `<select multiple>`.
fn said(doc: &Document, node: NodeId) -> Value {
    if doc.tag_name(node) == Some("select") && doc.attr(node, "multiple").is_some() {
        let chosen = doc.selected_options(node).iter().map(|&o| text(&option(doc, o)));
        return list(chosen);
    }
    let said = doc.value(node).unwrap_or_default();
    match said.parse::<f64>() {
        Ok(number) if is(doc, node, "range") || is(doc, node, "number") => value(number),
        _ => text(said),
    }
}

/// An option's value, which is its text without one.
fn option(doc: &Document, node: NodeId) -> String {
    match doc.attr(node, "value") {
        Some(v) => v.to_owned(),
        None => doc.text_content(node).split_whitespace().collect::<Vec<_>>().join(" "),
    }
}

fn list(values: impl Iterator<Item = Value>) -> Value {
    let mut list = rune::runtime::Vec::new();
    for v in values {
        list.push(v).expect("there's memory for a value");
    }
    value(list)
}

/// One control of a form, with the name it has there.
struct Named {
    name: String,
    node: NodeId,
    kind: Kind,
}

#[derive(PartialEq)]
enum Kind {
    Ticked,
    Chosen,
    Written,
}

/// What's in `form`, by the names of its controls, and what sent it: an `e.data` of a handler.
pub(super) fn data(doc: &Document, form: NodeId, sent_by: Option<NodeId>) -> Value {
    let named = doc.tree().descendants(form).filter_map(|node| {
        let kind = match doc.tag_name(node)? {
            "input" if is(doc, node, "checkbox") => Kind::Ticked,
            "input" if is(doc, node, "radio") => Kind::Chosen,
            "input" | "select" | "textarea" => Kind::Written,
            _ if Some(node) == sent_by => Kind::Written,
            _ => return None,
        };
        let name = doc.attr(node, "name").filter(|n| !n.is_empty())?.to_owned();
        doc.attr(node, "disabled")
            .is_none()
            .then_some(Named { name, node, kind })
    });
    let mut left: Vec<Named> = named.collect();
    let mut all = Object::new();
    while !left.is_empty() {
        let name = left[0].name.clone();
        let (same, others) = left.into_iter().partition(|n| n.name == name);
        left = others;
        let key = name.as_str().try_into().expect("there's memory for a name");
        all.insert(key, together(doc, same))
            .expect("there's memory for a control");
    }
    value(all)
}

/// What the controls of one name have.
fn together(doc: &Document, same: Vec<Named>) -> Value {
    let is_on = |n: &Named| doc.checked(n.node) == Some(true);
    let what = |n: &Named| match doc.tag_name(n.node) {
        Some("button") => text(doc.attr(n.node, "value").unwrap_or_default()),
        _ => said(doc, n.node),
    };
    match &same[..] {
        [one] if one.kind == Kind::Ticked => value(is_on(one)),
        [one] if one.kind == Kind::Written => what(one),
        all if all.iter().all(|n| n.kind == Kind::Chosen) => {
            all.iter().find(|n| is_on(n)).map_or_else(|| value(()), what)
        }
        all => list(all.iter().filter(|n| n.kind == Kind::Written || is_on(n)).map(what)),
    }
}
