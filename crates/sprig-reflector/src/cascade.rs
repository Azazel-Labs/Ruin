//! A lazy, explicitly refreshable view of the base cascade, shared by all inspector hosts.
use sprig_document::inspect::PseudoElement;
use sprig_document::{CascadeReport, CascadeStatus, DeclarationSite, Document, NodeId, Origin};
use sprig_widgets::{Ui, Var, ui};
use std::fmt::Write as _;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Request {
    node: Option<NodeId>,
    ancestors: bool,
    defaults: bool,
    refresh: u64,
}

#[derive(Debug)]
pub(crate) struct CascadeView {
    open: Var<bool>,
    ancestors: Var<bool>,
    defaults: Var<bool>,
    refresh: Var<u64>,
    selected: Var<Option<NodeId>>,
    text: Var<String>,
    last: Option<Request>,
}

impl CascadeView {
    pub(crate) fn mount(ui: &mut Ui, panel: &mut Document, root: NodeId, selected: Var<Option<NodeId>>) -> Self {
        let open = ui.var(false);
        let ancestors = ui.var(false);
        let defaults = ui.var(false);
        let refresh = ui.var(0u64);
        let text = ui.var(String::new());
        ui! { ui, panel, root; [open, ancestors, defaults, refresh, text]
            div.rf-cascade {
                collapse("Cascade", open) {
                    text("Base styles; animations and transitions are separate. Show ancestors to follow inheritance.")
                    div.rf-bar {
                        button("Refresh cascade") => refresh.update(|r| *r = r.wrapping_add(1))
                        button.rf-control.sp-button { text("{}", if ancestors.get() { "Hide ancestors" } else { "Show ancestors" }) }
                            => ancestors.update(|v| *v = !*v)
                        button.rf-control.sp-button { text("{}", if defaults.get() { "Hide defaults" } else { "Show defaults" }) }
                            => defaults.update(|v| *v = !*v)
                    }
                    pre.rf-props.rf-cascade-list { text("{}", text.get()) }
                }
            }
        }
        Self {
            open,
            ancestors,
            defaults,
            refresh,
            selected,
            text,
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
        };
        if !changed && self.last == Some(request) {
            return false;
        }
        self.last = Some(request);
        let text = match (request.node, page.current()) {
            (None, _) => "Select an element to inspect its cascade.".to_owned(),
            (_, None) => "Update the page first to establish its viewport.".to_owned(),
            (Some(node), Some(frame)) => page
                .inspect_cascade(node, frame.viewport)
                .map(|report| describe(page, &report, request))
                .unwrap_or_else(|| "The selected element no longer has a base style.".to_owned()),
        };
        self.text.set(text);
        true
    }
}

fn describe(page: &Document, report: &CascadeReport, request: Request) -> String {
    let mut entries: Vec<_> = report
        .declarations
        .iter()
        .filter(|d| {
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
        if request.ancestors {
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
    if entries.is_empty() {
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
