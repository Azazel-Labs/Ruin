//! JSON as `ruin.abi.json` is written: enough of it to write, with keys in the order they're given and a layout
//! that reads well in a diff.

use std::fmt::Write as _;

/// A JSON value.
#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    /// A number, as it's written.
    Number(String),
    Text(String),
    List(Vec<Json>),
    /// Keys and values, in order.
    Map(Vec<(&'static str, Json)>),
}

impl From<&str> for Json {
    fn from(s: &str) -> Json {
        Json::Text(s.to_string())
    }
}

impl From<String> for Json {
    fn from(s: String) -> Json {
        Json::Text(s)
    }
}

impl From<bool> for Json {
    fn from(b: bool) -> Json {
        Json::Bool(b)
    }
}

impl From<u64> for Json {
    fn from(n: u64) -> Json {
        Json::Number(n.to_string())
    }
}

/// The widest a list or map is written on one line, counting its indent.
const WIDTH: usize = 118;

impl Json {
    /// What a map has for `key`.
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Map(entries) => entries.iter().find(|(k, _)| *k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    /// The text a map has for `key`, or none.
    pub fn text(&self, key: &str) -> &str {
        self.get(key).map_or("", Json::as_text)
    }

    /// The list a map has for `key`, or an empty one.
    pub fn list(&self, key: &str) -> &[Json] {
        match self.get(key) {
            Some(Json::List(items)) => items,
            _ => &[],
        }
    }

    /// The value's text; empty for anything else.
    pub fn as_text(&self) -> &str {
        match self {
            Json::Text(s) => s,
            _ => "",
        }
    }

    /// The value as a file: a list or map that fits on a line is on one, and others have a line for each entry.
    pub fn file(&self) -> String {
        let mut out = String::new();
        self.write(&mut out, 0);
        out.push('\n');
        out
    }

    pub(crate) fn line(&self) -> String {
        match self {
            Json::Null => "null".to_string(),
            Json::Bool(b) => b.to_string(),
            Json::Number(n) => n.clone(),
            Json::Text(s) => quote(s),
            Json::List(items) => {
                let items: Vec<String> = items.iter().map(Json::line).collect();
                format!("[{}]", items.join(", "))
            }
            Json::Map(entries) => {
                let entries: Vec<String> = entries
                    .iter()
                    .map(|(k, v)| format!("{}: {}", quote(k), v.line()))
                    .collect();
                format!("{{{}}}", entries.join(", "))
            }
        }
    }

    /// Writes the value where `indent` spaces lead its line.
    fn write(&self, out: &mut String, indent: usize) {
        let line = self.line();
        let (open, close, count) = match self {
            Json::List(items) => ('[', ']', items.len()),
            Json::Map(entries) => ('{', '}', entries.len()),
            _ => return out.push_str(&line),
        };
        if indent + line.len() <= WIDTH {
            return out.push_str(&line);
        }
        out.push(open);
        for i in 0..count {
            let _ = write!(out, "{}\n{:2$}", if i > 0 { "," } else { "" }, "", indent + 1);
            match self {
                Json::List(items) => items[i].write(out, indent + 1),
                Json::Map(entries) => {
                    let _ = write!(out, "{}: ", quote(entries[i].0));
                    entries[i].1.write(out, indent + 1);
                }
                _ => {}
            }
        }
        let _ = write!(out, "\n{:1$}{close}", "", indent);
    }
}

fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_fits_is_on_one_line_and_the_rest_has_a_line_each() {
        let short = Json::Map(vec![("name", "a \"b\"\n\u{1}".into()), ("on", true.into())]);
        assert_eq!(short.file(), "{\"name\": \"a \\\"b\\\"\\n\\u0001\", \"on\": true}\n");
        let long = Json::List(vec!["x".repeat(80).into(), "y".repeat(80).into()]);
        let written = long.file();
        assert!(
            written.starts_with("[\n \"xxx") && written.ends_with("yyy\"\n]\n"),
            "{written}"
        );
    }
}
