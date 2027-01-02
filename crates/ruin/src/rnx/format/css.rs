//! The CSS of a `<style>`: each rule with what's in it further in, and its declarations on the lines they're on.

use super::Formatter;
use super::doc::Doc;
use crate::rnx::markup::quoted;

/// One thing in a rule, or in the sheet.
struct Part {
    /// How many line breaks are before it.
    lines: usize,
    doc: Doc,
    kind: Kind,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Comment,
    Declaration,
    Rule,
}

impl Formatter<'_> {
    /// `<style>` with what's in it and its closing tag.
    pub(super) fn style(&mut self) -> Doc {
        self.elements += 1;
        self.through(0, ">");
        let end = self.rest().find("</style>").map_or(self.text.len(), |i| self.at + i);
        let first = self.rest().len() - self.rest().trim_start().len();
        let broken = self.text[self.at..end.min(self.at + first)].contains('\n');
        let parts = self.parts(end);
        self.at = end;
        self.through(0, "</style>");
        let (open, close) = (Doc::text("<style>"), Doc::text("</style>"));
        if parts.is_empty() {
            return Doc::All(vec![open, close]);
        }
        let inside = Doc::All(vec![Doc::Soft, among(parts)]).indent();
        Doc::All(vec![open, inside, Doc::Soft, close]).group_as(broken)
    }

    /// What's up to the `}` of the rule that this is in, or to `end`.
    fn parts(&mut self, end: usize) -> Vec<Part> {
        let mut parts = vec![];
        loop {
            let lines = self.gap().lines;
            if self.at >= end || self.peek() == Some('}') {
                return parts;
            }
            let at = self.at;
            if self.rest().starts_with("/*") {
                self.through(2, "*/");
                parts.push(Part {
                    lines,
                    doc: self.comment(at),
                    kind: Kind::Comment,
                });
                continue;
            }
            let (len, ends) = statement(&self.text[at..end]);
            let text = self.take(len).trim_end();
            let doc = if ends == Some('{') {
                self.take(1);
                let first = self.rest().len() - self.rest().trim_start().len();
                let broken = self.rest()[..first].contains('\n');
                let inside = self.parts(end);
                self.take(usize::from(self.peek() == Some('}')));
                let head = Doc::All(vec![lines_of(text, false), Doc::text(" {")]);
                let rule = if inside.is_empty() {
                    vec![head, Doc::text("}")]
                } else {
                    let inside = Doc::All(vec![Doc::Line, among(inside)]).indent();
                    vec![head, inside, Doc::Line, Doc::text("}")]
                };
                Doc::All(rule).group_as(broken)
            } else {
                let semicolon = self.take(usize::from(ends == Some(';')));
                Doc::All(vec![declaration(text), Doc::text(semicolon)])
            };
            parts.push(Part {
                lines,
                doc,
                kind: if ends == Some('{') {
                    Kind::Rule
                } else {
                    Kind::Declaration
                },
            });
        }
    }
}

/// `parts` with what's between them. Declarations keep the lines they're on, a comment belongs to the line that it's on, and
/// a rule has its own.
fn among(parts: Vec<Part>) -> Doc {
    let mut all = vec![];
    let mut lines: Vec<Vec<Doc>> = vec![];
    let mut last = Kind::Rule;
    for (i, part) in parts.into_iter().enumerate() {
        let breaks = part.doc.breaks() || lines.last().is_some_and(|l| l.iter().any(Doc::breaks));
        let on_line = part.lines == 0 && part.kind != Kind::Rule && last != Kind::Rule && !breaks;
        let flows = part.kind == Kind::Declaration && last == Kind::Declaration && !part.doc.breaks();
        last = part.kind;
        if let Some(line) = lines.last_mut().filter(|_| on_line) {
            line.extend([Doc::Line, part.doc]);
            continue;
        }
        if flows && part.lines == 1 && !lines.iter().flatten().any(Doc::breaks) {
            lines.push(vec![part.doc]);
            continue;
        }
        all.push(paragraph(std::mem::take(&mut lines)));
        if i > 0 {
            all.push(match part.lines {
                // After a rule, and about it.
                0 if part.kind == Kind::Comment => Doc::text(" "),
                0 if !breaks => Doc::Line,
                0 | 1 => Doc::Hard,
                _ => Doc::Blank,
            });
        }
        lines.push(vec![part.doc]);
    }
    all.push(paragraph(lines));
    Doc::All(all)
}

/// Lines of declarations, each with what's between two of them.
fn paragraph(lines: Vec<Vec<Doc>>) -> Doc {
    if lines.len() < 2 {
        return Doc::Fill(lines.into_iter().flatten().collect());
    }
    let mut filled = vec![];
    for line in &lines {
        if !filled.is_empty() {
            filled.push(Doc::Line);
        }
        filled.extend(line.iter().cloned());
    }
    Doc::Lines {
        kept: lines.into_iter().map(Doc::Fill).collect(),
        filled: Box::new(Doc::Fill(filled)),
    }
}

/// How long the declaration or the head of a rule is that `text` starts with, and the character that ends it.
fn statement(text: &str) -> (usize, Option<char>) {
    let mut at = 0;
    let mut depth = 0;
    while let Some(c) = text[at..].chars().next() {
        if depth == 0 && matches!(c, ';' | '{' | '}') {
            return (at, Some(c));
        }
        let len = piece(&text[at..]);
        depth += i32::from(c == '(') - i32::from(c == ')' && depth > 0);
        at += len;
    }
    (at, None)
}

/// How long what's at the start of `text` is, when that's a text, a comment or an address, which aren't looked into.
fn piece(text: &str) -> usize {
    let c = text.chars().next().unwrap_or_default();
    match c {
        '"' | '\'' => quoted(text, c),
        '/' if text.starts_with("/*") => text.find("*/").map_or(text.len(), |i| i + 2),
        '\\' => 1 + text[1..].chars().next().map_or(0, char::len_utf8),
        'u' if text.starts_with("url(") && !text[4..].trim_start().starts_with(['"', '\'']) => {
            text.find(')').unwrap_or(text.len())
        }
        c => c.len_utf8(),
    }
}

/// `name: value`
fn declaration(text: &str) -> Doc {
    let name = text.split(':').next().unwrap_or_default();
    let is_name = |c: char| c.is_alphanumeric() || matches!(c, '-' | '_');
    if name.len() == text.len() || !name.trim_end().chars().all(is_name) {
        return lines_of(text, true);
    }
    let value = &text[name.len() + 1..];
    let value_at = value.trim_start();
    let space = &value[..value.len() - value_at.len()];
    if space.contains('\n') {
        let value = lines_of(&format!("\n{value_at}"), true);
        return Doc::All(vec![Doc::text(format!("{}:", name.trim_end())), value]);
    }
    let value = lines_of(value_at, true);
    let space = if value_at.is_empty() { "" } else { " " };
    Doc::All(vec![Doc::text(format!("{}:{space}", name.trim_end())), value])
}

/// `text` with one space where it has any, and its line breaks. In a `value`, its other lines are further in. So is what's in
/// brackets, whose last line is as far in as the one that they start on.
fn lines_of(text: &str, value: bool) -> Doc {
    let mut all = vec![];
    let mut line = String::new();
    let mut depth = 0usize;
    // How far in the lines are that are in no brackets, once there is one.
    let mut base = None;
    // How far in the line is.
    let mut level = None;
    let mut at = 0;
    let end = |line: &mut String, level: Option<usize>, all: &mut Vec<Doc>| {
        let text = Doc::text(std::mem::take(line));
        let Some(level) = level else {
            all.push(text);
            return;
        };
        let mut doc = Doc::All(vec![Doc::Hard, text]);
        for _ in 0..level {
            doc = doc.indent();
        }
        all.push(doc);
    };
    while let Some(c) = text[at..].chars().next() {
        let rest = &text[at..];
        if c.is_whitespace() {
            let len = rest.len() - rest.trim_start().len();
            at += len;
            if rest[..len].contains('\n') {
                end(&mut line, level, &mut all);
                let base = *base.get_or_insert(usize::from(value && depth == 0));
                let closes = usize::from(text[at..].starts_with(')') && depth > 0);
                level = Some(if depth == 0 {
                    usize::from(value)
                } else {
                    base + depth - closes
                });
            } else if !line.ends_with('(') && !text[at..].starts_with([',', ')']) {
                line.push(' ');
            }
            continue;
        }
        let len = piece(rest);
        line.push_str(&rest[..len]);
        at += len;
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            ',' if text[at..].starts_with(|c: char| !c.is_whitespace()) => line.push(' '),
            _ => {}
        }
    }
    end(&mut line, level, &mut all);
    Doc::All(all)
}
