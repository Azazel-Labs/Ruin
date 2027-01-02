//! The texts of markup: literals, what's said between tags, and entities.

/// How long the literal is that `rest` starts with, its quotes too.
pub(in crate::rnx) fn quoted(rest: &str, quote: char) -> usize {
    let mut escaped = false;
    for (i, c) in rest.char_indices().skip(1) {
        if c == quote && !escaped {
            return i + 1;
        }
        escaped = c == '\\' && !escaped;
    }
    rest.len()
}

/// `text` as a literal of Rune's.
pub(super) fn literal(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            c => out.push(c),
        }
    }
    out + "\""
}

/// The text between tags without what's there for the file's sake: line breaks and the indentation around them, as JSX
/// has it. A space beside a tag on the same line stays.
pub(super) fn said(text: &str) -> String {
    if !text.contains('\n') {
        return text.to_owned();
    }
    let last = text.matches('\n').count();
    let lines = text.split('\n').enumerate().map(|(i, line)| {
        let line = if i > 0 { line.trim_start() } else { line };
        if i < last { line.trim_end() } else { line }
    });
    lines.filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" ")
}

/// Where a line of the text between tags starts as a comment of Rune's does.
pub(super) fn comment(text: &str) -> Option<usize> {
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        let start = line.trim_start();
        if at > 0 && (start.starts_with("//") || start.starts_with("/*")) {
            return Some(at + line.len() - start.len());
        }
        at += line.len();
    }
    None
}

pub(super) fn entities(text: &str) -> String {
    let named = [
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&quot;", "\""),
        ("&apos;", "'"),
        ("&nbsp;", "\u{a0}"),
        ("&amp;", "&"),
    ];
    named.iter().fold(text.to_owned(), |t, (from, to)| t.replace(from, to))
}
