//! The base cascade of an element in words, and the elements its values come from.

use std::fmt::Write as _;

use crate::document::inspect::PseudoElement;
use crate::document::{CascadeReport, CascadeStatus, DeclarationSite, Document, NodeId, Origin, PropertyTrace};

mod inheritance;
pub(crate) use inheritance::Link;

/// What's asked of an element's cascade.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CascadeAsk {
    /// The declarations of the elements it's in, too.
    pub ancestors: bool,
    /// The declarations of Ruin's own sheet, too.
    pub defaults: bool,
    /// One longhand or custom property alone, with where it's inherited from; blank for all.
    pub property: String,
}

/// The cascade of `node`, and the elements the property asked for comes through.
pub(crate) fn text(page: &Document, node: NodeId, ask: &CascadeAsk) -> (String, Vec<Link>) {
    let Some(frame) = page.current() else {
        return (
            "Update the page first to establish its viewport.".to_owned(),
            Vec::new(),
        );
    };
    let Some(report) = page.inspect_cascade(node, frame.viewport) else {
        return (
            "The selected element no longer has a base style.".to_owned(),
            Vec::new(),
        );
    };
    let trace = report.property(&ask.property);
    let links = trace.as_ref().map(|t| inheritance::links(page, t)).unwrap_or_default();
    (describe(page, &report, ask, trace.as_ref()), links)
}

fn describe(page: &Document, report: &CascadeReport, ask: &CascadeAsk, trace: Option<&PropertyTrace>) -> String {
    if !ask.property.trim().is_empty() && trace.is_none() {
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
            let ancestry = ask.ancestors
                && (d.pseudo == PseudoElement::None
                    || d.node == report.owner
                        && matches!(
                            (report.pseudo, d.pseudo),
                            (PseudoElement::BeforeMarker, PseudoElement::Before)
                                | (PseudoElement::AfterMarker, PseudoElement::After)
                        ));
            (own || ancestry) && (ask.defaults || d.origin != Origin::UserAgent)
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
        if ask.ancestors || trace.is_some() {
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
