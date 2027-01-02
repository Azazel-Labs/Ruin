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
use super::page::Attached;
use super::tree::Shown;

/// What the page has of ours once it's told.
#[derive(Default)]
pub(super) struct Told {
    /// The elements that have handlers.
    pub nodes: HashMap<NodeId, Rc<Node>>,
    pub autofocused: HashSet<NodeId>,
    /// The elements that have a `ref`, in the page's order.
    pub refs: Vec<Attached>,
    /// Those that hear it when they scroll, or have another size.
    pub measured: Vec<NodeId>,
    /// What's wrong with HTML components, and with which.
    pub wrong: Vec<Wrong>,
    warned: HashSet<(Rc<str>, u32, u32, String)>,
}

pub(super) struct Wrong {
    pub site: Arc<Site>,
    pub severity: Severity,
    pub code: &'static str,
    pub message: String,
}

impl Told {
    /// Also writes what's between an HTML component's tags into its slots, each with a reconciler of its own.
    pub fn tell_all<'a>(
        &mut self,
        doc: &mut Document,
        ui: &mut Reconciler,
        components: &mut ComponentLibrary,
        children: impl IntoIterator<Item = &'a Shown>,
    ) -> Result<(), EditError> {
        for child in children {
            let (id, node, children, styled_by) = match child {
                Shown::Text(text) => {
                    ui.text(doc, text)?;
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
            if site.kind == Kind::Template {
                self.template(doc, components, id, node, children);
            } else {
                self.tell_all(doc, ui, components, children)?;
            }
            ui.close(doc);
            self.sync(doc, id, node);
        }
        Ok(())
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
        children: &[Shown],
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
            let name = child.slot();
            if !slots.contains(&name) {
                slots.push(name);
            }
        }
        let result = library.show_with(doc, host, &inputs, &slots, |library, doc, name, out| {
            self.tell_all(doc, out, library, children.iter().filter(|child| child.slot() == name))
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
            Shown::Text(_) => "",
            Shown::Element { node, .. } => node.attr("slot").unwrap_or(""),
        }
    }
}
