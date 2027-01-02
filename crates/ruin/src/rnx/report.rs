//! Mistakes in `.rnx` files as text: where they are, what's wrong, and the line that's in, as Ruin writes its own.

use std::ops::Range;

use ruin::dom::diag::render_text;
use ruin::{Diagnostic, Sources, Span};

use super::markup::Site;
use super::value::with_article;

/// What Rune says, about the code `written`, in words for who wrote it.
pub(super) fn plain(message: &str, written: &str) -> String {
    let message = message.strip_prefix("Panicked: ").unwrap_or(message);
    if message.contains("reason `limited`") {
        return "this ran for too long: is there a loop that doesn't end?".into();
    }
    if message.starts_with("Missing index by static string") || message.starts_with("Field `") {
        // `boat.nmae`, of an object or a type of the game's
        if let Some((of, field)) = written.rsplit_once('.') {
            return format!("`{}` has no `{}`", of.trim(), field.trim());
        }
    }
    if message.starts_with("Missing instance function") {
        // `b.crew.lenght()`, whose last call is the one that's missing
        let of = with_article(message.rsplit('`').nth(1).unwrap_or_default());
        let mut depth = 0;
        let open = written.char_indices().rev().find(|&(_, c)| {
            depth += i32::from(c == ')') - i32::from(c == '(');
            c == '(' && depth == 0
        });
        if let Some((_, method)) = open.and_then(|(i, _)| written[..i].rsplit_once('.')) {
            return format!("{of} has no method `{}`", method.trim());
        }
    }
    if message.starts_with("Missing variable `") {
        // Rune knows its variables by number there.
        return format!("`{written}` can't be read here, as this `while let` gives its own the same name: use another");
    }
    message.to_owned()
}

/// A mistake as Ruin writes its own: where it is, what's wrong, and the line it's in.
pub(super) fn report(
    code: &'static str,
    file: &str,
    text: &str,
    span: Range<usize>,
    message: String,
    help: Option<String>,
) -> String {
    let mut sources = Sources::default();
    let source = sources.add(file, text);
    // The rest of a long piece of code is on lines that aren't shown.
    let end = text[span.start..span.end.min(text.len())]
        .find('\n')
        .map_or(span.end, |i| span.start + i);
    let mut d = Diagnostic::error(code, source, Span::new(span.start, end), message);
    d.help = help;
    render_text(&[d], &sources)
}

/// A mistake at an element's tag.
pub(super) fn at_site(code: &'static str, site: &Site, text: &str, message: String) -> String {
    let line: usize = text
        .split_inclusive('\n')
        .take(site.line as usize - 1)
        .map(str::len)
        .sum();
    let column: usize = text[line..]
        .chars()
        .take(site.column as usize - 1)
        .map(char::len_utf8)
        .sum();
    let start = line + column;
    report(code, &site.file, text, start..start + 1 + site.tag.len(), message, None)
}
