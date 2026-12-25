//! A lazy, explicitly refreshable view of the base cascade, shared by all inspector hosts.
use crate::document::inspect::PseudoElement;
use crate::document::{CascadeReport, CascadeStatus, DeclarationSite, Document, NodeId, Origin, PropertyTrace};
use crate::widgets::{Ui, Var, ui};
use std::fmt::Write as _;

mod inheritance;
use inheritance::Link;

#[derive(Clone, Debug, PartialEq)]
struct Request {
    node: Option<NodeId>,
    ancestors: bool,
    defaults: bool,
    refresh: u64,
    property: String,
}

#[derive(Debug)]
pub(crate) struct CascadeView {
    open: Var<bool>,
    ancestors: Var<bool>,
    defaults: Var<bool>,
    refresh: Var<u64>,
    selected: Var<Option<NodeId>>,
    text: Var<String>,
    property: Var<String>,
    links: Var<Vec<Link>>,
    last: Option<Request>,
}

impl CascadeView {
    pub(crate) fn mount(
        ui: &mut Ui,
        panel: &mut Document,
        root: NodeId,
        selected: Var<Option<NodeId>>,
        open: Var<bool>,
    ) -> Self {
        let ancestors = ui.var(false);
        let defaults = ui.var(false);
        let refresh = ui.var(0u64);
        let text = ui.var(String::new());
        let property = ui.var(String::new());
        let links = ui.var(Vec::<Link>::new());
        ui! { ui, panel, root; [ancestors, defaults, refresh, text, property, links, selected]
            div.rf-cascade {
                text("Base styles; animations and transitions are separate. Enter a longhand to follow its inheritance.")
                field("Property (blank for all)", property)
                div.rf-bar {
                    button("Refresh cascade") => refresh.update(|r| *r = r.wrapping_add(1))
                    button.rf-control.ru-button { text("{}", if ancestors.get() { "Hide ancestors" } else { "Show ancestors" }) }
                        => ancestors.update(|v| *v = !*v)
                    button.rf-control.ru-button { text("{}", if defaults.get() { "Hide defaults" } else { "Show defaults" }) }
                        => defaults.update(|v| *v = !*v)
                }
                div.rf-inheritance {
                    for link in links by link.node {
                        button.rf-control.ru-button { text("{}", link.get().label) }
                            => selected.set(Some(link.get().node))
                    }
                }
                pre.rf-props.rf-cascade-list { text("{}", text.get()) }
            }
        }
        Self {
            open,
            ancestors,
            defaults,
            refresh,
            selected,
            text,
            property,
            links,
            last: None,
        }
    }

    pub(crate) fn sync(&mut self, page: &Document, changed: bool) -> bool {
        if !self.open.peek() {
            self.last = None;
            return false;
        }
        let request = Request {
            node: self.selected.peek(),
            ancestors: self.ancestors.peek(),
            defaults: self.defaults.peek(),
            refresh: self.refresh.peek(),
            property: self.property.peek(),
        };
        if !changed && self.last.as_ref() == Some(&request) {
            return false;
        }
        self.links.set(Vec::new());
        let text = match (request.node, page.current()) {
            (None, _) => "Select an element to inspect its cascade.".to_owned(),
            (_, None) => "Update the page first to establish its viewport.".to_owned(),
            (Some(node), Some(frame)) => page
                .inspect_cascade(node, frame.viewport)
                .map(|report| {
                    let trace = report.property(&request.property);
                    if let Some(trace) = &trace {
                        self.links.set(inheritance::links(page, trace));
                    }
                    describe(page, &report, &request, trace.as_ref())
                })
                .unwrap_or_else(|| "The selected element no longer has a base style.".to_owned()),
        };
        self.text.set(text);
        self.last = Some(request);
        true
    }
}

fn describe(page: &Document, report: &CascadeReport, request: &Request, trace: Option<&PropertyTrace>) -> String {
    if !request.property.trim().is_empty() && trace.is_none() {
        return "Enter a supported longhand such as color or width, or a custom property such as --accent. Multi-property shorthands are not a single inheritance path.".to_owned();
    }
    let mut entries: Vec<_> = report
        .declarations
        .iter()
        .filter(|d| {
            if let Some(trace) = trace {
                return d.resolved.longhand_name() == trace.name
                    && trace
                        .steps
                        .iter()
                        .any(|s| s.target.node == d.node && s.target.pseudo == d.pseudo);
            }
            let own = d.node == report.owner && d.pseudo == report.pseudo;
            // Ancestor pseudo boxes unrelated to this selection cannot contribute inheritance.
            let ancestry = request.ancestors
                && (d.pseudo == PseudoElement::None
                    || d.node == report.owner
                        && matches!(
                            (report.pseudo, d.pseudo),
                            (PseudoElement::BeforeMarker, PseudoElement::Before)
                                | (PseudoElement::AfterMarker, PseudoElement::After)
                        ));
            (own || ancestry) && (request.defaults || d.origin != Origin::UserAgent)
        })
        .collect();
    entries.sort_by(|a, b| {
        a.resolved
            .longhand_name()
            .cmp(b.resolved.longhand_name())
            .then_with(|| b.order.cmp(&a.order))
    });
    let mut out = String::new();
    if let Some(trace) = trace {
        inheritance::describe(&mut out, report, trace);
    }
    for d in entries.iter().take(200) {
        let status = match d.status {
            CascadeStatus::Selected => "selected",
            CascadeStatus::Overridden => "overridden",
            CascadeStatus::Rollback => "rollback resolution",
        };
        let _ = writeln!(
            out,
            "{}: {status} · {:?}{}",
            d.resolved.longhand_name(),
            d.origin,
            if d.important { " !important" } else { "" }
        );
        if request.ancestors || trace.is_some() {
            let _ = writeln!(out, "  {} {:?}", super::clip(&page.selector(d.node), 100), d.pseudo);
        }
        if let Some([ids, classes, types]) = d.specificity {
            let _ = writeln!(out, "  specificity {ids},{classes},{types}");
        }
        match &d.site {
            DeclarationSite::Sheet {
                source,
                span,
                rule,
                layer,
            } => {
                let src = page.sources().get(*source);
                let (line, column) = src.line_col(span.start);
                let _ = writeln!(out, "  {}:{line}:{column}", super::clip(&src.name, 120));
                if !layer.is_empty() {
                    let names: Vec<_> = layer.iter().map(|n| n.as_deref().unwrap_or("(anonymous)")).collect();
                    let _ = writeln!(out, "  layer {}", super::clip(&names.join("."), 120));
                }
                let header = src
                    .text
                    .get(rule.start as usize..span.start as usize)
                    .unwrap_or_default();
                let _ = writeln!(out, "  rule {}", super::clip(header.trim(), 120));
                let raw = src.text.get(span.start as usize..span.end as usize).unwrap_or_default();
                let _ = writeln!(out, "  {}", super::clip(raw, 200));
            }
            DeclarationSite::Inline => {
                let _ = writeln!(
                    out,
                    "  current inline style: {}",
                    super::clip(&format!("{:?}", d.authored), 200)
                );
            }
            DeclarationSite::Set => {
                let _ = writeln!(
                    out,
                    "  set by the program: {}",
                    super::clip(&format!("{:?}", d.authored), 200)
                );
            }
            DeclarationSite::Presentation => {
                let _ = writeln!(
                    out,
                    "  current presentation hint: {}",
                    super::clip(&format!("{:?}", d.authored), 200)
                );
            }
        }
        let _ = writeln!(out, "  → {}\n", super::clip(&format!("{:?}", d.resolved), 200));
    }
    if entries.len() > 200 {
        let _ = writeln!(
            out,
            "Showing 200 of {} declarations. The report API returns all.",
            entries.len()
        );
    }
    if entries.is_empty() && trace.is_none() {
        out.push_str(
            "No matching declarations in this view. Check ancestors and defaults for inherited/initial values.\n",
        );
    }
    if !report.diagnostics.is_empty() {
        let _ = writeln!(out, "{} cascade diagnostics:", report.diagnostics.len());
        for d in report.diagnostics.iter().take(20) {
            let _ = writeln!(out, "{}: {}", d.code, super::clip(&d.message, 200));
        }
    }
    out
}

#[cfg(test)]
mod tests;
