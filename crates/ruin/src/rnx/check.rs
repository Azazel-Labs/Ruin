//! What can be said against an element or a component without running anything: on every screen, those that nobody has
//! opened yet too.

use std::collections::HashMap;

use ruin::Document;
use ruin::bind::{ComponentInfo, ComponentLibrary};

use super::markup::{Found, Given, Kind, Needed, Signature, Site};
use super::node::BUILT_IN;
use super::program::File;
use super::report::{Problems, at_site, report};
use super::types::{self, Alias};

/// Finds the types that the files name, and looks at the defaults of the props that have them.
pub(super) fn types(found: &mut Found, files: &[File]) -> Result<(), Problems> {
    let of = |name: &str| files.iter().find(|f| f.name == *name).expect("its file is one of them");
    let from = |file: &str, name: &str| {
        let renamed = of(file).compiled.renamed.iter().find(|(_, here)| here == name);
        renamed.map_or(name, |(there, _)| there).to_owned()
    };
    types::resolve(found, from)
        .map_err(|(file, m)| report("component", &file, &of(&file).text, m.span, m.message, m.help))?;
    for signature in &found.signatures {
        for prop in &signature.props {
            let Some((default, span)) = &prop.default else { continue };
            if let Err(wrong) = prop.fit(&default.value(), &found.types) {
                let message = wrong.of_prop(&prop.name, &signature.function);
                let text = &of(&signature.file).text;
                return Err(report("component", &signature.file, text, span.clone(), message, None));
            }
        }
    }
    Ok(())
}

/// Says which elements are HTML components, and what's wrong with any of them, as messages with their places. `is_defined`
/// says whether an element with a `-` in its name is one of the page's or the app's, which an editor doesn't know.
pub(super) fn all(
    found: &mut Found,
    files: &[File],
    is_defined: impl Fn(&str) -> bool,
    library: Option<(&ComponentLibrary, &Document)>,
) -> Result<(), Problems> {
    let mut interfaces = HashMap::new();
    let mut wrong = Problems::default();
    for site in &mut found.sites {
        let source = files.iter().find(|f| *f.name == *site.file).map_or("", |f| &f.text);
        if site.kind == Kind::Element && library.is_some_and(|(l, _)| l.contains(&site.tag)) {
            site.kind = Kind::Template;
        }
        let has = |prefix: &str| site.given.iter().any(|(n, _)| n.starts_with(prefix));
        let error = match site.kind {
            Kind::Component => match of_component(site, &found.signatures, &found.types, files) {
                Ok(()) => None,
                Err((None, message)) => Some(message),
                Err((Some(i), message)) => {
                    let at = site.written[i].0.clone();
                    wrong.append(&report("component", &site.file, source, at, message, None));
                    None
                }
            },
            Kind::Element if ruin::dom::markup::is_custom_element_name(&site.tag) && !is_defined(&site.tag) => {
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
                let (components, doc) = library.expect("it's what said so");
                if !interfaces.contains_key(&site.tag) {
                    match components.describe(doc, &site.tag) {
                        Ok(info) => interfaces.insert(site.tag.clone(), Some(info)),
                        Err(errors) => {
                            let errors = errors.iter().map(|e| e.to_string());
                            errors.for_each(|e| wrong.append(&Problems::of_file("component", &site.file, e)));
                            interfaces.insert(site.tag.clone(), None)
                        }
                    };
                }
                let info = interfaces[&site.tag].as_ref();
                info.and_then(|info| of_template(site, info))
            }
        };
        if let Some(message) = error {
            wrong.append(&at_site("component", site, source, message));
        }
    }
    if wrong.is_empty() { Ok(()) } else { Err(wrong) }
}

/// A component that names its props, against what it's given: what's wrong, and with which of them. What's an
/// expression is checked as it runs.
fn of_component(
    site: &Site,
    signatures: &[Signature],
    types: &[Alias],
    files: &[File],
) -> Result<(), (Option<usize>, String)> {
    let name = site.tag.rsplit("::").next().unwrap_or(&site.tag);
    if BUILT_IN.contains(&name) {
        return of_built_in(site, name);
    }
    if files.iter().any(|f| f.compiled.renamed.iter().any(|(_, n)| n == name)) {
        return Ok(());
    }
    let mut same = signatures.iter().filter(|s| s.function == name);
    let Some(signature) = same.next() else { return Ok(()) };
    // Two modules with a component of this name: it's not worked out here which is meant.
    if same.next().is_some() {
        return Ok(());
    }
    for (i, (name, given)) in site.given.iter().enumerate() {
        if *given == Given::Spread || &**name == "key" {
            continue;
        }
        let Some(prop) = signature.props.iter().find(|p| *p.name == **name) else {
            if signature.rest {
                continue;
            }
            return Err((Some(i), signature.unknown(name)));
        };
        if let Some(literal) = &site.written[i].1
            && let Err(wrong) = prop.fit(&literal.value(), types)
        {
            return Err((Some(i), wrong.of_prop(name, &signature.function)));
        }
    }
    if site.given.iter().any(|(_, g)| *g == Given::Spread) {
        return Ok(());
    }
    let is_given = |name: &str| name == "children" || site.given.iter().any(|(n, _)| &**n == name);
    let mut needed = signature.props.iter().filter(|p| p.needed == Needed::Yes);
    match needed.find(|p| !is_given(&p.name)) {
        Some(missing) => Err((None, format!("`<{}>` needs `{}`", signature.function, missing.name))),
        None => Ok(()),
    }
}

/// The same of one that's ours.
fn of_built_in(site: &Site, name: &str) -> Result<(), (Option<usize>, String)> {
    let takes = match name {
        "Portal" => "to",
        "ErrorBoundary" => "fallback",
        "Fragment" => "key",
        _ => return Ok(()),
    };
    let is_known = |n: &str| n == takes || n == "key" || n == "children";
    for (i, (prop, given)) in site.given.iter().enumerate() {
        if *given != Given::Spread && !is_known(prop) {
            return Err((Some(i), format!("`<{name}>` has no `{prop}`: it takes `{takes}`")));
        }
    }
    let is_given = site.given.iter().any(|(n, g)| &**n == takes || *g == Given::Spread);
    if name == "ErrorBoundary" && !is_given {
        let message =
            "`<ErrorBoundary>` needs `fallback`, which is what it shows instead: `fallback={|e| <p>{e.message}</p>}`";
        return Err((None, message.into()));
    }
    Ok(())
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
