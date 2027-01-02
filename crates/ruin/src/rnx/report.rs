//! Mistakes in `.rnx` files, told as Ruin tells its own: where they are, what's wrong, and the line that's in.

use std::ops::Range;

use ruin::dom::CodeSite;
use ruin::dom::diag::{Source, render_text};
use ruin::{Diagnostic, Severity, Sources, Span};
use rune::Value;

use super::markup::Site;
use super::value::with_article;

/// Mistakes, with the files they're in.
#[derive(Clone, Debug, Default)]
pub(super) struct Problems {
    pub list: Vec<Diagnostic>,
    pub sources: Sources,
    /// What the `Err` has that it's about, when a function of the app returned one.
    pub returned: Option<Value>,
}

impl Problems {
    /// One of all of `file`, or of something that isn't at a place in it.
    pub fn of_file(code: &'static str, file: &str, message: impl Into<String>) -> Problems {
        let site = CodeSite {
            file: file.to_owned().into(),
            line: 1,
            column: 1,
            function: None,
        };
        let mut sources = Sources::default();
        let source = sources.push(Source::of_site(&site, ""));
        let list = vec![Diagnostic::error(code, source, Span::default(), message)];
        Problems {
            list,
            sources,
            returned: None,
        }
    }

    /// It's about an `Err` with `why`.
    pub fn of_returned(mut self, why: Value) -> Problems {
        self.returned = Some(why);
        self
    }

    /// Adds `others`, which are in `sources`.
    pub fn add(&mut self, others: &[Diagnostic], sources: &Sources) {
        for d in others {
            let source = self.sources.push(sources.get(d.source).clone());
            self.list.push(Diagnostic { source, ..d.clone() });
        }
    }

    pub fn append(&mut self, others: &Problems) {
        self.add(&others.list, &others.sources);
    }

    /// The first `many`, as what comes after them is often only said because of them.
    pub fn first(mut self, many: usize) -> Problems {
        self.list.truncate(many);
        self
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    /// The same as warnings.
    pub fn into_warnings(mut self) -> Problems {
        for d in &mut self.list {
            d.severity = Severity::Warning;
        }
        self
    }

    pub fn text(&self) -> String {
        render_text(&self.list, &self.sources)
    }
}

/// What Rune says, about the code `written`, in words for who wrote it.
pub(super) fn plain(message: &str, written: &str) -> String {
    let message = message.strip_prefix("Panicked: ").unwrap_or(message);
    if message.contains("reason `limited`") {
        return "this ran for too long: is there a loop that doesn't end?".into();
    }
    if message.starts_with("Missing index by static string") || message.starts_with("Field `") {
        // `boat.nmae`, of an object or a type of the game's
        if let Some((of, field)) = written.rsplit_once('.') {
            let (of, field) = (of.trim(), field.trim());
            return match message.contains("`()`") || message.contains("tuple::Tuple") {
                true => format!("`{of}` is empty, so it has no `{field}`"),
                false => format!("`{of}` has no `{field}`"),
            };
        }
    }
    if message.starts_with("Missing instance function") {
        // `b.crew.lenght()`, whose last call is the one that's missing
        let of = message.rsplit('`').nth(1).unwrap_or_default();
        let mut depth = 0;
        let open = written.char_indices().rev().find(|&(_, c)| {
            depth += i32::from(c == ')') - i32::from(c == '(');
            c == '(' && depth == 0
        });
        if let Some((on, method)) = open.and_then(|(i, _)| written[..i].rsplit_once('.')) {
            let (on, method) = (on.trim(), method.trim());
            return match of {
                "()" | "::std::tuple::Tuple" if is_path(on) => {
                    format!("`{on}` is empty, so it has no method `{method}`")
                }
                "::ruin::Ref" if is_path(on) => format!("`{on}` is a ref, and its element is `{on}.current`"),
                "::ruin::Node" => format!("an element has no method `{method}`"),
                _ => format!("{} has no method `{method}`", with_article(of)),
            };
        }
    }
    if let Some(path) = message.strip_prefix("Missing item ") {
        return match path.trim_matches('`').rsplit_once("::") {
            Some((of, name)) => format!("`{of}` has no `{name}`"),
            None => format!("there's no `{}` here", path.trim_matches('`')),
        };
    }
    if message.starts_with("Missing variable `") {
        // Rune knows its variables by number there.
        return format!("`{written}` can't be read here, as this `while let` gives its own the same name: use another");
    }
    message.to_owned()
}

/// Whether `code` is `a` or `a.b`, which can be said in a sentence.
fn is_path(code: &str) -> bool {
    code.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '.'))
}

/// A mistake as Ruin writes its own: where it is, what's wrong, and the line it's in.
pub(super) fn report(
    code: &'static str,
    file: &str,
    text: &str,
    span: Range<usize>,
    message: String,
    help: Option<String>,
) -> Problems {
    let mut sources = Sources::default();
    let source = sources.add(file, text);
    // The rest of a long piece of code is on lines that aren't shown.
    let end = text[span.start..span.end.min(text.len())]
        .find('\n')
        .map_or(span.end, |i| span.start + i);
    let mut d = Diagnostic::error(code, source, Span::new(span.start, end), message);
    d.help = help;
    Problems {
        list: vec![d],
        sources,
        returned: None,
    }
}

/// A mistake at an element's tag.
pub(super) fn at_site(code: &'static str, site: &Site, text: &str, message: String) -> Problems {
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
