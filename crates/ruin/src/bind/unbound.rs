//! A page whose markup asks for values that no model was ever bound to give.

use crate::document::Document;
use crate::dom::diag::Diagnostic;

use super::{Bindings, Model, Used};

/// What to tell someone whose page shows `{{gold}}` as it's written: a warning, `not-bound`, at the first place the
/// markup of `doc` asks for a value, a list or a handler when no [`Model`] was ever bound to it. `None` once one was, as
/// [`Model::bind`] says itself which names it lacks.
///
/// [`Document::lints`] leaves it out, since `ruin check` reads a page without the program that binds it.
///
/// ```
/// # use ruin::document::Document;
/// let doc = Document::from_html("shop.html", "<p>{{gold}}</p>");
/// let missing = ruin::bind::unbound(&doc).unwrap();
/// assert_eq!(missing.message, "nothing is bound to this page, so it has no value for `gold`");
/// ```
pub fn unbound(doc: &Document) -> Option<Diagnostic> {
    if doc.was_bound() {
        return None;
    }
    let first = Model::new(&Bindings::new())
        .uses(doc, doc.tree().root())
        .into_iter()
        .next()?;
    let node = doc.tree().node(first.node);
    let name = &first.name;
    let lacks = match first.what {
        Used::Handler(_) => format!("`{name}()` is never called"),
        _ => format!("it has no value for `{name}`"),
    };
    let message = format!("nothing is bound to this page, so {lacks}");
    Some(
        Diagnostic::warning("not-bound", node.source?, node.span, message).with_help(
            "give a model its values and bind it to the page once: `Model::bind` in Rust, `ruin_model_bind` in C",
        ),
    )
}

#[cfg(test)]
mod tests;
