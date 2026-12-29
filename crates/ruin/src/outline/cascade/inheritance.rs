use super::*;
use crate::document::{CascadeTarget, PropertySource};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Link {
    pub(crate) node: NodeId,
    pub(crate) label: String,
}

fn node(page: &Document, target: CascadeTarget) -> Option<NodeId> {
    let tree = page.tree();
    let generated = tree.generated(target.node);
    match target.pseudo {
        PseudoElement::None => Some(target.node),
        PseudoElement::Before => generated[0],
        PseudoElement::After => generated[1],
        PseudoElement::Marker => generated[2],
        PseudoElement::Backdrop => generated[3],
        PseudoElement::BeforeMarker => tree.generated(generated[0]?)[2],
        PseudoElement::AfterMarker => tree.generated(generated[1]?)[2],
        PseudoElement::Placeholder | PseudoElement::ControlPart | PseudoElement::Scrollbar => None,
        highlight if highlight.is_highlight() => None,
        PseudoElement::FirstLetter => tree
            .first_letters()
            .find(|(_, _, l)| l.owner == target.node)
            .map(|(_, n, _)| n),
        PseudoElement::FirstLine => generated[crate::dom::LINE],
        part => crate::style::cascade::scroll_part_box(tree, target.node, part),
    }
}

pub(super) fn links(page: &Document, trace: &PropertyTrace) -> Vec<Link> {
    trace
        .steps
        .iter()
        .take(200)
        .filter_map(|step| {
            let node = node(page, step.target)?;
            let reason = match step.source {
                PropertySource::Declared => "declared here",
                PropertySource::Inherited => "inherits from parent",
                PropertySource::Initial => "initial value",
            };
            Some(Link {
                node,
                label: format!("{} · {reason}", super::super::clip(&page.selector(node), 100)),
            })
        })
        .collect()
}

pub(super) fn describe(out: &mut String, report: &CascadeReport, trace: &PropertyTrace) {
    let _ = writeln!(
        out,
        "{}: inheritance path (includes ancestors and defaults)",
        trace.name
    );
    if trace.initial {
        out.push_str("Ends at the initial value; custom properties have no initial value to substitute.\n");
    }
    if trace.steps.len() > 200 {
        let _ = writeln!(
            out,
            "Showing 200 of {} ancestor links. The report API returns all.",
            trace.steps.len()
        );
    }
    if matches!(
        report.pseudo,
        PseudoElement::Marker | PseudoElement::BeforeMarker | PseudoElement::AfterMarker
    ) {
        out.push_str("Marker restrictions and generated marker content apply after this base declaration path.\n");
    }
    out.push_str("Links follow declaration origins; variables, relative units and later adjustments are separate.\n\n");
}
