//! What can be said against an element or a component without running anything: on every screen, those that nobody has
//! opened yet too.

use std::collections::HashMap;

use ruin::Document;
use ruin::bind::{ComponentInfo, ComponentLibrary};

use super::markup::{Given, Kind, Needed, Signature, Site, Type};
use super::node::BUILT_IN;
use super::program::File;
use super::report::{Problems, at_site};

/// Says which elements are HTML components, and what's wrong with any of them, as a message with its place.
pub(super) fn all(
    sites: &mut [Site],
    signatures: &[Signature],
    files: &[File],
    components: &ComponentLibrary,
    doc: &Document,
) -> Result<(), Problems> {
    let mut interfaces = HashMap::new();
    for site in sites {
        if site.kind == Kind::Element && components.contains(&site.tag) {
            site.kind = Kind::Template;
        }
        let has = |prefix: &str| site.given.iter().any(|(n, _)| n.starts_with(prefix));
        let error = match site.kind {
            Kind::Component => of_component(site, signatures, files),
            Kind::Element if ruin::dom::markup::is_custom_element_name(&site.tag) && !doc.is_defined(&site.tag) => {
                Some(format!(
                    "unknown component `<{}>`: define it in the page or a linked component file",
                    site.tag
                ))
            }
            Kind::Element if has("bind:") => Some("only an HTML component accepts a two-way input".to_owned()),
            _ if site.given.iter().any(|(n, _)| &**n == "slot") => {
                Some("a slot assignment needs a fixed name".to_owned())
            }
            Kind::Element => None,
            Kind::Template => {
                if !interfaces.contains_key(&site.tag) {
                    let info = components.describe(doc, &site.tag).map_err(|errors| {
                        let mut all = Problems::default();
                        for e in errors {
                            all.append(&Problems::of_file("component", &site.file, e.to_string()));
                        }
                        all
                    })?;
                    interfaces.insert(site.tag.clone(), info);
                }
                of_template(site, &interfaces[&site.tag])
            }
        };
        if let Some(message) = error {
            let source = files.iter().find(|f| *f.name == *site.file).map_or("", |f| &f.text);
            return Err(at_site("component", site, source, message));
        }
    }
    Ok(())
}

/// A component that names its props, against what it's given. What's an expression is checked as it runs.
fn of_component(site: &Site, signatures: &[Signature], files: &[File]) -> Option<String> {
    let name = site.tag.rsplit("::").next().unwrap_or(&site.tag);
    if BUILT_IN.contains(&name) || files.iter().any(|f| f.compiled.renamed.iter().any(|n| n == name)) {
        return None;
    }
    let mut same = signatures.iter().filter(|s| s.function == name);
    let signature = same.next()?;
    // Two modules with a component of this name: it's not worked out here which is meant.
    if same.next().is_some() {
        return None;
    }
    for (name, given) in &site.given {
        if *given == Given::Spread || &**name == "key" {
            continue;
        }
        let Some(prop) = signature.props.iter().find(|p| *p.name == **name) else {
            if signature.rest {
                continue;
            }
            return Some(signature.unknown(name));
        };
        let what = match (given, &prop.of) {
            (_, Type::Any) | (Given::Code | Given::Spread, _) => continue,
            (Given::Text, Type::Text | Type::Element) | (Given::Bare, Type::Bool) => continue,
            (Given::Text, _) => "a text",
            (Given::Bare, _) => "`true`",
        };
        return Some(format!(
            "`{name}` of `<{}>` is {}, and not {what}",
            signature.function,
            prop.of.describe()
        ));
    }
    if site.given.iter().any(|(_, g)| *g == Given::Spread) {
        return None;
    }
    let is_given = |name: &str| name == "children" || site.given.iter().any(|(n, _)| &**n == name);
    let missing = signature
        .props
        .iter()
        .find(|p| p.needed == Needed::Yes && !is_given(&p.name))?;
    Some(format!("`<{}>` needs `{}`", signature.function, missing.name))
}

// Check every call site, even one on a screen the player hasn't visited.
// Filled slots and the types of actual values are still checked at build time.
fn of_template(site: &Site, info: &ComponentInfo) -> Option<String> {
    for name in site
        .fixed
        .iter()
        .map(|(n, _)| &**n)
        .chain(site.given.iter().map(|(n, _)| &**n))
    {
        if let Some(event) = name.strip_prefix("on:") {
            if !info.events.iter().any(|e| e == event) {
                return Some(format!(
                    "`<{}>` has no event `{event}`. {}",
                    site.tag,
                    available("events", &info.events)
                ));
            }
        } else if let Some(input) = name.strip_prefix("bind:") {
            if !info.editable.iter().any(|i| i == input) {
                return Some(format!(
                    "`{name}` needs an editable control in `<{}>`. {}",
                    site.tag,
                    available("editable inputs", &info.editable)
                ));
            }
        } else if !name.is_empty()
            && !["key", "ref"].contains(&name)
            && !ruin::dom::markup::is_known_attribute(name)
            && !info.inputs.iter().any(|i| i == name)
        {
            let hint = ruin::dom::diag::suggest(name, info.inputs.iter().map(String::as_str))
                .map_or_else(|| available("inputs", &info.inputs), |s| format!("Did you mean `{s}`?"));
            return Some(format!("unknown input `{name}` on `<{}>`. {hint}", site.tag));
        }
    }
    None
}

fn available(kind: &str, names: &[String]) -> String {
    if names.is_empty() {
        format!("This template has no {kind}.")
    } else {
        format!("Available {kind} include `{}`.", names.join("`, `"))
    }
}
