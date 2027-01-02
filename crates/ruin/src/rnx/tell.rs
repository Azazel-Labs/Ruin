//! Tells Ruin the page that the components made. Nothing of Rune's runs here, so it can't fail halfway for a mistake in a
//! file.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use ruin::bind::{ComponentLibrary, Data};
use ruin::reconcile::{Element, Reconciler};
use ruin::{Document, EditError, NodeId, Severity};

use super::markup::{Kind, Site};
use super::node::{Node, is_input};
use super::page::{self, Attached, Refers};
use super::tree::{Portal, Shown, Target};

/// What the page has of ours once it's told.
#[derive(Default)]
pub(super) struct Told<'a> {
    /// The elements that have handlers.
    pub nodes: HashMap<NodeId, Rc<Node>>,
    pub autofocused: HashSet<NodeId>,
    /// The elements that have a `ref`, in the page's order.
    pub refs: Vec<Attached>,
    /// Those that hear it when they scroll, or have another size.
    pub measured: Vec<NodeId>,
    /// What's wrong with HTML components, and with which.
    pub wrong: Vec<Wrong>,
    /// The elements at the top of a `<Portal>`, with the one that this is written in.
    pub around: HashMap<NodeId, NodeId>,
    /// The portals still to tell, with the elements that they're written in.
    portals: Vec<(&'a Portal, NodeId)>,
    /// Where the one that's being told goes.
    top: Option<NodeId>,
    warned: HashSet<(Rc<str>, u32, u32, String)>,
}

pub(super) struct Wrong {
    pub site: Arc<Site>,
    pub severity: Severity,
    pub code: &'static str,
    pub message: String,
}

impl<'a> Told<'a> {
    /// Also writes what's between an HTML component's tags into its slots, each with a reconciler of its own. `inside` is the
    /// element that the children are written in.
    pub fn tell_all(
        &mut self,
        doc: &mut Document,
        ui: &mut Reconciler,
        components: &mut ComponentLibrary,
        inside: NodeId,
        children: impl IntoIterator<Item = &'a Shown>,
    ) -> Result<(), EditError> {
        for child in children {
            let (id, node, children, styled_by) = match child {
                Shown::Text(text) => {
                    ui.text(doc, text)?;
                    continue;
                }
                Shown::Portal(portal) => {
                    self.portals.push((portal, inside));
                    continue;
                }
                Shown::Element {
                    id,
                    node,
                    children,
                    styled_by,
                } => (*id, node, children, styled_by),
            };
            let site = &node.site;
            let attrs: Vec<_> = node.attrs().collect();
            let styled_by: Vec<&str> = styled_by.iter().map(|c| &**c).collect();
            let element = Element::new(&site.tag)
                .attrs(&attrs)
                .styled_by(&styled_by)
                .at(&site.file, site.line, site.column)
                .within(&site.function)
                .key(id);
            let id = ui.open(doc, &element)?;
            if self.top.is_some() && doc.tree().get(id).and_then(|n| n.parent()) == self.top {
                self.around.insert(id, inside);
            }
            if site.kind == Kind::Template {
                self.template(doc, components, id, node, children);
            } else {
                self.tell_all(doc, ui, components, id, children)?;
            }
            ui.close(doc);
            self.sync(doc, id, node);
        }
        Ok(())
    }

    /// The rest: what's in a portal goes where that says, with a reconciler of its own, which `known` has from the last time.
    pub fn tell_portals(
        &mut self,
        doc: &mut Document,
        known: &mut HashMap<u32, Reconciler>,
        components: &mut ComponentLibrary,
    ) {
        let mut before = std::mem::take(known);
        loop {
            let mut left = vec![];
            let count = self.portals.len();
            for (portal, inside) in std::mem::take(&mut self.portals) {
                let Some(target) = self.target(doc, &portal.to) else {
                    left.push((portal, inside));
                    continue;
                };
                let same = before.remove(&portal.id);
                let same = same.and_then(|mut ui| {
                    if ui.root() == target {
                        return Some(ui);
                    }
                    ui.clear(doc);
                    None
                });
                let mut ui = same.unwrap_or_else(|| Reconciler::at_end(target));
                self.top = Some(target);
                let told = ui.begin(doc).and_then(|()| {
                    let told = self.tell_all(doc, &mut ui, components, inside, &portal.inside);
                    ui.end(doc);
                    told
                });
                if let Err(e) = told {
                    self.wrong(&portal.site, e.to_string());
                }
                self.top = None;
                known.insert(portal.id, ui);
            }
            // One may go in an element that's in another.
            let is_done = left.len() == count;
            self.portals.splice(0..0, left);
            if is_done {
                break;
            }
        }
        for (portal, _) in std::mem::take(&mut self.portals) {
            let message = match &portal.to {
                Target::Nowhere => continue,
                Target::Body => "the page has no `<body>` for this `<Portal>`".to_owned(),
                Target::Id(id) => format!("no element of the page has the id `{id}`, for this `<Portal>` to go in"),
                Target::Ref(_) | Target::Node(_) => {
                    "the element that this `<Portal>` goes in isn't in the page".to_owned()
                }
            };
            self.wrong(&portal.site, message);
        }
        before.values_mut().for_each(|ui| ui.clear(doc));
    }

    fn target(&self, doc: &Document, to: &Target) -> Option<NodeId> {
        let node = match to {
            Target::Nowhere => None,
            Target::Body => doc.body(),
            Target::Id(id) => doc.element_by_id(id),
            Target::Node(node) => Some(*node),
            Target::Ref(r) => {
                // What's told just now is in its refs only once the page is done.
                let now = self
                    .refs
                    .iter()
                    .find(|a| matches!(&a.refers, Refers::To(other) if other.is_same(r)));
                now.map(|a| a.node).or_else(|| page::element(&r.get()))
            }
        };
        node.filter(|&n| doc.tree().get(n).is_some())
    }

    fn sync(&mut self, doc: &mut Document, id: NodeId, node: &Rc<Node>) {
        if node.attr("autofocus").is_some() {
            self.autofocused.insert(id);
        }
        // A field shows what the app says, and not what was typed or ticked since.
        if let Some(value) = node.attr("value")
            && doc.value(id).is_some_and(|v| v != value)
        {
            doc.set_value(id, value);
        }
        if node.site.given.iter().any(|(n, _)| &**n == "checked") {
            doc.set_checked(id, node.attr("checked").is_some());
        }
        if let Some(refers) = &node.refers {
            self.refs.push(Attached {
                site: node.site.clone(),
                node: id,
                refers: refers.clone(),
                end: None,
            });
        }
        if node
            .handlers
            .iter()
            .any(|(n, _)| matches!(&**n, "onscroll" | "onresize"))
        {
            self.measured.push(id);
        }
        if !node.handlers.is_empty() {
            self.nodes.insert(id, node.clone());
        }
    }

    fn template(
        &mut self,
        doc: &mut Document,
        library: &mut ComponentLibrary,
        host: NodeId,
        node: &Node,
        children: &'a [Shown],
    ) {
        let site = &node.site;
        let fixed = site
            .fixed
            .iter()
            .filter(|(n, _)| is_input(n))
            .map(|(n, v)| (&**n, Data::from(&**v)));
        let given = node.inputs.iter().map(|(n, v)| (&**n, v.clone()));
        let inputs: Vec<_> = fixed.chain(given).collect();
        let mut slots = vec![];
        for child in children {
            if let Shown::Portal(portal) = child {
                self.portals.push((portal, host));
                continue;
            }
            let name = child.slot();
            if !slots.contains(&name) {
                slots.push(name);
            }
        }
        let result = library.show_with(doc, host, &inputs, &slots, |library, doc, name, out| {
            let those = children
                .iter()
                .filter(|c| !matches!(c, Shown::Portal(_)) && c.slot() == name);
            self.tell_all(doc, out, library, host, those)
        });
        if let Err(errors) = result {
            for error in errors {
                self.wrong(site, error.to_string());
            }
            return;
        }
        // Rows from the same call site can each lack different fields.
        let mut warn = |kind: &str, name: &str, help: String| {
            let at = (Rc::from(&*site.file), site.line, site.column, name.to_owned());
            if self.warned.insert(at) {
                let message = format!(
                    "missing required {kind} `{name}` on `<{}>`. {help} or add a default with `??`.",
                    site.tag
                );
                self.wrong.push(Wrong {
                    site: site.clone(),
                    severity: Severity::Warning,
                    code: match kind {
                        "input" => "missing-component-input",
                        _ => "missing-component-field",
                    },
                    message,
                });
            }
        };
        for name in library.missing_inputs(host) {
            warn("input", name, format!("Pass `{name}={{…}}`"));
        }
        for path in library.missing_fields(host) {
            warn("field", &path, format!("Supply `{path}`"));
        }
        for name in site.given.iter().filter_map(|(n, _)| n.strip_prefix("bind:")) {
            if !library.editable(host, name) {
                let message = format!("`bind:{name}` needs an editable control in `<{}>`", site.tag);
                self.wrong(site, message);
            }
        }
    }

    fn wrong(&mut self, site: &Arc<Site>, message: String) {
        self.wrong.push(Wrong {
            site: site.clone(),
            severity: Severity::Error,
            code: "component",
            message,
        });
    }
}

impl Shown {
    fn slot(&self) -> &str {
        match self {
            Shown::Text(_) | Shown::Portal(_) => "",
            Shown::Element { node, .. } => node.attr("slot").unwrap_or(""),
        }
    }
}
