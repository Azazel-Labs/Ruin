//! Property lists, the XML that TextMate's own grammars and themes are in, read as the JSON that VS Code's are.

use super::json::Json;

/// How deep lists and maps may be in each other.
const DEEPEST: usize = 200;

/// Whether `text` is XML, as JSON never starts so.
pub(super) fn is_xml(text: &str) -> bool {
    text.trim_start_matches('\u{feff}').trim_start().starts_with('<')
}

/// Reads a property list.
pub(super) fn read(text: &str) -> Result<Json, String> {
    let mut reader = Reader { rest: text };
    loop {
        match reader.tag()? {
            Tag::Open("plist") => {}
            tag => return reader.value(tag, 0),
        }
    }
}

enum Tag<'a> {
    Open(&'a str),
    Close(&'a str),
    /// `<true/>`.
    Whole(&'a str),
}

struct Reader<'a> {
    rest: &'a str,
}

impl<'a> Reader<'a> {
    /// The next tag, past the text, comments and declarations before it.
    fn tag(&mut self) -> Result<Tag<'a>, String> {
        loop {
            let at = self.rest.find('<').ok_or("it ends too early")?;
            self.rest = &self.rest[at..];
            if self.rest.starts_with("<!--") {
                self.up_to("-->")?;
                continue;
            }
            let inner = &self.up_to(">")?[1..];
            if inner.starts_with(['?', '!']) {
                continue;
            }
            let name = |text: &'a str| text.split_whitespace().next().unwrap_or_default();
            return Ok(match (inner.strip_prefix('/'), inner.strip_suffix('/')) {
                (Some(inner), _) => Tag::Close(name(inner)),
                (None, Some(inner)) => Tag::Whole(name(inner)),
                (None, None) => Tag::Open(name(inner)),
            });
        }
    }

    /// The text before `end`, which is passed too.
    fn up_to(&mut self, end: &str) -> Result<&'a str, String> {
        let (before, after) = self
            .rest
            .split_once(end)
            .ok_or_else(|| format!("a `{end}` is missing"))?;
        self.rest = after;
        Ok(before)
    }

    /// The text in an element that has begun.
    fn text(&mut self, name: &str) -> Result<String, String> {
        let end = format!("</{name}>");
        let mut out = String::new();
        let mut rest = self.up_to(&end)?;
        while let Some(at) = rest.find(['&', '<']) {
            out.push_str(&rest[..at]);
            rest = &rest[at..];
            if let Some(inner) = rest.strip_prefix("<![CDATA[") {
                let (inner, after) = inner.split_once("]]>").ok_or("a `]]>` is missing")?;
                out.push_str(inner);
                rest = after;
            } else if let Some((c, after)) = rest.split_once(';').and_then(|(e, after)| Some((entity(e)?, after))) {
                out.push(c);
                rest = after;
            } else {
                return Err(format!("`{}` isn't text", rest.chars().take(10).collect::<String>()));
            }
        }
        out.push_str(rest);
        Ok(out)
    }

    fn value(&mut self, tag: Tag<'a>, depth: usize) -> Result<Json, String> {
        if depth > DEEPEST {
            return Err("its lists are too deep in each other".to_owned());
        }
        match tag {
            Tag::Whole("true") => Ok(Json::Bool(true)),
            Tag::Whole("false") => Ok(Json::Bool(false)),
            Tag::Whole("array") => Ok(Json::List(Vec::new())),
            Tag::Whole("dict") => Ok(Json::Map(Vec::new())),
            Tag::Whole("string") => Ok(Json::Text(String::new())),
            Tag::Open(name @ ("string" | "date" | "data")) => self.text(name).map(Json::Text),
            Tag::Open(name @ ("integer" | "real")) => {
                let text = self.text(name)?;
                let number = text.trim().parse().map_err(|_| format!("`{text}` isn't a number"))?;
                Ok(Json::Number(number))
            }
            Tag::Open("array") => {
                let mut all = Vec::new();
                loop {
                    match self.tag()? {
                        Tag::Close("array") => return Ok(Json::List(all)),
                        tag => all.push(self.value(tag, depth + 1)?),
                    }
                }
            }
            Tag::Open("dict") => {
                let mut all = Vec::new();
                loop {
                    let key = match self.tag()? {
                        Tag::Close("dict") => return Ok(Json::Map(all)),
                        Tag::Open("key") => self.text("key")?,
                        Tag::Open(name) | Tag::Close(name) | Tag::Whole(name) => {
                            return Err(format!("`{name}` is where a key should be"));
                        }
                    };
                    let tag = self.tag()?;
                    all.push((key, self.value(tag, depth + 1)?));
                }
            }
            Tag::Open(name) | Tag::Close(name) | Tag::Whole(name) => Err(format!("`{name}` isn't a kind of value")),
        }
    }
}

/// The character that `&amp` or `&#38` is, without its `;`.
fn entity(text: &str) -> Option<char> {
    Some(match text {
        "&amp" => '&',
        "&lt" => '<',
        "&gt" => '>',
        "&quot" => '"',
        "&apos" => '\'',
        _ => {
            let number = text.strip_prefix("&#")?;
            let code = match number.strip_prefix(['x', 'X']) {
                Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                None => number.parse().ok()?,
            };
            char::from_u32(code)?
        }
    })
}

#[cfg(test)]
mod tests {
    use super::read;
    use crate::code::json::Json;

    #[test]
    fn reads_a_property_list_as_json() {
        let text = r#"<?xml version="1.0" encoding="UTF-8"?>
            <!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
            <plist version="1.0"><dict>
                <!-- <key>not</key> -->
                <key>a&amp;b</key><string>x &lt;&#x41;&#66; <![CDATA[<&]]></string>
                <key>list</key><array><true/><integer>3</integer><string></string><dict/></array>
            </dict></plist>"#;
        let want = Json::read(r#"{"a&b": "x <AB <&", "list": [true, 3, "", {}]}"#).unwrap();
        assert_eq!(read(text).unwrap(), want);
        assert!(read("<plist><dict><string>a</string></dict></plist>").is_err());
        assert!(read("<plist><dict>").is_err());
        assert!(read(&"<array>".repeat(5000)).is_err());
    }
}
