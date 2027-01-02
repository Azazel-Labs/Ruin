//! How far lines are indented: by what the lines above them say, as VS Code goes by a language's `indentationRules`.

use std::borrow::Cow;

use super::colors::Colors;
use super::motion::{Tabs, column, first_text, indentation, next_stop, previous_stop};
use super::rules::{Act, Entered, Indentation, Rules};
use super::text::{Place, Text};

impl Tabs {
    /// A text with the spaces and tabs it begins with written as this has them.
    pub(super) fn normalized(&self, text: &str) -> String {
        let before = indentation(text);
        let mut out = self.of_columns(column(before, before.len(), self.indent), self.indent);
        out.push_str(&text[before.len()..]);
        out
    }

    /// Indentation that's so many columns wide, with a tab, if there are any, for each `size` of them.
    pub(super) fn of_columns(&self, columns: usize, size: usize) -> String {
        if self.spaces {
            " ".repeat(columns)
        } else {
            "\t".repeat(columns / size) + &" ".repeat(columns % size)
        }
    }

    /// How many spaces a line's indentation is, with each tab a whole one wherever it begins.
    pub(super) fn indented(&self, line: &str) -> usize {
        indentation(line)
            .chars()
            .map(|c| if c == '\t' { self.width } else { 1 })
            .sum()
    }

    /// Whole levels of indentation, up to the stop after `column` or, going back, the one before it.
    pub(super) fn levels(&self, column: usize, back: bool) -> String {
        let (level, size) = if self.spaces {
            (Cow::from(" ".repeat(self.indent)), self.indent)
        } else {
            ("\t".into(), self.width)
        };
        let to = if back {
            previous_stop(column, size)
        } else {
            next_stop(column, size)
        };
        level.repeat(to / size)
    }

    /// Indentation with one level more.
    pub(super) fn shifted(&self, indentation: &str) -> String {
        self.levels(column(indentation, indentation.len(), self.width), false)
    }

    pub(super) fn unshifted(&self, indentation: &str) -> String {
        self.levels(column(indentation, indentation.len(), self.width), true)
    }
}

/// What a line is instead.
pub(super) struct Instead {
    pub(super) line: usize,
    pub(super) text: String,
    /// The same without the brackets that are in strings and comments.
    pub(super) code: String,
}

/// A document's lines, perhaps with one that reads otherwise or with their order changed, to ask about what would be.
pub(super) struct Lines<'a> {
    pub(super) text: &'a Text,
    pub(super) colors: &'a mut Colors,
    pub(super) instead: Option<Instead>,
    /// Which line is at a line's place.
    pub(super) order: &'a dyn Fn(usize) -> usize,
}

impl<'a> Lines<'a> {
    pub(super) fn new(text: &'a Text, colors: &'a mut Colors) -> Lines<'a> {
        Lines {
            text,
            colors,
            instead: None,
            order: &|line| line,
        }
    }

    pub(super) fn raw(&self, line: usize) -> &str {
        match &self.instead {
            Some(instead) if instead.line == line => &instead.text,
            _ => self.text.line((self.order)(line)),
        }
    }

    /// A line without the brackets that are in its strings and comments.
    pub(super) fn code(&mut self, line: usize) -> String {
        match &self.instead {
            Some(instead) if instead.line == line => instead.code.clone(),
            _ => {
                let line = (self.order)(line);
                self.colors
                    .without_brackets(self.text, line, 0..self.text.line(line).len())
            }
        }
    }
}

/// The indentation that the lines above give a line.
#[derive(Debug, PartialEq)]
pub(super) struct Inherited {
    pub(super) indentation: String,
    /// It's one level more than that.
    pub(super) more: bool,
    /// Which line it's from.
    pub(super) line: Option<usize>,
}

pub(super) fn is_blank(text: &str) -> bool {
    text.trim().is_empty()
}

/// What the lines above `line` give it, by a language's rules. With `as_written` a line above keeps the indentation it has
/// though no rule gave it that.
pub(super) fn inherited(lines: &mut Lines<'_>, rules: &Rules, line: usize, as_written: bool) -> Option<Inherited> {
    let rules = rules.indentation.as_ref()?;
    let nothing = Inherited {
        indentation: String::new(),
        more: false,
        line: None,
    };
    if (0..line).all(|above| lines.raw(above).is_empty()) {
        return Some(nothing);
    }
    let above = (0..line)
        .rev()
        .find(|&above| !is_blank(lines.raw(above)) && !rules.ignores(&lines.code(above)))?;
    let from = |lines: &Lines<'_>, line: usize, more: bool| {
        Some(Inherited {
            indentation: indentation(lines.raw(line)).to_owned(),
            more,
            line: Some(line),
        })
    };
    let code = lines.code(above);
    if rules.increases(&code) || rules.indents_next(&code) {
        return from(lines, above, true);
    }
    if rules.decreases(&code) || above == 0 {
        return from(lines, above, false);
    }
    let before = lines.raw(above - 1);
    if rules.indents_next(before) && !rules.increases(before) && !rules.decreases(before) {
        let first = first_of_run(lines, rules, above - 1);
        return from(lines, first, false);
    }
    if as_written {
        return from(lines, above, false);
    }
    for line in (0..=above).rev() {
        let code = lines.code(line);
        if rules.increases(&code) {
            return from(lines, line, true);
        }
        if rules.indents_next(&code) {
            let first = first_of_run(lines, rules, line);
            return from(lines, first, false);
        }
        if rules.decreases(&code) {
            return from(lines, line, false);
        }
    }
    from(lines, 0, false)
}

/// The first of the lines up to `line` that each indent the one after it.
fn first_of_run(lines: &mut Lines<'_>, rules: &Indentation, line: usize) -> usize {
    (0..line)
        .rev()
        .find(|&above| !rules.indents_next(&lines.code(above)))
        .map_or(0, |above| above + 1)
}

/// The indentation that's right for a line with what's on it.
pub(super) fn good(lines: &mut Lines<'_>, rules: &Rules, tabs: &Tabs, line: usize) -> Option<String> {
    let found = inherited(lines, rules, line, true)?;
    let code = lines.code(line);
    let decreases = rules.indentation.as_ref().is_some_and(|r| r.decreases(&code));
    if let Some(from) = found.line
        && (from..line.saturating_sub(1)).all(|between| is_blank(lines.raw(between)))
        && let Some(Entered { act, append, remove }) = rules.enter("", lines.raw(from), "")
    {
        let mut out = cut(indentation(lines.raw(from)), remove).to_owned();
        match act {
            Act::Indent | Act::IndentOutdent => out = tabs.shifted(&out),
            Act::Outdent => out = tabs.unshifted(&out),
            Act::None => {}
        }
        if decreases {
            out = tabs.unshifted(&out);
        }
        out.push_str(append.as_deref().unwrap_or(""));
        out.truncate(indentation(&out).len());
        return Some(out);
    }
    Some(match (decreases, found.more) {
        (true, false) => tabs.unshifted(&found.indentation),
        (false, true) => tabs.shifted(&found.indentation),
        _ => found.indentation,
    })
}

/// Indentation without its last `most` characters.
pub(super) fn cut(indentation: &str, most: usize) -> &str {
    &indentation[..indentation.len().saturating_sub(most)]
}

/// How much of a line is indentation, of what's before `at`.
pub(super) fn indentation_before(line: &str, at: usize) -> usize {
    indentation(line).len().min(at)
}

/// What Enter does in a line, with all it puts before what's after the cursor.
pub(super) struct Enter {
    pub(super) act: Act,
    pub(super) indentation: String,
    pub(super) append: String,
    /// How many characters went from the end of the indentation.
    pub(super) remove: usize,
}

/// What a language's rules for Enter say between `from` of a line and `to` of this one or a later one.
pub(super) fn enter(lines: &mut Lines<'_>, rules: &Rules, from: Place, to: Place) -> Option<Enter> {
    let (text, colors) = (lines.text, &mut *lines.colors);
    let before = colors.without_brackets(text, from.line, 0..from.at);
    let after = colors.without_brackets(text, to.line, to.at..text.line(to.line).len());
    let above = match from.line.checked_sub(1) {
        Some(above) => colors.without_brackets(text, above, 0..text.line(above).len()),
        None => String::new(),
    };
    let Entered { act, append, remove } = rules.enter(&above, &before, &after)?;
    let append = match (act, append) {
        (Act::Indent, append) => format!("\t{}", append.unwrap_or_default()),
        (Act::IndentOutdent, None) => "\t".to_owned(),
        (_, append) => append.unwrap_or_default(),
    };
    let line = text.line(from.line);
    let indentation = cut(&line[..indentation_before(line, from.at)], remove).to_owned();
    Some(Enter {
        act,
        indentation,
        append,
        remove,
    })
}

/// The indentation of the line that Enter makes, by what's above it.
pub(super) fn after_enter(lines: &mut Lines<'_>, rules: &Rules, tabs: &Tabs, from: Place, to: Place) -> Option<String> {
    let indents = rules.indentation.as_ref()?;
    let (text, colors) = (lines.text, &mut *lines.colors);
    let before = colors.without_brackets(text, from.line, 0..from.at);
    let after = colors.without_brackets(text, to.line, to.at..text.line(to.line).len());
    let own = indentation(&before).to_owned();
    let mut changed = Lines {
        text,
        colors,
        instead: Some(Instead {
            line: from.line,
            text: before.clone(),
            code: before,
        }),
        order: lines.order,
    };
    let Some(found) = inherited(&mut changed, rules, from.line + 1, true) else {
        return Some(own);
    };
    let mut out = found.indentation;
    if found.more {
        out = tabs.shifted(&out);
    }
    if indents.decreases(&after) {
        out = tabs.unshifted(&out);
    }
    Some(out)
}

/// Where a line's text begins, or its end when there's none.
pub(super) fn text_start(line: &str) -> usize {
    first_text(line).unwrap_or(line.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_go_by_tab_stops() {
        let spaces = Tabs::default();
        assert_eq!((spaces.shifted("  ").len(), spaces.unshifted("     ").len()), (4, 4));
        assert_eq!(spaces.normalized("\t x"), "     x");
        let tabs = Tabs {
            spaces: false,
            ..spaces
        };
        assert_eq!(
            (tabs.shifted("\t"), tabs.unshifted("\t"), tabs.normalized("      x")),
            ("\t\t".into(), "".into(), "\t  x".into())
        );
    }

    #[test]
    fn lines_go_by_those_above_them() {
        let (rules, _) = Rules::read(
            r#"{"brackets": [["{", "}"]], "indentationRules": {"increaseIndentPattern": "\\{$", "decreaseIndentPattern": "^\\s*\\}",
            "indentNextLinePattern": "^\\s*if\\b.*\\)$", "unIndentedLinePattern": "^#"}}"#,
        )
        .unwrap();
        let text = Text::new("a {\n\n# no\nb\n    if (c)\n        d\ne\n}");
        let mut colors = Colors::default();
        colors.set_language(None, Default::default(), text.line_count());
        let mut lines = Lines::new(&text, &mut colors);
        let tabs = Tabs::default();
        let mut at = |line| good(&mut lines, &rules, &tabs, line).unwrap().len();
        assert_eq!([at(0), at(1), at(3), at(4), at(5), at(6), at(7)], [0, 4, 4, 0, 8, 4, 0]);
    }
}
