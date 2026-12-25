//! Reports the declarations in a rule for pseudo-elements that take only some properties.

use super::*;

/// Reports each declaration that none of what `selectors` style takes: `margin` for `::selection`.
pub(super) fn check(
    selectors: &[Selector],
    declarations: &[Declaration],
    text: &str,
    source: SourceId,
    base: u32,
    diags: &mut Vec<Diagnostic>,
) {
    let mut last = None;
    for d in declarations {
        // A shorthand's longhands have its span: it's reported once.
        if last == Some(d.span) {
            continue;
        }
        last = Some(d.span);
        let at = |n: u32| n.saturating_sub(base) as usize;
        let written = text.get(at(d.span.start)..at(d.span.end)).unwrap_or_default();
        let property = lowercase(written.split(':').next().unwrap_or(written).trim());
        let mut refused = None;
        for s in selectors {
            match s.element.takes(&property) {
                Ok(()) => {
                    refused = None;
                    break;
                }
                Err(help) => refused = Some((s.element, help)),
            }
        }
        if let Some((element, help)) = refused {
            diags.push(
                Diagnostic::warning(
                    "not-in-pseudo-element",
                    source,
                    d.span,
                    format!("`{}` can't set `{property}`; it's ignored", element.written()),
                )
                .with_help(help),
            );
        }
    }
}
