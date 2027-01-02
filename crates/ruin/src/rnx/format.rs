//! The formatter of `.rnx` files: [`format()`].
//!
//! Code keeps the lines its author gave it, as Go's formatter has it: they're indented by what they're in, and the spaces in
//! them are put right. Elements are laid out by the width there is, as Prettier does in `.tsx`: one that fits is on one
//! line, and one that doesn't has each attribute, or what's in it, on lines of its own. What's written is compared with what
//! was there, as the program and the style sheets they compile to, so that it can't mean anything else.

mod code;
mod css;
mod doc;
mod markup;
mod same;
#[cfg(test)]
mod tests;

use super::markup::{Found, compile};
use super::report;

/// How wide the lines of a formatted file are: as wide as Ruin's own.
pub const WIDTH: usize = 120;

/// `text`, an `.rnx` file, as its lines and spaces should be, in `width` characters where that can be. Only how it's written
/// changes, never what it does. `name` is what a mistake is told to be in, and a file with one in its markup isn't formatted.
///
/// A statement, or something between tags, stays as it is below a comment that says so: `// fmt: skip`, or
/// `<!-- fmt: skip -->`.
///
/// ```
/// let text = "pub fn App( ){ <p  class='big' >Hello</p> }";
/// let formatted = ruin::rnx::format("main.rnx", text, ruin::rnx::WIDTH).unwrap();
/// assert_eq!(formatted, "pub fn App() { <p class=\"big\">Hello</p> }\n");
/// ```
pub fn format(name: &str, text: &str, width: usize) -> Result<String, String> {
    let (mark, unmarked) = match text.strip_prefix('\u{feff}') {
        Some(rest) => ("\u{feff}", rest),
        None => ("", text),
    };
    let ends_in_two = unmarked.find('\n').is_some_and(|i| unmarked[..i].ends_with('\r'));
    let old = unmarked.replace("\r\n", "\n");
    let mut found = Found::default();
    let before = compile(name, &old, &mut found).map_err(|e| {
        let problems = report::report("markup", name, &old, e.span, e.message, e.help);
        problems.text()
    })?;
    let mut f = Formatter {
        text: &old,
        at: 0,
        elements: 0,
    };
    let doc = f.file();
    let mut new = doc::print(&doc, width);
    new.truncate(new.trim_end().len());
    if !new.is_empty() {
        new.push('\n');
    }
    let mut found_after = Found::default();
    let after = compile(name, &new, &mut found_after);
    if !after.is_ok_and(|after| same::is_same((&before, &found), (&after, &found_after))) {
        return Err(format!(
            "{name} stays as it was: formatted, it would do something else. That's a mistake of Ruin's: please tell us, with the file\n"
        ));
    }
    if ends_in_two {
        new = new.replace('\n', "\r\n");
    }
    Ok(format!("{mark}{new}"))
}

/// Reads a file that compiles, a piece at a time.
struct Formatter<'a> {
    text: &'a str,
    at: usize,
    /// How many elements were read.
    elements: usize,
}

impl<'a> Formatter<'a> {
    fn rest(&self) -> &'a str {
        &self.text[self.at..]
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    /// The next `len` bytes, which are read then.
    fn take(&mut self, len: usize) -> &'a str {
        let taken = &self.rest()[..len];
        self.at += len;
        taken
    }

    /// What's up to `end` and with it, or all there is.
    fn through(&mut self, skip: usize, end: &str) -> &'a str {
        let rest = self.rest();
        self.take(rest[skip..].find(end).map_or(rest.len(), |i| skip + i + end.len()))
    }

    fn take_while(&mut self, mut is_in: impl FnMut(char) -> bool) -> &'a str {
        let rest = self.rest();
        self.take(rest.find(|c| !is_in(c)).unwrap_or(rest.len()))
    }

    /// Goes past the space here.
    fn gap(&mut self) -> Gap {
        let space = self.take_while(char::is_whitespace);
        Gap {
            lines: space.matches('\n').count(),
            is_there: !space.is_empty(),
        }
    }

    /// How far in the line is that `at` is on.
    fn column(&self, at: usize) -> usize {
        self.text[..at].rfind('\n').map_or(at, |i| at - i - 1)
    }

    /// A comment from `at` to here. Its lines after the first are as far in from that as they were.
    fn comment(&self, at: usize) -> doc::Doc {
        let column = self.column(at);
        let mut lines = self.text[at..self.at].split('\n');
        let mut all = vec![doc::Doc::text(lines.next().unwrap_or_default().trim_end())];
        for line in lines {
            let space = line.len() - line.trim_start_matches(' ').len();
            all.push(doc::Doc::Hard);
            all.push(doc::Doc::text(line[space.min(column)..].trim_end()));
        }
        doc::Doc::All(all)
    }
}

/// The space between two things.
#[derive(Clone, Copy, Default, PartialEq)]
struct Gap {
    /// How many line breaks are in it.
    lines: usize,
    is_there: bool,
}

/// Whether a comment says that what's below it stays as it is.
fn says_skip(comment: &str) -> bool {
    comment.trim_matches(|c: char| c.is_whitespace() || matches!(c, '/' | '*' | '<' | '>' | '!' | '-')) == "fmt: skip"
}
