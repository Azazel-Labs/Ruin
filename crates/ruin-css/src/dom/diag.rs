//! Sources, spans and diagnostics.
//!
//! Every problem Ruin finds in a page (markup it can't parse, a property it doesn't support, a value it can't read)
//! is a [`Diagnostic`] pointing at the exact bytes, with a code an agent can look up and, where there is one, what to
//! write instead.

use std::fmt::Write as _;
use std::sync::{Arc, OnceLock};

use crate::dom::json;
use crate::dom::site::CodeSite;

/// A byte range in a [`Source`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Span {
    pub start: u32,
    pub end: u32,
}

impl Span {
    pub fn new(start: usize, end: usize) -> Span {
        Span {
            start: start as u32,
            end: end as u32,
        }
    }

    /// The same range moved `by` bytes later (for text embedded in another file, like a `<style>` block).
    pub fn offset(self, by: u32) -> Span {
        Span {
            start: self.start + by,
            end: self.end + by,
        }
    }
}

/// Which [`Source`] a span is in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SourceId(pub u32);

/// A source's text: held once for all that keep it, and not at all when it's a constant in the program.
#[derive(Clone)]
pub enum SourceText {
    BuiltIn(&'static str),
    Held(Arc<str>),
}

impl std::ops::Deref for SourceText {
    type Target = str;

    fn deref(&self) -> &str {
        match self {
            SourceText::BuiltIn(text) => text,
            SourceText::Held(text) => text,
        }
    }
}

impl std::fmt::Debug for SourceText {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(&**self, f)
    }
}

impl<T: AsRef<str> + ?Sized> PartialEq<T> for SourceText {
    fn eq(&self, other: &T) -> bool {
        **self == *other.as_ref()
    }
}

impl AsRef<str> for SourceText {
    fn as_ref(&self) -> &str {
        self
    }
}

impl<T: Into<Arc<str>>> From<T> for SourceText {
    fn from(text: T) -> SourceText {
        SourceText::Held(text.into())
    }
}

/// A file Ruin read: a page, a style sheet. Or what a node made by code is reported at ([`Source::is_code`]).
#[derive(Clone, Debug)]
pub struct Source {
    pub name: String,
    pub text: SourceText,
    /// Where each line starts, once something asks which line a place is on.
    line_starts: OnceLock<Vec<u32>>,
    code: Option<Code>,
}

/// What a source that stands for code is.
#[derive(Clone, Copy, Debug)]
enum Code {
    /// A place: every span in it is at this line and column.
    At(u32, u32),
    /// Code that didn't say where it is.
    Somewhere,
}

impl Source {
    pub fn new(name: impl Into<String>, text: impl Into<SourceText>) -> Source {
        Source {
            name: name.into(),
            text: text.into(),
            line_starts: OnceLock::new(),
            code: None,
        }
    }

    fn line_starts(&self) -> &[u32] {
        self.line_starts.get_or_init(|| {
            let after = self.text.match_indices('\n').map(|(i, _)| i as u32 + 1);
            std::iter::once(0).chain(after).collect()
        })
    }

    /// The place `site` in code, which a node was made at: its text is that line of the file, or empty when that's not
    /// known, and every span in it is at the site.
    #[doc(hidden)]
    pub fn of_site(site: &CodeSite, line: &str) -> Source {
        Source {
            code: Some(Code::At(site.line, site.column.max(1))),
            ..Source::new(&*site.file, line)
        }
    }

    /// Code that made a `<tag>` and didn't say where it is.
    #[doc(hidden)]
    pub fn of_code(tag: &str) -> Source {
        Source {
            code: Some(Code::Somewhere),
            ..Source::new("made by code", format!("<{tag}>"))
        }
    }

    /// Whether it stands for the code that made a node, rather than for a file: its text is the one line to show.
    pub fn is_code(&self) -> bool {
        self.code.is_some()
    }

    /// Whether it says where something is written: not for code that didn't say where it is.
    pub fn is_placed(&self) -> bool {
        !matches!(self.code, Some(Code::Somewhere))
    }

    /// One-based line and column (in characters) of a byte offset; of the character it's in, when it's inside one.
    pub fn line_col(&self, offset: u32) -> (u32, u32) {
        match self.code {
            Some(Code::At(line, column)) => return (line, column),
            Some(Code::Somewhere) => return (1, 1),
            None => {}
        }
        let offset = self.text.floor_char_boundary(offset as usize) as u32;
        let line = self.line_starts().partition_point(|&s| s <= offset) - 1;
        let start = self.line_starts()[line] as usize;
        let col = self.text[start..offset as usize].chars().count();
        (line as u32 + 1, col as u32 + 1)
    }

    /// The text of a one-based line, without its line ending.
    pub fn line(&self, line: u32) -> &str {
        if self.is_code() {
            return &self.text;
        }
        let i = (line as usize).saturating_sub(1).min(self.line_starts().len() - 1);
        let start = self.line_starts()[i] as usize;
        let end = self.line_starts().get(i + 1).map_or(self.text.len(), |&e| e as usize);
        self.text[start..end].trim_end_matches(['\n', '\r'])
    }

    /// [`Source::line`], or nothing past the last.
    #[doc(hidden)]
    pub fn line_if_any(&self, line: u32) -> &str {
        match self.is_code() || line as usize <= self.line_starts().len() {
            true => self.line(line),
            false => "",
        }
    }
}

/// The sources of a document.
#[derive(Clone, Debug, Default)]
pub struct Sources {
    list: Vec<Source>,
}

impl Sources {
    pub fn add(&mut self, name: impl Into<String>, text: impl Into<SourceText>) -> SourceId {
        self.push(Source::new(name, text))
    }

    #[doc(hidden)]
    pub fn push(&mut self, source: Source) -> SourceId {
        self.list.push(source);
        SourceId(self.list.len() as u32 - 1)
    }

    #[doc(hidden)]
    pub fn get_mut(&mut self, id: SourceId) -> &mut Source {
        &mut self.list[id.0 as usize]
    }

    pub fn get(&self, id: SourceId) -> &Source {
        &self.list[id.0 as usize]
    }

    /// All of them, in the order they were read.
    #[doc(hidden)]
    pub fn iter(&self) -> impl Iterator<Item = (SourceId, &Source)> {
        (0..).map(SourceId).zip(&self.list)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Severity {
    /// The page didn't mean what it says, or can't be read past this point.
    Error,
    /// Ruin read the page but ignored this part.
    Warning,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
        }
    }
}

/// A problem at a place in a source.
#[derive(Clone, Debug, PartialEq)]
pub struct Diagnostic {
    pub severity: Severity,
    /// Stable, kebab-case name of the kind of problem (`unknown-property`, `unclosed-element`...).
    pub code: &'static str,
    pub message: String,
    pub source: SourceId,
    pub span: Span,
    /// What to do instead, when Ruin knows.
    pub help: Option<String>,
}

impl Diagnostic {
    pub fn error(code: &'static str, source: SourceId, span: Span, message: impl Into<String>) -> Diagnostic {
        Diagnostic {
            severity: Severity::Error,
            code,
            message: message.into(),
            source,
            span,
            help: None,
        }
    }

    pub fn warning(code: &'static str, source: SourceId, span: Span, message: impl Into<String>) -> Diagnostic {
        Diagnostic {
            severity: Severity::Warning,
            ..Diagnostic::error(code, source, span, message)
        }
    }

    pub fn with_help(mut self, help: impl Into<String>) -> Diagnostic {
        self.help = Some(help.into());
        self
    }
}

/// How many characters of a line [`render_text`] shows.
const LINE_SHOWN: usize = 200;

/// Diagnostics as text, compiler style:
///
/// ```text
/// page.html:3:5: warning[unknown-property]: `colr` isn't a CSS property
///     3 |     colr: red;
///       |     ^^^^
///   help: did you mean `color`?
/// ```
pub fn render_text(diagnostics: &[Diagnostic], sources: &Sources) -> String {
    let mut out = String::new();
    for d in diagnostics {
        let src = sources.get(d.source);
        let (line, col) = src.line_col(d.span.start);
        let _ = writeln!(
            out,
            "{}:{line}:{col}: {}[{}]: {}",
            src.name,
            d.severity.as_str(),
            d.code,
            d.message
        );
        let text = src.line(line);
        // A place in code whose file Ruin doesn't have.
        if src.is_code() && text.is_empty() {
            if let Some(help) = &d.help {
                let _ = writeln!(out, "  help: {help}");
            }
            continue;
        }
        let gutter = line.to_string().len();
        let start_char = col as usize - 1;
        // A minified page is one line, and all of it with each of its diagnostics would be too much to read.
        let skipped = if start_char > LINE_SHOWN / 2 && text.chars().nth(LINE_SHOWN).is_some() {
            start_char - LINE_SHOWN / 2
        } else {
            0
        };
        let mut shown: String = text.chars().skip(skipped).take(LINE_SHOWN).collect();
        if skipped > 0 {
            shown.replace_range(..shown.chars().next().map_or(0, char::len_utf8), "…");
        }
        let cut = text.chars().nth(skipped + LINE_SHOWN).is_some();
        let _ = writeln!(out, "  {line:>gutter$} | {shown}{}", if cut { "…" } else { "" });
        let (end_line, end_col) = src.line_col(d.span.end.max(d.span.start));
        let len = if src.is_code() {
            // The word or the tag there.
            let name = |c: char| c.is_alphanumeric() || matches!(c, '-' | '_');
            1 + text.chars().skip(col as usize).take_while(|&c| name(c)).count()
        } else if end_line == line {
            (end_col as usize).saturating_sub(col as usize).max(1)
        } else {
            text.chars().count().saturating_sub(start_char).max(1)
        };
        let start_char = start_char - skipped;
        let len = len.min(LINE_SHOWN.saturating_sub(start_char).max(1));
        let pad: String = shown
            .chars()
            .take(start_char)
            .map(|c| if c == '\t' { '\t' } else { ' ' })
            .collect();
        let _ = writeln!(out, "  {:gutter$} | {pad}{}", "", "^".repeat(len));
        if let Some(help) = &d.help {
            let _ = writeln!(out, "  help: {help}");
        }
    }
    out
}

/// Diagnostics as a JSON array of `{severity, code, message, file, line, column, end_line, end_column, help}`.
pub fn render_json(diagnostics: &[Diagnostic], sources: &Sources) -> String {
    let mut out = String::from("[");
    for (i, d) in diagnostics.iter().enumerate() {
        let src = sources.get(d.source);
        let (line, col) = src.line_col(d.span.start);
        let (end_line, end_col) = src.line_col(d.span.end);
        if i > 0 {
            out.push(',');
        }
        let _ = write!(
            out,
            "\n  {{\"severity\":{},\"code\":{},\"message\":{},\"file\":{},\"line\":{line},\"column\":{col},\
             \"end_line\":{end_line},\"end_column\":{end_col},\"help\":{}}}",
            json::string(d.severity.as_str()),
            json::string(d.code),
            json::string(&d.message),
            json::string(&src.name),
            d.help.as_deref().map_or("null".to_string(), json::string),
        );
    }
    out.push_str(if diagnostics.is_empty() { "]" } else { "\n]" });
    out
}

/// The closest of `candidates` to `word` by edit distance, if it's close enough to be a likely typo.
pub fn suggest<'a>(word: &str, candidates: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    let limit = (word.len() / 3).clamp(1, 3);
    candidates
        .into_iter()
        .map(|c| (edit_distance(word, c), c))
        .filter(|&(d, _)| d <= limit)
        .min_by_key(|&(d, _)| d)
        .map(|(_, c)| c)
}

/// Optimal string alignment distance: insertions, deletions, substitutions and swaps of neighbors (`dvi` → `div`)
/// each cost one.
fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let w = b.len() + 1;
    let mut d = vec![0usize; (a.len() + 1) * w];
    for i in 0..=a.len() {
        d[i * w] = i;
    }
    for (j, v) in d.iter_mut().enumerate().take(w) {
        *v = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let mut v = (d[(i - 1) * w + j - 1] + cost)
                .min(d[(i - 1) * w + j] + 1)
                .min(d[i * w + j - 1] + 1);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                v = v.min(d[(i - 2) * w + j - 2] + 1);
            }
            d[i * w + j] = v;
        }
    }
    d[a.len() * w + b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_col_counts_from_one() {
        let s = Source::new("a", "ab\ncdé\nf");
        assert_eq!(s.line_col(0), (1, 1));
        assert_eq!(s.line_col(3), (2, 1));
        assert_eq!(s.line_col(7), (2, 4));
        // Inside the é, and past the end.
        assert_eq!(s.line_col(6), (2, 3));
        assert_eq!(s.line_col(99), (3, 2));
        assert_eq!(s.line(2), "cdé");
    }

    #[test]
    fn text_points_at_the_span() {
        let mut sources = Sources::default();
        let id = sources.add("page.css", "a {\n  colr: red;\n}");
        let d = Diagnostic::warning("unknown-property", id, Span::new(6, 10), "`colr` isn't a CSS property")
            .with_help("did you mean `color`?");
        let text = render_text(&[d], &sources);
        assert_eq!(
            text,
            "page.css:2:3: warning[unknown-property]: `colr` isn't a CSS property\n  2 |   colr: red;\n    |   ^^^^\n  help: did you mean `color`?\n"
        );
    }

    #[test]
    fn a_long_line_is_shown_around_the_span() {
        let mut sources = Sources::default();
        let line = format!("{}<b>{}", "x".repeat(1000), "y".repeat(1000));
        let id = sources.add("page.html", line.as_str());
        let at = |start, end| {
            let d = Diagnostic::warning("a", id, Span::new(start, end), "b");
            let text = render_text(&[d], &sources);
            let mut lines = text.lines().skip(1).map(|l| l.chars().skip(6).collect::<String>());
            (lines.next().unwrap(), lines.next().unwrap())
        };
        let (shown, caret) = at(1000, 1003);
        assert_eq!(shown.chars().count(), 201);
        assert!(shown.starts_with("…x") && shown.ends_with("y…"), "{shown}");
        assert_eq!(shown.find("<b>").map(|k| shown[..k].chars().count()), caret.find('^'));
        assert_eq!(caret.trim(), "^^^");
        let (shown, caret) = at(0, 1500);
        assert!(shown.starts_with("xx") && shown.ends_with('…'), "{shown}");
        assert_eq!(caret, "^".repeat(200));
    }

    #[test]
    fn a_place_in_code_is_shown_with_its_line_when_there_is_one() {
        let site = CodeSite {
            file: "menu.luax".into(),
            line: 12,
            column: 3,
            function: None,
        };
        let mut sources = Sources::default();
        let known = sources.push(Source::of_site(&site, "  <dvi clas=\"x\">"));
        let unknown = sources.push(Source::of_site(&site, ""));
        let nowhere = sources.push(Source::of_code("dvi"));
        let text = |source| {
            render_text(
                &[Diagnostic::warning("c", source, Span::new(0, 4), "m").with_help("h")],
                &sources,
            )
        };
        assert_eq!(
            text(known),
            "menu.luax:12:3: warning[c]: m\n  12 |   <dvi clas=\"x\">\n     |   ^^^^\n  help: h\n"
        );
        assert_eq!(text(unknown), "menu.luax:12:3: warning[c]: m\n  help: h\n");
        assert_eq!(
            text(nowhere),
            "made by code:1:1: warning[c]: m\n  1 | <dvi>\n    | ^^^^\n  help: h\n"
        );
        assert!(sources.get(known).is_placed() && !sources.get(nowhere).is_placed());
    }

    #[test]
    fn suggests_near_misses_only() {
        let props = ["color", "background-color", "border"];
        assert_eq!(suggest("colr", props), Some("color"));
        assert_eq!(suggest("backgrond-color", props), Some("background-color"));
        assert_eq!(suggest("zzz", props), None);
    }
}
