//! The compile step: Rune with HTML and CSS in it, to plain Rune.
//!
//! An element becomes a call, and other code is copied as it is:
//!
//! ```text
//! <li class="boat" key={b.id}>Aboard: {b.crew}</li>
//! ::ruin::element(4, [{b.id}], ["Aboard: ", {b.crew}])
//! ```
//!
//! One thing is different: an `if` without an `else` is what its block is, where Rune would throw that away, so that
//! `{if boat.is_out { <Meter value={boat.done}/> }}` shows something.
//!
//! What never changes from one run to the next (the tag, the names of attributes, where it's written) is in a table of
//! [`Site`]s, which the first argument is an index of. [`Compiled::place`] says where in the author's file a piece of
//! the output came from, so that an error of Rune's can point there.

use std::ops::Range;

/// An element, as it's written.
#[derive(Debug, Clone, PartialEq)]
pub struct Site {
    pub tag: String,
    /// This tag uses one of the page's HTML definitions.
    pub template: bool,
    /// Its attributes that are the same every time.
    pub fixed: Vec<(String, String)>,
    /// The names of those with an expression, in the order the call has their values.
    pub given: Vec<String>,
    /// Which of `given` is the `key`.
    pub key: Option<usize>,
    pub file: String,
    /// One-based, and in characters.
    pub line: u32,
    pub column: u32,
    /// The function it's in.
    pub function: String,
}

/// Something wrong in the markup, at `span` of the file.
#[derive(Debug, Clone, PartialEq)]
pub struct Mistake {
    pub span: Range<usize>,
    pub message: String,
    pub help: Option<String>,
}

#[derive(Debug, Default)]
pub struct Compiled {
    pub code: String,
    /// What the file's `<style>`s say, each rule on the line and in the column it's written at.
    pub css: String,
    /// Where each piece of `code` came from: where it starts, where that is in the file, and whether it was copied.
    map: Vec<(usize, usize, bool)>,
}

impl Compiled {
    /// Where in the author's file the piece `span` of [`Compiled::code`] is.
    pub fn place(&self, span: Range<usize>) -> Range<usize> {
        let at = |offset: usize| {
            let i = self.map.partition_point(|m| m.0 <= offset);
            let (out, source, copied) = self.map[i.saturating_sub(1)];
            (if copied { source + offset - out } else { source }, copied)
        };
        if self.map.is_empty() {
            return 0..0;
        }
        let (start, _) = at(span.start);
        let (last, copied) = at(span.end.saturating_sub(1).max(span.start));
        start..(if copied { last + 1 } else { last }).max(start + 1)
    }
}

/// The attributes that take a function: the events they're for are in `ui.rs`.
pub const HANDLERS: [&str; 6] = ["onclick", "oninput", "onsubmit", "onfocus", "onclose", "onanimationend"];
/// Elements that have nothing in them, and no closing tag.
const VOID: [&str; 5] = ["br", "hr", "img", "input", "wbr"];

/// Compiles `text`, the file named `file`. Its elements are added to `sites`, which all files of a UI share.
pub fn compile(file: &str, text: &str, sites: &mut Vec<Site>) -> Result<Compiled, Mistake> {
    let mut c = Compiler {
        file,
        text,
        at: 0,
        out: Compiled::default(),
        css: vec![],
        sites,
        function: String::new(),
    };
    c.code(None)?;
    let mut from = 0;
    for style in std::mem::take(&mut c.css) {
        blank(&text[from..style.start], &mut c.out.css);
        c.out.css.push_str(&text[style.clone()]);
        from = style.end;
    }
    Ok(c.out)
}

/// `text` as spaces, its lines kept.
fn blank(text: &str, out: &mut String) {
    out.extend(text.chars().map(|c| if c == '\n' { '\n' } else { ' ' }));
}

struct Compiler<'a> {
    file: &'a str,
    text: &'a str,
    at: usize,
    out: Compiled,
    css: Vec<Range<usize>>,
    sites: &'a mut Vec<Site>,
    function: String,
}

/// What came before the place the compiler is at: whether a `<` there is an element or less-than.
#[derive(Clone, Copy, PartialEq)]
enum Before {
    /// An operator, an opening bracket, a comma, `return`: a value comes next.
    Operator,
    /// `::`, which `<` follows in `collect::<Vec>()`.
    Path,
    /// A name, a literal, `)` or `]`: an operator comes next.
    Value,
    /// `}`: a block's end, which a value can follow.
    Block,
}

impl<'a> Compiler<'a> {
    fn rest(&self) -> &'a str {
        &self.text[self.at..]
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn mistake<T>(&self, span: Range<usize>, message: impl Into<String>) -> Result<T, Mistake> {
        Err(Mistake {
            span,
            message: message.into(),
            help: None,
        })
    }

    /// Copies the next `len` bytes.
    fn copy(&mut self, len: usize) {
        if len > 0 {
            self.out.map.push((self.out.code.len(), self.at, true));
            self.out.code.push_str(&self.text[self.at..self.at + len]);
            self.at += len;
        }
    }

    /// Writes `code` that stands for what's at `source`.
    fn write(&mut self, code: &str, source: usize) {
        self.out.map.push((self.out.code.len(), source, false));
        self.out.code.push_str(code);
    }

    /// How much of the rest is before `end` and with it, or all of it when it isn't there.
    fn through(&self, skip: usize, end: &str) -> usize {
        let rest = self.rest();
        rest[skip..].find(end).map_or(rest.len(), |i| skip + i + end.len())
    }

    /// Code, up to the `}` that closes the one opened at `open`, which it leaves, or to the end of the file. Returns
    /// where in the output the last block in it is, when nothing comes after that.
    fn code(&mut self, open: Option<usize>) -> Result<Option<Range<usize>>, Mistake> {
        let mut brackets: Vec<(char, usize, usize)> = vec![];
        let mut before = Before::Operator;
        let mut last_block = None;
        // How deep in brackets an `if` is whose block is still to come, and then where the block starts.
        let mut condition = None;
        let mut then = vec![];
        while let Some(c) = self.peek() {
            let rest = self.rest();
            if c.is_whitespace() {
                self.copy(c.len_utf8());
                continue;
            }
            if rest.starts_with("//") {
                let len = rest.find('\n').unwrap_or(rest.len());
                self.copy(len);
                continue;
            }
            if rest.starts_with("/*") {
                self.copy(self.through(2, "*/"));
                continue;
            }
            if c == '}' && brackets.is_empty() && open.is_some() {
                return Ok(last_block);
            }
            last_block = None;
            match c {
                '"' => {
                    self.copy(quoted(rest, '"'));
                    before = Before::Value;
                }
                '`' => {
                    self.template()?;
                    before = Before::Value;
                }
                // A character, or a loop's label.
                '\'' => {
                    let mut chars = rest[1..].chars();
                    let first = chars.next();
                    let character = first == Some('\\') || chars.next() == Some('\'');
                    self.copy(if character { quoted(rest, '\'') } else { 1 });
                    before = Before::Value;
                }
                '(' | '[' | '{' => {
                    if c == '{' && condition == Some(brackets.len()) && !self.text[..self.at].ends_with('#') {
                        condition = None;
                        then.push(self.at);
                    }
                    brackets.push((c, self.at, self.out.code.len()));
                    self.copy(1);
                    before = Before::Operator;
                }
                ')' | ']' | '}' => {
                    let opened = brackets.pop();
                    match opened {
                        Some(('(', ..)) if c == ')' => {}
                        Some(('[', ..)) if c == ']' => {}
                        Some(('{', ..)) if c == '}' => {}
                        Some((o, at, _)) => {
                            let line = self.line(at);
                            return self.mistake(
                                self.at..self.at + 1,
                                format!("`{c}` doesn't close the `{o}` of line {line}"),
                            );
                        }
                        None => return self.mistake(self.at..self.at + 1, format!("this `{c}` closes nothing")),
                    }
                    self.copy(1);
                    if let Some(('{', at, start)) = opened {
                        if then.last() == Some(&at) {
                            then.pop();
                            if !self.is_else_next() {
                                self.write(" else {}", self.at - 1);
                            }
                        }
                        before = Before::Block;
                        if brackets.is_empty() {
                            last_block = Some(start..self.out.code.len());
                        }
                    } else {
                        before = Before::Value;
                    }
                }
                '<' if self.is_element(before) => {
                    self.element()?;
                    before = Before::Value;
                }
                c if c.is_alphanumeric() || c == '_' => {
                    let len = rest
                        .find(|c: char| !c.is_alphanumeric() && c != '_')
                        .unwrap_or(rest.len());
                    let word = &rest[..len];
                    before = match word {
                        "return" | "else" | "in" | "if" | "while" | "match" | "break" | "yield" => Before::Operator,
                        _ => Before::Value,
                    };
                    if word == "if" {
                        condition = Some(brackets.len());
                    }
                    if word == "fn" {
                        let name = rest[len..].trim_start();
                        let end = name
                            .find(|c: char| !c.is_alphanumeric() && c != '_')
                            .unwrap_or(name.len());
                        self.function = name[..end].to_owned();
                    }
                    self.copy(len);
                }
                ':' if rest.starts_with("::") => {
                    self.copy(2);
                    before = Before::Path;
                }
                // That `if` was a `match` arm's, which has no block.
                '=' if rest.starts_with("=>") => {
                    condition = None;
                    self.copy(2);
                    before = Before::Operator;
                }
                // `result?` is a value still.
                '?' => self.copy(1),
                _ => {
                    self.copy(c.len_utf8());
                    before = Before::Operator;
                }
            }
        }
        if let Some((c, at, _)) = brackets.pop() {
            return self.mistake(at..at + 1, format!("this `{c}` is never closed"));
        }
        match open {
            Some(at) => self.mistake(at..at + 1, "this `{` is never closed"),
            None => Ok(None),
        }
    }

    /// Whether `else` is next, after comments.
    fn is_else_next(&self) -> bool {
        let mut rest = self.rest().trim_start();
        loop {
            let len = if rest.starts_with("//") {
                rest.find('\n').unwrap_or(rest.len())
            } else if rest.starts_with("/*") {
                rest.find("*/").map_or(rest.len(), |i| i + 2)
            } else {
                let after = rest.strip_prefix("else");
                return after.is_some_and(|a| !a.starts_with(|c: char| c.is_alphanumeric() || c == '_'));
            };
            rest = rest[len..].trim_start();
        }
    }

    fn is_element(&self, before: Before) -> bool {
        let next = self.rest()[1..].chars().next();
        let tag = next.is_some_and(|c| c.is_ascii_alphabetic() || c == '>' || c == '/');
        tag && matches!(before, Before::Operator | Before::Block)
    }

    fn line(&self, at: usize) -> usize {
        self.text[..at].matches('\n').count() + 1
    }

    /// `` `a ${template}` ``, whose code can have elements in it like any other.
    fn template(&mut self) -> Result<(), Mistake> {
        let start = self.at;
        self.copy(1);
        while let Some(c) = self.peek() {
            if c == '\\' {
                let next = self.rest()[1..].chars().next().map_or(0, char::len_utf8);
                self.copy(1 + next);
            } else if self.rest().starts_with("${") {
                let open = self.at + 1;
                self.copy(2);
                self.code(Some(open))?;
                self.copy(1);
            } else {
                self.copy(c.len_utf8());
                if c == '`' {
                    return Ok(());
                }
            }
        }
        self.mistake(start..start + 1, "this text is never closed")
    }

    /// `{code}` as a value of an element, from its `{`: a block, or for a loop the list of what its body made.
    fn hole(&mut self) -> Result<(), Mistake> {
        let open = self.at;
        let rest = self.rest()[1..].trim_start();
        let is_loop = rest.starts_with("for") && rest[3..].starts_with(char::is_whitespace);
        self.copy(1);
        if is_loop {
            self.write(" let made = []; ", open);
        }
        let body = self.code(Some(open))?;
        if is_loop {
            let Some(body) = body else {
                return self.mistake(
                    open..self.at + 1,
                    "a loop here ends with its block: `{for x in list { … }}`",
                );
            };
            // `{ body }` to `{ made.push({ body }); }`
            self.insert(body.end, "); }");
            self.insert(body.start, "{ made.push(");
            self.write(" made ", self.at);
        }
        self.copy(1);
        Ok(())
    }

    /// Puts `code` into what's written already, at `at`, where a piece starts or ends.
    fn insert(&mut self, at: usize, code: &str) {
        self.out.code.insert_str(at, code);
        let i = self.out.map.partition_point(|m| m.0 < at);
        let source = self.out.map.get(i).map_or(self.at, |m| m.1);
        for m in &mut self.out.map[i..] {
            m.0 += code.len();
        }
        self.out.map.insert(i, (at, source, false));
    }

    /// An element, from its `<`.
    fn element(&mut self) -> Result<(), Mistake> {
        let start = self.at;
        self.at += 1;
        if self.peek() == Some('/') {
            let len = self.through(0, ">");
            return self.mistake(start..self.at + len, "this closes an element that isn't open");
        }
        let tag = self.name(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | ':'));
        let span = start..self.at;
        if tag == "style" {
            return self.style(start);
        }
        if tag.is_empty() {
            // `<>…</>`: a list of what's in it.
            self.at += 1;
            return self.children("", span);
        }
        // `Boat` or `parts::Meter` is a function, and `div` an element.
        let name = tag.rsplit("::").next().unwrap_or(&tag);
        let component = tag.contains("::") || name.starts_with(char::is_uppercase);
        let attrs = self.attrs(&tag, component)?;
        let closed = self.rest().starts_with("/>");
        self.at += if closed { 2 } else { 1 };
        let key = attrs.iter().position(|a| a.name == "key");
        if component {
            if let Some(key) = key {
                self.write("::ruin::keyed(", start);
                self.splice(&attrs[key].value);
                self.write(", ", start);
            }
            self.write(&tag, start + 1);
            self.write("(#{", start);
            for a in attrs.iter().filter(|a| a.name != "key") {
                self.write(&format!("{:?}: ", a.name), a.span.start);
                self.splice(&a.value);
                self.write(", ", a.span.start);
            }
            self.write("\"children\": ", start);
            if closed {
                self.write("[]", start);
            } else {
                self.children(&tag, span)?;
            }
            self.write(if key.is_some() { "}))" } else { "})" }, start);
            return Ok(());
        }
        let mut site = Site {
            tag: tag.clone(),
            template: false,
            fixed: vec![],
            given: vec![],
            key: None,
            file: self.file.to_owned(),
            line: self.line(start) as u32,
            column: self.text[..start].chars().rev().take_while(|&c| c != '\n').count() as u32 + 1,
            function: self.function.clone(),
        };
        self.write(&format!("::ruin::element({}, [", self.sites.len()), start);
        for a in attrs {
            match a.value {
                Value::Text(text) if a.name != "key" => site.fixed.push((a.name, text)),
                value => {
                    if a.name == "key" {
                        site.key = Some(site.given.len());
                    }
                    self.splice(&value);
                    self.write(", ", a.span.start);
                    if let Some(name) = a.name.strip_prefix("bind:") {
                        let Value::Code(code, _) = &value else { unreachable!() };
                        // A hole includes its outer braces. Only a checked field
                        // path is repeated as the destination of an assignment.
                        let path = code[1..code.len() - 1].trim();
                        site.given.push(name.to_owned());
                        let arg = if path.starts_with("edit.") { "change" } else { "edit" };
                        self.write(&format!("|{arg}| {path} = {arg}, "), a.span.start);
                    }
                    site.given.push(a.name);
                }
            }
        }
        self.write("], ", start);
        self.sites.push(site);
        if closed || VOID.contains(&tag.as_str()) {
            self.write("[]", start);
        } else {
            self.children(&tag, span)?;
        }
        self.write(")", start);
        Ok(())
    }

    fn name(&mut self, is_in: impl Fn(char) -> bool) -> String {
        let rest = self.rest();
        let name = rest[..rest.find(|c| !is_in(c)).unwrap_or(rest.len())].to_owned();
        self.at += name.len();
        name
    }

    fn space(&mut self) {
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
            if rest.starts_with('>') || rest.starts_with("/>") {
                return Ok(attrs);
            }
            if rest.is_empty() {
                return self.mistake(
                    start..start + 1 + tag.len(),
                    format!("the tag of this `<{tag}>` has no `>`"),
                );
            }
            let name = self.name(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | ':'));
            if name.is_empty() {
                let c = self.peek().unwrap_or_default();
                return self.mistake(at..at + c.len_utf8(), format!("`{c}` isn't an attribute of `<{tag}>`"));
            }
            let span = at..self.at;
            let handler = !component && name.starts_with("on");
            let emitted = tag.contains('-') && name.strip_prefix("on:").is_some_and(|n| !n.is_empty());
            if handler && !emitted && !HANDLERS.contains(&name.as_str()) {
                return Err(Mistake {
                    span,
                    message: format!("there's no `{name}`"),
                    help: Some(format!("a handler is one of {}", HANDLERS.join(", "))),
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
            attrs.push(Attr { name, value, span });
        }
    }

    /// Writes an attribute's value as code.
    fn splice(&mut self, value: &Value) {
        let start = self.out.code.len();
        match value {
            Value::Nothing => self.write("true", self.at),
            Value::Text(text) => self.write(&literal(text), self.at),
            Value::Code(code, map) => {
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

    /// `<style>` and its CSS, which goes to the file's style sheet.
    fn style(&mut self, start: usize) -> Result<(), Mistake> {
        self.space();
        if self.peek() != Some('>') {
            return self.mistake(
                start..self.at,
                "a `<style>` here takes no attributes: its rules are for the whole page",
            );
        }
        self.at += 1;
        let Some(len) = self.rest().find("</style>") else {
            return self.mistake(start..start + 6, "this `<style>` is never closed");
        };
        self.css.push(self.at..self.at + len);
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
}

/// How long the literal is that `rest` starts with, its quotes too.
fn quoted(rest: &str, quote: char) -> usize {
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
fn literal(text: &str) -> String {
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
fn said(text: &str) -> String {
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
fn comment(text: &str) -> Option<usize> {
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

fn entities(text: &str) -> String {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn compiled(text: &str) -> (String, Vec<Site>) {
        let mut sites = vec![];
        let c = compile("a.rnx", text, &mut sites).unwrap_or_else(|m| panic!("{}: {m:?}", &text[m.span.clone()]));
        (c.code, sites)
    }

    #[track_caller]
    fn becomes(text: &str, code: &str) {
        let words = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
        assert_eq!(words(&compiled(text).0), words(code), "{text}");
    }

    #[test]
    fn elements_become_calls() {
        becomes("<br>", "::ruin::element(0, [], [])");
        becomes(
            "<p id=\"a\" lang={l}>Hi, {n}!</p>",
            "::ruin::element(0, [{l}, ], [\"Hi, \", {n}, \"!\", ])",
        );
        becomes("<><i/>a</>", "[::ruin::element(0, [], []), \"a\", ]");
        becomes(
            "<p>&lt;b&gt; \"Café\" — 5€</p>",
            "::ruin::element(0, [], [\"<b> \\\"Café\\\" — 5€\", ])",
        );
        let (_, sites) = compiled("fn A() {\n  é(<b class=\"x\" key={k} title={t}/>)\n}");
        let site = &sites[0];
        assert_eq!(
            (site.line, site.column, &*site.function, site.key),
            (2, 5, "A", Some(0))
        );
        assert_eq!(
            (&site.fixed[..], &site.given[..]),
            (&[("class".into(), "x".into())][..], &["key".into(), "title".into()][..])
        );
    }

    #[test]
    fn components_are_functions() {
        becomes(
            "<Boat name=\"Tern\" of={b} new/>",
            r#"Boat(#{"name": "Tern", "of": {b}, "new": true, "children": []})"#,
        );
        becomes(
            "<a::Boat key={1}>x</a::Boat>",
            r#"::ruin::keyed({1}, a::Boat(#{"children": ["x", ]}))"#,
        );
    }

    #[test]
    fn a_loop_is_the_list_of_what_it_made() {
        becomes(
            "<p>{for x in xs { x }}</p>",
            "::ruin::element(0, [], [{ let made = []; for x in xs { made.push({ x }); } made }, ])",
        );
    }

    #[test]
    fn an_if_without_an_else_has_one() {
        becomes("if a { b }", "if a { b } else {}");
        becomes(
            "if a { b } else if let Some(c) = d { e }",
            "if a { b } else if let Some(c) = d { e } else {}",
        );
        becomes("if a { b } // not c\n else { c }", "if a { b } // not c\n else { c }");
        becomes(
            "if f(#{a: 1}) { if b { c } }",
            "if f(#{a: 1}) { if b { c } else {} } else {}",
        );
        becomes(
            "match a { b if c => { d } _ => { e } }",
            "match a { b if c => { d } _ => { e } }",
        );
    }

    #[test]
    fn less_than_is_no_element() {
        for code in [
            "a <b && c> d",
            "v.collect::<Vec>()",
            "a() <b",
            "\"<b>\" // <i>\n",
            "`<b>${a <b}`",
            "'<'",
        ] {
            becomes(code, code);
        }
        becomes("return <i/>", "return ::ruin::element(0, [], [])");
        becomes("let a = 1;\n<i/>", "let a = 1;\n::ruin::element(0, [], [])");
    }

    #[test]
    fn text_is_as_jsx_has_it() {
        assert_eq!(said("\n   one\n   two \n"), "one two");
        assert_eq!(said(" a "), " a ");
        assert_eq!(said("\n  "), "");
    }

    #[test]
    fn a_style_keeps_its_place() {
        let text = "fn a() {}\n<style>\n  p { color: red }\n</style>\n";
        let c = compile("a.rnx", text, &mut vec![]).unwrap();
        assert_eq!(c.css.find("p {"), text.find("p {"));
        assert_eq!(c.css.trim(), "p { color: red }");
        assert!(!c.code.contains("red"));
    }

    #[test]
    fn code_is_traced_to_the_file() {
        let text = "fn a() {\n  <p title={one}>x {for t in list { <b>{two}</b> }}</p>;\n  three\n}";
        let c = compile("a.rnx", text, &mut vec![]).unwrap();
        for word in ["one", "list", "two", "three"] {
            let at = c.code.find(word).unwrap();
            assert_eq!(&text[c.place(at..at + word.len())], word);
        }
    }
}
