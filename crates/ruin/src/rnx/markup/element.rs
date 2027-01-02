//! Elements and components, from `<` to their closing tag.

use std::ops::Range;

use super::text::{comment, entities, literal, said};
use super::{Compiler, Given, Kind, Mistake, Site, VOID, is_style};
use crate::rnx::events;
use crate::rnx::node::BUILT_IN;
use crate::rnx::types::Literal;

impl Compiler<'_> {
    /// An element, from its `<`.
    pub(super) fn element(&mut self) -> Result<(), Mistake> {
        let start = self.at;
        self.at += 1;
        if self.peek() == Some('/') {
            let len = self.through(0, ">");
            return self.mistake(start..self.at + len, "this closes an element that isn't open");
        }
        let tag = self.name(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | ':'));
        let span = start..self.at;
        if tag.is_empty() {
            // `<>…</>`: a list of what's in it.
            self.at += 1;
            self.write("::ruin::list(", start);
            self.children("", span)?;
            self.write(")", start);
            return Ok(());
        }
        // `Boat` or `parts::Meter` is a function, and `div` an element.
        let name = tag.rsplit("::").next().unwrap_or(&tag);
        let component = tag.contains("::") || name.starts_with(char::is_uppercase);
        let attrs = self.attrs(&tag, component)?;
        let closed = self.rest().starts_with("/>");
        self.at += if closed { 2 } else { 1 };
        let mut site = Site {
            tag: tag.as_str().into(),
            kind: if component { Kind::Component } else { Kind::Element },
            fixed: vec![],
            given: vec![],
            written: vec![],
            key: None,
            file: self.file.into(),
            line: self.line(start) as u32,
            column: self.text[..start].chars().rev().take_while(|&c| c != '\n').count() as u32 + 1,
            function: self.function.as_str().into(),
            styled_by: None,
        };
        let call = if component { "component" } else { "element" };
        self.write(&format!("::ruin::{call}({}, ", self.found.sites.len()), start);
        if component {
            let is_ours = BUILT_IN.contains(&&*tag);
            self.write(if is_ours { "()" } else { &tag }, start + 1);
            self.write(", ", start);
        }
        self.write("[", start);
        // What a spread has can be instead of what's before it, and then nothing is the same every time.
        let spreads = attrs.iter().any(|a| matches!(a.value, Value::Spread(..)));
        for a in attrs {
            let kind = match &a.value {
                Value::Text(text) if a.name != "key" && !component && !spreads => {
                    site.fixed.push((a.name.as_str().into(), text.as_str().into()));
                    continue;
                }
                Value::Nothing => Given::Bare,
                Value::Text(_) => Given::Text,
                Value::Code(..) => Given::Code,
                Value::Spread(..) => Given::Spread,
            };
            if a.name == "key" {
                site.key = Some(site.given.len());
            }
            self.splice(&a.value);
            self.write(", ", a.span.start);
            if let Some(name) = a.name.strip_prefix("bind:") {
                let Value::Code(code, _) = &a.value else { unreachable!() };
                // A hole includes its outer braces. Only a checked field
                // path is repeated as the destination of an assignment.
                let path = code[1..code.len() - 1].trim();
                site.given.push((name.into(), Given::Code));
                let arg = if path.starts_with("edit.") { "change" } else { "edit" };
                self.write(&format!("|{arg}| {path} = {arg}.value, "), a.span.start);
            }
            site.given.push((a.name.as_str().into(), kind));
            if component {
                let literal = match &a.value {
                    Value::Nothing => Some(Literal::Bool(true)),
                    Value::Text(text) => Some(Literal::Text(text.clone())),
                    Value::Code(code, _) => Literal::of(&code[1..code.len() - 1]),
                    Value::Spread(..) => None,
                };
                site.written.push((a.span.clone(), literal));
            }
        }
        self.write("], ", start);
        self.found.sites.push(site);
        if closed || (!component && VOID.contains(&tag.as_str())) {
            self.write("[]", start);
        } else {
            self.children(&tag, span)?;
        }
        self.write(")", start);
        Ok(())
    }

    pub(super) fn name(&mut self, is_in: impl Fn(char) -> bool) -> String {
        let rest = self.rest();
        let name = rest[..rest.find(|c| !is_in(c)).unwrap_or(rest.len())].to_owned();
        self.at += name.len();
        name
    }

    pub(super) fn space(&mut self) {
        let rest = self.rest();
        self.at += rest.len() - rest.trim_start().len();
    }

    /// The attributes of `<tag`, up to its `>` or `/>`.
    fn attrs(&mut self, tag: &str, component: bool) -> Result<Vec<Attr>, Mistake> {
        let start = self.at - tag.len() - 1;
        let mut attrs: Vec<Attr> = vec![];
        loop {
            self.space();
            let at = self.at;
            let rest = self.rest();
            if rest.starts_with("//") {
                self.at += rest.find('\n').unwrap_or(rest.len());
                continue;
            }
            if let Some(comment) = rest.strip_prefix("/*") {
                let Some(end) = comment.find("*/") else {
                    return self.mistake(at..at + 2, "this comment is never closed");
                };
                self.at += end + 4;
                continue;
            }
            if rest.starts_with('>') || rest.starts_with("/>") {
                return Ok(attrs);
            }
            if rest.is_empty() {
                return self.mistake(
                    start..start + 1 + tag.len(),
                    format!("the tag of this `<{tag}>` has no `>`"),
                );
            }
            if rest.starts_with('{') {
                attrs.push(self.spread(tag)?);
                continue;
            }
            let name = self.name(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | ':'));
            if name.is_empty() {
                let c = self.peek().unwrap_or_default();
                return self.mistake(at..at + c.len_utf8(), format!("`{c}` isn't an attribute of `<{tag}>`"));
            }
            let span = at..self.at;
            let handler = !component && name.starts_with("on");
            // An HTML component's, or one the app emits, which has a `-` in its name.
            let emitted = name
                .strip_prefix("on:")
                .is_some_and(|n| !n.is_empty() && (tag.contains('-') || n.contains('-')));
            if handler && !emitted && !events::NAMES.contains(&name.as_str()) {
                return Err(Mistake {
                    span,
                    message: format!("there's no `{name}`"),
                    help: Some(events::instead(&name)),
                });
            }
            if !component && let Some((_, html)) = REACTS.iter().find(|(react, _)| *react == name) {
                return Err(Mistake {
                    span,
                    message: format!("there's no `{name}`"),
                    help: Some(format!("it's `{html}`, as HTML has it")),
                });
            }
            let key = name.strip_prefix("bind:").unwrap_or(&name);
            if attrs
                .iter()
                .any(|a| a.name.strip_prefix("bind:").unwrap_or(&a.name) == key)
            {
                return self.mistake(span, format!("`<{tag}>` has `{name}` already"));
            }
            let value = if !self.rest().starts_with('=') {
                Value::Nothing
            } else {
                self.at += 1;
                match self.peek() {
                    Some(q @ ('"' | '\'')) => {
                        let len = self.rest()[1..].find(q);
                        let Some(len) = len else {
                            return self.mistake(self.at..self.at + 1, "this text is never closed");
                        };
                        let text = entities(&self.text[self.at + 1..self.at + 1 + len]);
                        self.at += len + 2;
                        Value::Text(text)
                    }
                    // Its code is written later, where the call has it.
                    Some('{') => {
                        let from = self.out.code.len();
                        let pieces = self.out.map.len();
                        self.hole()?;
                        let code = self.out.code.split_off(from);
                        let map = self.out.map.split_off(pieces);
                        Value::Code(code, map.into_iter().map(|(o, s, c)| (o - from, s, c)).collect())
                    }
                    _ => {
                        return self.mistake(
                            at..self.at,
                            format!("`{name}` is given as `{name}=\"text\"` or `{name}={{code}}`"),
                        );
                    }
                }
            };
            if handler && !matches!(value, Value::Code(..)) {
                return self.mistake(span, format!("`{name}` takes a function: `{name}={{|| …}}`"));
            }
            if name.starts_with("bind:") {
                let valid = matches!(&value, Value::Code(code, _) if {
                    let path = code[1..code.len()-1].trim();
                    path.contains('.') && path.split('.').all(ruin::bind::Model::is_name)
                });
                if component || !tag.contains('-') || !ruin::bind::Model::is_name(key) || key == "key" || !valid {
                    return self.mistake(
                        span,
                        "bind an HTML component input to a field, as in `bind:value={ui.volume}`",
                    );
                }
            }
            // `<input disabled>` has it as HTML does, and `<Boat docked/>` is told `true`.
            let value = match value {
                Value::Nothing if !component => Value::Text(String::new()),
                value => value,
            };
            attrs.push(Attr {
                name,
                value,
                span: at..self.at,
            });
        }
    }

    /// `{..props}`, from its `{`: each field of an object as an attribute. JSX's three dots do the same.
    fn spread(&mut self, tag: &str) -> Result<Attr, Mistake> {
        let open = self.at;
        self.at += 1;
        self.space();
        let dots = self.rest().len() - self.rest().trim_start_matches('.').len();
        if !matches!(dots, 2 | 3) {
            let name = self.rest().split('}').next().unwrap_or_default().trim().to_owned();
            let help = if name.starts_with("/*") {
                "a comment needs no braces here".to_owned()
            } else {
                format!("give an attribute by its name: `{name}={{{name}}}`")
            };
            return Err(Mistake {
                span: open..open + 1,
                message: format!("code among the attributes of `<{tag}>` is a spread, `{{..props}}`"),
                help: Some(help),
            });
        }
        self.at += dots;
        let (from, pieces) = (self.out.code.len(), self.out.map.len());
        self.write("{", open);
        self.code(Some(open))?;
        self.write("}", self.at);
        self.at += 1;
        let code = self.out.code.split_off(from);
        let map = self.out.map.split_off(pieces);
        Ok(Attr {
            name: String::new(),
            value: Value::Spread(code, map.into_iter().map(|(o, s, c)| (o - from, s, c)).collect()),
            span: open..self.at,
        })
    }

    /// Writes an attribute's value as code.
    fn splice(&mut self, value: &Value) {
        let start = self.out.code.len();
        match value {
            Value::Nothing => self.write("true", self.at),
            Value::Text(text) => self.write(&literal(text), self.at),
            Value::Code(code, map) | Value::Spread(code, map) => {
                self.out.code.push_str(code);
                self.out.map.extend(map.iter().map(|&(o, s, c)| (o + start, s, c)));
            }
        }
    }

    /// What's in `<tag>`, as a list, and its closing tag. `opened` is where its tag starts and the name ends.
    fn children(&mut self, tag: &str, opened: Range<usize>) -> Result<(), Mistake> {
        self.write("[", opened.start);
        loop {
            let from = self.at;
            let rest = self.rest();
            let len = rest.find(['<', '{', '}']).unwrap_or(rest.len());
            if let Some(i) = comment(&rest[..len]) {
                return Err(Mistake {
                    span: from + i..from + i + 2,
                    message: "this comment would be on the page".into(),
                    help: Some("between tags a comment is `<!-- … -->`".into()),
                });
            }
            let text = said(&rest[..len]);
            self.at += len;
            if !text.is_empty() {
                self.write(&literal(&entities(&text)), from);
                self.write(", ", from);
            }
            let at = self.at;
            let rest = self.rest();
            if rest.is_empty() {
                return self.mistake(opened, format!("this `<{tag}>` is never closed"));
            } else if rest.starts_with("<!--") {
                self.at += self.through(4, "-->");
            } else if is_style(rest) {
                self.style()?;
            } else if rest.starts_with("</") {
                self.at += 2;
                let name = self.name(|c| c != '>' && c != '<' && c != '\n');
                if name.trim() != tag || self.peek() != Some('>') {
                    let line = self.line(opened.start);
                    let end = self.at + usize::from(self.peek() == Some('>'));
                    return self.mistake(
                        at..end,
                        format!("`</{}>` doesn't close the `<{tag}>` of line {line}", name.trim()),
                    );
                }
                self.at += 1;
                self.write("]", at);
                return Ok(());
            } else if let Some(tag) = rest.strip_prefix('<') {
                if !tag.starts_with(|c: char| c.is_ascii_alphabetic() || c == '>') {
                    return Err(Mistake {
                        span: at..at + 1,
                        message: "this `<` doesn't start an element".into(),
                        help: Some("write `&lt;` for the character".into()),
                    });
                }
                self.element()?;
                self.write(", ", at);
            } else if rest.starts_with('{') {
                self.hole()?;
                self.write(", ", at);
            } else if !rest.split("fn ").next().unwrap_or(rest).contains(&format!("</{tag}>")) {
                // It's the function's own, most likely.
                return self.mistake(opened, format!("this `<{tag}>` is never closed"));
            } else {
                return Err(Mistake {
                    span: at..at + 1,
                    message: "this `}` closes nothing".into(),
                    help: Some("write `{\"}\"}` for the character".into()),
                });
            }
        }
    }

    /// `<style>` and its CSS, from its `<`. It goes to a style sheet: the page's, or that of the component it's in.
    pub(super) fn style(&mut self) -> Result<(), Mistake> {
        let start = self.at;
        self.at += "<style".len();
        self.space();
        if self.peek() != Some('>') {
            let whose = if self.inside {
                "this component"
            } else {
                "the whole page"
            };
            return Err(Mistake {
                span: start..start + "<style".len(),
                message: "a `<style>` here takes no attributes".into(),
                help: Some(format!("its rules are for {whose}, and `@media` in them says when")),
            });
        }
        self.at += 1;
        let Some(len) = self.rest().find("</style>") else {
            return self.mistake(start..start + 6, "this `<style>` is never closed");
        };
        let function = self.inside.then(|| self.function.clone());
        self.styles.push((function, self.at..self.at + len));
        self.at += len + "</style>".len();
        Ok(())
    }
}

struct Attr {
    name: String,
    value: Value,
    span: Range<usize>,
}

enum Value {
    /// `<Boat docked/>`
    Nothing,
    Text(String),
    /// Code that's written already, and its part of the map.
    Code(String, Vec<(usize, usize, bool)>),
    /// `{..code}`
    Spread(String, Vec<(usize, usize, bool)>),
}

/// What React calls an attribute, and HTML's own name for it.
const REACTS: [(&str, &str); 6] = [
    ("className", "class"),
    ("htmlFor", "for"),
    ("tabIndex", "tabindex"),
    ("readOnly", "readonly"),
    ("maxLength", "maxlength"),
    ("autoFocus", "autofocus"),
];
