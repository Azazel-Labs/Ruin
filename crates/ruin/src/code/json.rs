//! Reads JSON as VS Code writes its files: with comments, and with a comma after the last of a list.

use super::plist;

/// A value of a JSON file.
#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Number(f64),
    Text(String),
    List(Vec<Json>),
    /// In the file's order, as some of VS Code's files mean it.
    Map(Vec<(String, Json)>),
}

/// How deep lists and maps may be in each other.
const DEEPEST: usize = 256;

impl Json {
    /// Reads a file, or says what's wrong and on which line. One that's a property list is read as the JSON it would be.
    pub fn read(text: &str) -> Result<Json, String> {
        if plist::is_xml(text) {
            return plist::read(text);
        }
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let mut r = Reader { text, at: 0, depth: 0 };
        let whole = r.value().and_then(|value| match r.peek()? {
            None => Ok(value),
            Some(c) => Err(format!("`{c}` is after the end")),
        });
        whole.map_err(|problem| {
            let line = text[..r.at].matches('\n').count() + 1;
            format!("line {line}: {problem}")
        })
    }

    /// The value with this name, in a map.
    pub fn get(&self, name: &str) -> Option<&Json> {
        self.map().iter().rev().find(|(n, _)| n == name).map(|(_, v)| v)
    }

    pub fn text(&self) -> Option<&str> {
        match self {
            Json::Text(t) => Some(t),
            _ => None,
        }
    }

    /// The text with this name, in a map.
    pub fn text_of(&self, name: &str) -> Option<&str> {
        self.get(name)?.text()
    }

    /// A list's values; none for anything else.
    pub fn list(&self) -> &[Json] {
        match self {
            Json::List(all) => all,
            _ => &[],
        }
    }

    /// A map's names and values; none for anything else.
    pub fn map(&self) -> &[(String, Json)] {
        match self {
            Json::Map(all) => all,
            _ => &[],
        }
    }
}

struct Reader<'a> {
    text: &'a str,
    at: usize,
    depth: usize,
}

impl Reader<'_> {
    /// The next character that isn't a space or in a comment.
    fn peek(&mut self) -> Result<Option<char>, String> {
        loop {
            let rest = &self.text[self.at..];
            let trimmed = rest.trim_start();
            self.at += rest.len() - trimmed.len();
            if trimmed.starts_with("//") {
                self.at += trimmed.find('\n').unwrap_or(trimmed.len());
            } else if trimmed.starts_with("/*") {
                self.at += trimmed.find("*/").ok_or("a comment has no end")? + 2;
            } else {
                return Ok(trimmed.chars().next());
            }
        }
    }

    fn eat(&mut self, c: char) -> Result<bool, String> {
        let is = self.peek()? == Some(c);
        if is {
            self.at += c.len_utf8();
        }
        Ok(is)
    }

    fn value(&mut self) -> Result<Json, String> {
        self.depth += 1;
        if self.depth > DEEPEST {
            return Err(format!("it's more than {DEEPEST} deep"));
        }
        let value = match self.peek()?.ok_or("a value is missing at the end")? {
            '{' => self.map()?,
            '[' => self.list()?,
            '"' => Json::Text(self.string()?),
            _ => self.word()?,
        };
        self.depth -= 1;
        Ok(value)
    }

    fn map(&mut self) -> Result<Json, String> {
        self.at += 1;
        let mut all = Vec::new();
        while !self.eat('}')? {
            if self.peek()? != Some('"') {
                return Err("a name in quotes is missing".to_owned());
            }
            let name = self.string()?;
            if !self.eat(':')? {
                return Err(format!("`{name}` has no `:` after it"));
            }
            all.push((name, self.value()?));
            if !self.eat(',')? && self.peek()? != Some('}') {
                return Err("a `,` or `}` is missing".to_owned());
            }
        }
        Ok(Json::Map(all))
    }

    fn list(&mut self) -> Result<Json, String> {
        self.at += 1;
        let mut all = Vec::new();
        while !self.eat(']')? {
            all.push(self.value()?);
            if !self.eat(',')? && self.peek()? != Some(']') {
                return Err("a `,` or `]` is missing".to_owned());
            }
        }
        Ok(Json::List(all))
    }

    /// `true`, `false`, `null` or a number.
    fn word(&mut self) -> Result<Json, String> {
        let rest = &self.text[self.at..];
        let end = rest
            .find(|c: char| !c.is_ascii_alphanumeric() && !matches!(c, '-' | '+' | '.'))
            .unwrap_or(rest.len());
        let word = &rest[..end];
        let value = match word {
            "true" => Json::Bool(true),
            "false" => Json::Bool(false),
            "null" => Json::Null,
            _ if word.starts_with(|c: char| c == '-' || c.is_ascii_digit()) => {
                Json::Number(word.parse().map_err(|_| format!("`{word}` isn't a number"))?)
            }
            _ => {
                let shown = if word.is_empty() {
                    rest.chars().take(1).collect()
                } else {
                    word.to_owned()
                };
                return Err(format!("`{shown}` isn't a value"));
            }
        };
        self.at += end;
        Ok(value)
    }

    fn string(&mut self) -> Result<String, String> {
        self.at += 1;
        let mut out = String::new();
        loop {
            let rest = &self.text[self.at..];
            let plain = rest.find(['"', '\\']).ok_or("a text has no `\"` at its end")?;
            out.push_str(&rest[..plain]);
            self.at += plain + 1;
            if rest.as_bytes()[plain] == b'"' {
                return Ok(out);
            }
            let c = self.text[self.at..].chars().next().ok_or("a text ends in a `\\`")?;
            self.at += c.len_utf8();
            out.push(match c {
                'n' => '\n',
                't' => '\t',
                'r' => '\r',
                'b' => '\x08',
                'f' => '\x0c',
                'u' => self.escaped()?,
                '"' | '\\' | '/' => c,
                _ => return Err(format!("`\\{c}` isn't an escape")),
            });
        }
    }

    /// The character of `\u12ab`, past its `u`, with the other half of a pair.
    fn escaped(&mut self) -> Result<char, String> {
        let first = self.unit()?;
        if (0xd800..0xdc00).contains(&first) && self.text[self.at..].starts_with("\\u") {
            let here = self.at;
            self.at += 2;
            let second = self.unit()?;
            if (0xdc00..0xe000).contains(&second) {
                let c = 0x1_0000 + ((first - 0xd800) << 10) + (second - 0xdc00);
                return Ok(char::from_u32(c).unwrap_or(char::REPLACEMENT_CHARACTER));
            }
            self.at = here;
        }
        Ok(char::from_u32(first).unwrap_or(char::REPLACEMENT_CHARACTER))
    }

    fn unit(&mut self) -> Result<u32, String> {
        let hex = self.text.get(self.at..self.at + 4).ok_or("a `\\u` needs 4 digits")?;
        self.at += 4;
        u32::from_str_radix(hex, 16).map_err(|_| format!("`\\u{hex}` isn't a character"))
    }
}

#[cfg(test)]
mod tests {
    use super::Json;

    #[test]
    fn reads_vs_codes_json() {
        let text = "\u{feff}{ // a comment\n \"a\": [1, -2.5e1, true, null,], /* and */ \"b\": \"\\u0041\\ud83d\\ude00\\n\", }";
        let json = Json::read(text).unwrap();
        assert_eq!(
            json.get("a").unwrap().list(),
            [Json::Number(1.0), Json::Number(-25.0), Json::Bool(true), Json::Null]
        );
        assert_eq!(json.text_of("b"), Some("A😀\n"));
    }

    #[test]
    fn says_what_is_wrong_and_where() {
        assert_eq!(
            Json::read("{\n\"a\" 1}").unwrap_err(),
            "line 2: `a` has no `:` after it"
        );
        assert_eq!(Json::read("[1 2]").unwrap_err(), "line 1: a `,` or `]` is missing");
        assert_eq!(Json::read("[nope]").unwrap_err(), "line 1: `nope` isn't a value");
        assert_eq!(Json::read("1 1").unwrap_err(), "line 1: `1` is after the end");
        assert!(Json::read(&"[".repeat(100_000)).is_err());
    }
}
