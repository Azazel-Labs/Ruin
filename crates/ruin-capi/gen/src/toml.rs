//! TOML as an app's `ruin.toml` and the `[features]` of ruin-capi's own `Cargo.toml` are written: tables with text, `true`
//! and `false`, and lists of text. Anything else is an error with its line, not a guess.

/// A value.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Text(String),
    Bool(bool),
    List(Vec<String>),
}

/// `key = value`, with where it is and what's said above it.
#[derive(Debug, PartialEq)]
pub struct Entry {
    pub key: String,
    pub value: Value,
    /// The comment right above it, a line for each of its lines.
    pub about: Vec<String>,
    pub line: usize,
}

/// `[name]` and what's in it. The first has no name: it's what comes before any other.
#[derive(Debug, Default, PartialEq)]
pub struct Table {
    pub name: String,
    pub entries: Vec<Entry>,
    pub line: usize,
}

/// The tables of a file, in order.
pub fn read(text: &str) -> Result<Vec<Table>, String> {
    let mut reader = Reader {
        rest: text.strip_prefix('\u{feff}').unwrap_or(text),
        line: 1,
    };
    let mut tables = vec![Table::default()];
    let mut about = Vec::new();
    while let Some(c) = reader.peek() {
        let line = reader.line;
        match c {
            '\n' => {
                reader.next();
                about.clear();
            }
            ' ' | '\t' | '\r' => _ = reader.next(),
            '#' => {
                let comment = reader.comment();
                about.push(comment.strip_prefix(' ').unwrap_or(comment).to_owned());
                // Its own line's end, so that an empty line after it isn't taken for it.
                _ = reader.next();
            }
            '[' => {
                reader.next();
                let name = reader.key()?;
                reader.expect(']')?;
                reader.end()?;
                if tables.iter().any(|t| t.name == name) {
                    return Err(format!("line {line}: [{name}] is there twice"));
                }
                tables.push(Table {
                    name,
                    entries: Vec::new(),
                    line,
                });
                about.clear();
            }
            _ => {
                let key = reader.key()?;
                reader.expect('=')?;
                let value = reader.value()?;
                reader.end()?;
                let entries = &mut tables.last_mut().ok_or("no table")?.entries;
                if entries.iter().any(|e| e.key == key) {
                    return Err(format!("line {line}: {key} is there twice"));
                }
                entries.push(Entry {
                    key,
                    value,
                    about: std::mem::take(&mut about),
                    line,
                });
            }
        }
    }
    Ok(tables)
}

struct Reader<'a> {
    rest: &'a str,
    line: usize,
}

impl<'a> Reader<'a> {
    fn peek(&self) -> Option<char> {
        self.rest.chars().next()
    }

    fn next(&mut self) -> Option<char> {
        let mut chars = self.rest.chars();
        let c = chars.next()?;
        self.rest = chars.as_str();
        self.line += usize::from(c == '\n');
        Some(c)
    }

    fn fail<T>(&self, what: &str) -> Result<T, String> {
        let found = match self.peek() {
            None => "the end of the file".to_owned(),
            Some('\n') => "the end of the line".to_owned(),
            Some(c) => format!("{c:?}"),
        };
        Err(format!("line {}: {what}, not {found}", self.line))
    }

    /// The rest of a line that starts with `#`, without it.
    fn comment(&mut self) -> &'a str {
        let end = self.rest.find('\n').unwrap_or(self.rest.len());
        let (comment, rest) = self.rest.split_at(end);
        self.rest = rest;
        comment[1..].trim_end()
    }

    fn spaces(&mut self) {
        while matches!(self.peek(), Some(' ' | '\t' | '\r')) {
            self.next();
        }
    }

    /// Spaces, line ends and comments, as there can be between a list's values.
    fn gap(&mut self) {
        loop {
            match self.peek() {
                Some(' ' | '\t' | '\r' | '\n') => _ = self.next(),
                Some('#') => _ = self.comment(),
                _ => return,
            }
        }
    }

    fn expect(&mut self, c: char) -> Result<(), String> {
        self.spaces();
        if self.peek() != Some(c) {
            return self.fail(&format!("expected {c:?}"));
        }
        self.next();
        Ok(())
    }

    /// The end of a line, with nothing on it but a comment.
    fn end(&mut self) -> Result<(), String> {
        self.spaces();
        if self.peek() == Some('#') {
            self.comment();
        }
        match self.peek() {
            None => Ok(()),
            Some('\n') => {
                self.next();
                Ok(())
            }
            _ => self.fail("expected the end of the line"),
        }
    }

    fn key(&mut self) -> Result<String, String> {
        self.spaces();
        let end = self
            .rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
            .unwrap_or(self.rest.len());
        if end == 0 {
            return self.fail("expected a name of letters, digits, '-' and '_'");
        }
        let (key, rest) = self.rest.split_at(end);
        self.rest = rest;
        Ok(key.to_owned())
    }

    fn value(&mut self) -> Result<Value, String> {
        self.spaces();
        match self.peek() {
            Some('"' | '\'') => self.text().map(Value::Text),
            Some('[') => {
                self.next();
                let mut list = Vec::new();
                loop {
                    self.gap();
                    if self.peek() == Some(']') {
                        break;
                    }
                    list.push(self.text()?);
                    self.gap();
                    match self.peek() {
                        Some(',') => _ = self.next(),
                        Some(']') => break,
                        _ => return self.fail("expected ',' or ']'"),
                    }
                }
                self.next();
                Ok(Value::List(list))
            }
            _ => {
                for (word, value) in [("true", true), ("false", false)] {
                    if let Some(rest) = self.rest.strip_prefix(word) {
                        self.rest = rest;
                        return Ok(Value::Bool(value));
                    }
                }
                self.fail("expected text in quotes, a list of it, true or false")
            }
        }
    }

    fn text(&mut self) -> Result<String, String> {
        let Some(quote @ ('"' | '\'')) = self.peek() else {
            return self.fail("expected text in quotes");
        };
        self.next();
        let mut text = String::new();
        loop {
            match self.peek() {
                None | Some('\n') => return self.fail(&format!("expected {quote}")),
                Some(c) if c == quote => {
                    self.next();
                    return Ok(text);
                }
                Some('\\') if quote == '"' => {
                    self.next();
                    let c = match self.peek() {
                        Some(c @ ('"' | '\\')) => c,
                        Some('n') => '\n',
                        Some('t') => '\t',
                        _ => return self.fail("expected \\\", \\\\, \\n or \\t"),
                    };
                    text.push(c);
                    self.next();
                }
                Some(c) => {
                    text.push(c);
                    self.next();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_its_tables() {
        let tables = read(
            "# Not about it.\n\n# What it needs,\n# all of it.\nfeatures = [\n  \"bind\", # values\n  'im',\n]\nto = \"a \\\"b\\\"\"\n\n[csharp] # C#\r\nextras = []\r\n\
             on = true\r\n[lua]\n",
        )
        .unwrap();
        let names: Vec<_> = tables.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, ["", "csharp", "lua"]);
        let top = &tables[0].entries;
        assert_eq!(top[0].value, Value::List(vec!["bind".into(), "im".into()]));
        assert_eq!(top[0].about, ["What it needs,", "all of it."]);
        assert_eq!((top[1].key.as_str(), top[1].line), ("to", 9));
        assert_eq!(top[1].value, Value::Text("a \"b\"".into()));
        assert_eq!(tables[1].entries[0].value, Value::List(Vec::new()));
        assert_eq!(tables[1].entries[1].value, Value::Bool(true));
        assert!(tables[2].entries.is_empty());
    }

    #[test]
    fn a_mistake_is_told_with_its_line() {
        for (text, says) in [
            (
                "a = 1",
                "line 1: expected text in quotes, a list of it, true or false, not '1'",
            ),
            ("\na = \"b", "line 2: expected \", not the end of the file"),
            ("a = [\"b\" \"c\"]", "line 1: expected ',' or ']', not '\"'"),
            (
                "a = [\"b\",\n\n",
                "line 3: expected text in quotes, not the end of the file",
            ),
            ("a \"b\"", "line 1: expected '=', not '\"'"),
            ("a = true b = true", "line 1: expected the end of the line, not 'b'"),
            ("[a]\n[a]", "line 2: [a] is there twice"),
            ("a = true\na = true", "line 2: a is there twice"),
            (
                "[[a]]",
                "line 1: expected a name of letters, digits, '-' and '_', not '['",
            ),
        ] {
            assert_eq!(read(text).unwrap_err(), says, "{text}");
        }
    }
}
