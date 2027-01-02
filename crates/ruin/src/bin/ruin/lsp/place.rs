//! How the Language Server Protocol says where something is: a file as a URI, and a place as a line and how many UTF-16 units
//! into it.

use std::fmt::Write;
use std::ops::Range;
use std::path::{Path, PathBuf};

use ruin::dom::json::Value;

/// A text with the places where its lines start.
pub(super) struct Lines<'a> {
    text: &'a str,
    starts: Vec<usize>,
}

impl<'a> Lines<'a> {
    pub fn new(text: &'a str) -> Lines<'a> {
        let after = text.match_indices('\n').map(|(i, _)| i + 1);
        Lines {
            text,
            starts: [0].into_iter().chain(after).collect(),
        }
    }

    /// The byte that a `Position` is at. One past the end of its line is that end.
    pub fn byte(&self, position: &Value) -> usize {
        let number = |key: &str| position.at(key).as_f64().unwrap_or(0.0) as usize;
        let (line, units) = (number("line"), number("character"));
        let Some(&start) = self.starts.get(line) else {
            return self.text.len();
        };
        let end = self.starts.get(line + 1).map_or(self.text.len(), |next| next - 1);
        let line = self.text[start..end].trim_end_matches('\r');
        let mut passed = 0;
        for (i, c) in line.char_indices() {
            if passed >= units {
                return start + i;
            }
            passed += c.len_utf16();
        }
        start + line.len()
    }

    /// The bytes of a `Range`.
    pub fn bytes(&self, range: &Value) -> Range<usize> {
        let start = self.byte(range.at("start"));
        start..self.byte(range.at("end")).max(start)
    }

    fn position(&self, byte: usize) -> String {
        let byte = self.text.floor_char_boundary(byte);
        let line = self.starts.partition_point(|&s| s <= byte) - 1;
        let character = units(&self.text[self.starts[line]..byte]);
        format!(r#"{{"line":{line},"character":{character}}}"#)
    }

    pub fn range(&self, span: &Range<usize>) -> String {
        format!(
            r#"{{"start":{},"end":{}}}"#,
            self.position(span.start),
            self.position(span.end)
        )
    }
}

/// How long `text` is, as the protocol counts.
pub(super) fn units(text: &str) -> usize {
    text.chars().map(char::len_utf16).sum()
}

/// The file that a URI names. Nothing for one that isn't a file, such as a text that hasn't been saved.
pub(super) fn path(uri: &str) -> Option<PathBuf> {
    let rest = uri.strip_prefix("file://")?;
    let (host, path) = rest.split_at(rest.find('/')?);
    let path = decoded(path)?;
    let text = if !host.is_empty() && host != "localhost" {
        format!("//{host}{path}")
    } else if path.as_bytes().get(2) == Some(&b':') && path.as_bytes()[1].is_ascii_alphabetic() {
        // `/c:/ui`
        path[1..].to_owned()
    } else {
        path
    };
    Some(if cfg!(windows) {
        text.replace('/', "\\").into()
    } else {
        text.into()
    })
}

pub(super) fn uri(path: &Path) -> String {
    let text = path.to_string_lossy();
    let text = if cfg!(windows) {
        text.replace('\\', "/")
    } else {
        text.into_owned()
    };
    let mut uri = String::from(match text.as_bytes() {
        [b'/', b'/', ..] => "file:",
        [b'/', ..] => "file://",
        _ => "file:///",
    });
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"/-._~".contains(&byte) {
            uri.push(char::from(byte));
        } else {
            let _ = write!(uri, "%{byte:02X}");
        }
    }
    uri
}

/// `text` with the bytes that `%20` and the like stand for.
fn decoded(text: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.as_bytes();
    while let Some((&byte, after)) = rest.split_first() {
        let code = after.get(..2).filter(|_| byte == b'%');
        let code = code.and_then(|hex| u8::from_str_radix(std::str::from_utf8(hex).ok()?, 16).ok());
        bytes.push(code.unwrap_or(byte));
        rest = &after[if code.is_some() { 2 } else { 0 }..];
    }
    String::from_utf8(bytes).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ruin::dom::json::parse;

    #[test]
    fn places_count_in_utf_16() {
        let lines = Lines::new("ab\r\n\u{1f6a2}é x\n");
        let byte = |line: usize, character: usize| {
            lines.byte(&parse(&format!(r#"{{"line":{line},"character":{character}}}"#)).unwrap())
        };
        assert_eq!(
            [
                byte(0, 1),
                byte(0, 9),
                byte(1, 0),
                byte(1, 2),
                byte(1, 3),
                byte(2, 0),
                byte(9, 0)
            ],
            [1, 2, 4, 8, 10, 13, 13]
        );
        let range = r#"{"start":{"line":1,"character":2},"end":{"line":1,"character":4}}"#;
        assert_eq!(lines.range(&(8..11)), range);
        assert_eq!(lines.bytes(&parse(range).unwrap()), 8..11);
    }

    #[test]
    fn a_uri_is_a_path_and_back() {
        let file = if cfg!(windows) {
            "c:\\my ui\\bö+t.rnx"
        } else {
            "/my ui/bö+t.rnx"
        };
        let named = uri(Path::new(file));
        assert!(named.ends_with("/my%20ui/b%C3%B6%2Bt.rnx"), "{named}");
        assert_eq!(path(&named).as_deref(), Some(Path::new(file)));
        assert_eq!(path("untitled:Untitled-1"), None);
        if cfg!(windows) {
            assert_eq!(path("file:///c%3A/a.rnx").as_deref(), Some(Path::new("c:\\a.rnx")));
            let share = Path::new("\\\\pc\\ui\\a.rnx");
            assert_eq!(path(&uri(share)).as_deref(), Some(share));
        }
    }
}
