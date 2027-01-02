//! What `ruin check` says of old names in a page: the new one, and that `ruin upgrade` writes it.

use ruin::Document;
use ruin::dom::diag::{Diagnostic, SourceId, Span};

use super::controls::Controls;
use super::css::{Css, What};
use super::rules::{self, Kind};
use super::{RULES, markup};

/// A warning, `old-name`, for each place in `doc`'s page and style sheets where `ruin upgrade` would write a new name.
pub(crate) fn old_names(doc: &Document) -> Vec<Diagnostic> {
    with_rules(doc, RULES)
}

pub(super) fn with_rules(doc: &Document, text: &'static str) -> Vec<Diagnostic> {
    let mut rules = rules::rules(text, None).expect("the rules read, as a test says");
    rules.retain(|r| !matches!(r.kind, Kind::About | Kind::Files | Kind::With | Kind::Name));
    let is = |name: &str, ending: &str| name.to_ascii_lowercase().ends_with(ending);
    let mut controls = Controls::default();
    for (_, source) in doc.sources().iter().filter(|(_, s)| !s.is_code()) {
        controls.mentions(&source.text);
        if is(&source.name, ".html") || is(&source.name, ".htm") {
            markup::controls(&source.text, &mut controls);
        }
    }
    let mut out = Vec::new();
    for (id, source) in doc.sources().iter().filter(|(_, s)| !s.is_code()) {
        let mut found = Vec::new();
        if is(&source.name, ".html") || is(&source.name, ".htm") {
            markup::find(&source.text, 0, &rules, &controls, &mut found);
        } else if is(&source.name, ".css") {
            let css = Css {
                rules: &rules,
                controls: &controls,
                at: 0,
                in_code: false,
            };
            css.find(&source.text, &mut found);
        }
        out.extend(found.iter().filter_map(|f| match &f.what {
            What::Change(new) => Some(warning(id, &source.text, f.span.clone(), new)),
            // It works as it did, and `ruin upgrade` says why it can't be changed.
            What::Left(_) | What::Note(_) => None,
        }));
    }
    out
}

fn warning(source: SourceId, text: &str, span: std::ops::Range<usize>, new: &str) -> Diagnostic {
    let message = format!("`{}` is an old name: it's `{new}` now", &text[span.clone()]);
    Diagnostic::warning("old-name", source, Span::new(span.start, span.end), message)
        .with_help("`ruin upgrade` changes the names in all of a project")
}
