//! The compile step: Rune with HTML and CSS in it, to plain Rune.
//!
//! An element becomes a call, and other code is copied as it is:
//!
//! ```text
//! <li class="boat" key={b.id}>Aboard: {b.crew}</li>
//! ::ruin::element(4, [{b.id}], ["Aboard: ", {b.crew}])
//! <Boat name={n}/>
//! ::ruin::component(5, Boat, [{n}], [])
//! ```
//!
//! Three more things are different from Rune:
//!
//! - An `if` without an `else` is what its block is, where Rune would throw that away, so that
//!   `{if docked { <b>Docked</b> }}` shows something.
//! - A component names its props where its arguments are, `fn Boat({ name, docked = false })`: see [`Signature`].
//! - A hook is called by its name alone, and is told which one it is: `use_state(0)` is
//!   `::ruin::use_state("Boat.open", 0)`, so that what it keeps is found again after an edit moves it.
//!
//! What never changes from one run to the next (the tag, the names of attributes, where it's written) is in a table of
//! [`Site`]s, which the first argument is an index of. [`Compiled::place`] says where in the author's file a piece of
//! the output came from, so that an error of Rune's can point there.

mod branch;
mod element;
mod props;
mod text;

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use super::types::{Alias, Literal, Type};
use branch::Branch;
pub(super) use props::{Needed, Prop, Signature};
pub(super) use text::quoted;

/// What a [`Site`] is of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Kind {
    Element,
    /// A component that the page defines in HTML.
    Template,
    /// One written in Rune.
    Component,
}

/// How a prop or attribute has its value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Given {
    /// `name`
    Bare,
    /// `name="text"`
    Text,
    /// `name={code}`
    Code,
    /// `{..code}`, whose name is empty.
    Spread,
}

/// An element, as it's written.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Site {
    pub tag: Arc<str>,
    pub kind: Kind,
    /// Its attributes that are the same every time.
    pub fixed: Vec<(Arc<str>, Arc<str>)>,
    /// The names of those with an expression, in the order the call has their values.
    pub given: Vec<(Arc<str>, Given)>,
    /// Where each of `given` is in the file, by its name, and what it is when it's a literal: for a component alone.
    pub written: Vec<(Range<usize>, Option<Literal>)>,
    /// Which of `given` is the `key`.
    pub key: Option<usize>,
    pub file: Arc<str>,
    /// One-based, and in characters.
    pub line: u32,
    pub column: u32,
    /// The function it's in.
    pub function: Arc<str>,
    /// That function as a component with styles of its own, when it has some.
    pub styled_by: Option<Arc<str>>,
}

/// What takes time, which a file has without a `use` unless it has something of its own by that name.
const TIMES: [&str; 4] = ["after", "every", "sleep", "spawn"];

/// Something wrong in the markup, at `span` of the file.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Mistake {
    pub span: Range<usize>,
    pub message: String,
    pub help: Option<String>,
}

/// What the files of a UI have between them, which their compiled code has the numbers of.
#[derive(Debug, Default)]
pub(super) struct Found {
    pub sites: Vec<Site>,
    /// The components that name their props.
    pub signatures: Vec<Signature>,
    pub types: Vec<Alias>,
}

#[derive(Debug, Default)]
pub(super) struct Compiled {
    pub code: String,
    /// What the file's `<style>`s say for the page, each rule on the line and in the column it's written at.
    pub css: String,
    /// The same for those in a component, which are for what's written in it: by the component's name.
    pub styles: Vec<(Arc<str>, String)>,
    /// Where each piece of `code` came from: where it starts, where that is in the file, and whether it was copied.
    map: Vec<(usize, usize, bool)>,
    /// What something is called where it's from, and here: `use parts::Boat as Ship`.
    pub renamed: Vec<(String, String)>,
}

impl Compiled {
    /// Where in the author's file the piece `span` of [`Compiled::code`] is.
    pub(super) fn place(&self, span: Range<usize>) -> Range<usize> {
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

/// Elements that have nothing in them, and no closing tag.
pub(super) const VOID: [&str; 5] = ["br", "hr", "img", "input", "wbr"];
/// The functions that are told which one they are.
const HOOKS: [&str; 12] = [
    "use_state",
    "use_ref",
    "use_memo",
    "use_effect",
    "use_reducer",
    "use_id",
    "use_event",
    "use_context",
    "use_timeout",
    "use_interval",
    "use_frame",
    "use_resource",
];

/// Compiles `text`, the file named `file`. Its elements are added to `found`, which all files of a UI share.
pub(super) fn compile(file: &str, text: &str, found: &mut Found) -> Result<Compiled, Mistake> {
    let mut c = Compiler::new(file, text, found);
    let first = c.found.sites.len();
    c.code(None)?;
    // By the function it's in, and none for the page's.
    let mut styles: Vec<(Option<String>, Vec<Range<usize>>)> = vec![(None, vec![])];
    for (function, css) in std::mem::take(&mut c.styles) {
        match styles.iter_mut().find(|(f, _)| *f == function) {
            Some((_, all)) => all.push(css),
            None => styles.push((function, vec![css])),
        }
    }
    for (function, places) in styles {
        let mut css = String::new();
        let mut from = 0;
        for place in places {
            blank(&text[from..place.start], &mut css);
            css.push_str(&text[place.clone()]);
            from = place.end;
        }
        let Some(function) = function else {
            c.out.css = css;
            continue;
        };
        let name: Arc<str> = format!("{file}:{function}").into();
        for site in &mut c.found.sites[first..] {
            if *site.function == *function {
                site.styled_by = Some(name.clone());
            }
        }
        c.out.styles.push((name, css));
    }
    let mut times = TIMES.to_vec();
    times.retain(|name| c.called.contains(name) && !c.defined.contains(name));
    if !times.is_empty() {
        c.out.code.push_str(&format!("\nuse ::ruin::{{{}}};", times.join(", ")));
    }
    Ok(c.out)
}

/// The props of the function whose `fn` ends at `at` of `text`, when it names them as a component does.
pub(super) fn signature_at(text: &str, at: usize) -> Option<Signature> {
    let mut found = Found::default();
    let mut c = Compiler::new("", text, &mut found);
    c.at = at;
    c.signature().ok().flatten()?;
    found.signatures.pop()
}

/// What the type is whose `type` is at `at` of `text`.
pub(super) fn alias_at(text: &str, at: usize) -> Option<Type> {
    let mut found = Found::default();
    let mut c = Compiler::new("", text, &mut found);
    c.at = at;
    c.type_alias().ok()?.then_some(())?;
    found.types.pop().map(|t| t.of)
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
    /// Where the CSS of each `<style>` is, and the function that it's in, if it's in one.
    styles: Vec<(Option<String>, Range<usize>)>,
    found: &'a mut Found,
    function: String,
    /// The element here is in that function, and not at the top of the file.
    inside: bool,
    /// The name in the `let` that the code is in, when it's one name.
    binding: Option<String>,
    /// How many hooks without one each function has had.
    hooks: HashMap<String, usize>,
    /// The code is a prop's default, which a `,` ends too.
    stops_at_comma: bool,
    /// The code is the value of an `if let`, whose block is here.
    stops_at: Option<usize>,
    /// The space and comments last copied.
    gap: Range<usize>,
    /// The names of [`TIMES`] that are called, and those that the file has its own of.
    called: Vec<&'a str>,
    defined: Vec<&'a str>,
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
    /// An element's end, which another can't follow.
    Element,
}

impl<'a> Compiler<'a> {
    fn new(file: &'a str, text: &'a str, found: &'a mut Found) -> Compiler<'a> {
        Compiler {
            file,
            text,
            at: 0,
            out: Compiled::default(),
            styles: vec![],
            found,
            function: String::new(),
            inside: false,
            binding: None,
            hooks: HashMap::new(),
            stops_at_comma: false,
            stops_at: None,
            gap: 0..0,
            called: vec![],
            defined: vec![],
        }
    }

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

    /// Copies `c` when it's space, or the comment that it starts.
    fn gap(&mut self, c: char) -> bool {
        let rest = self.rest();
        let len = if c.is_whitespace() {
            c.len_utf8()
        } else if rest.starts_with("//") {
            rest.find('\n').unwrap_or(rest.len())
        } else if rest.starts_with("/*") {
            self.through(2, "*/")
        } else {
            return false;
        };
        if self.gap.end != self.at {
            self.gap.start = self.at;
        }
        self.copy(len);
        self.gap.end = self.at;
        true
    }

    /// What's written before here, up to the space and the comments right before.
    fn written(&self) -> &'a str {
        let end = if self.gap.end == self.at {
            self.gap.start
        } else {
            self.at
        };
        &self.text[..end]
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
        let mut branches: Vec<Branch> = vec![];
        // How many `}` are to come after the `if` that the `else` here is of.
        let mut closing = None;
        while let Some(c) = self.peek() {
            let rest = self.rest();
            if brackets.is_empty() && self.stops_at == Some(self.at) {
                return Ok(last_block);
            }
            if self.gap(c) {
                continue;
            }
            if brackets.is_empty() && open.is_some() && (c == '}' || (c == ',' && self.stops_at_comma)) {
                return Ok(last_block);
            }
            last_block = None;
            match c {
                '{' if before == Before::Element => return self.second_element(),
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
                        branches.push(Branch {
                            at: self.at,
                            closing: closing.take().unwrap_or_default(),
                            is_else: false,
                        });
                    } else if c == '{'
                        && let Some(closing) = closing.take()
                    {
                        branches.push(Branch {
                            at: self.at,
                            closing,
                            is_else: true,
                        });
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
                        if let Some(branch) = branches.pop_if(|b| b.at == at) {
                            if !branch.is_else && self.is_else_next() {
                                closing = Some(branch.closing);
                            } else {
                                let end = if branch.is_else { "" } else { " else {}" };
                                self.write(&format!("{end}{}", "}".repeat(branch.closing)), self.at - 1);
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
                '<' if is_style(rest) && (before == Before::Element || self.is_element(before)) => {
                    self.inside = open.is_some() || !brackets.is_empty();
                    self.style()?;
                }
                '<' if before == Before::Element && self.is_tag() => return self.second_element(),
                '<' if self.is_element(before) => {
                    self.inside = true;
                    self.element()?;
                    before = Before::Element;
                }
                c if c.is_alphanumeric() || c == '_' => {
                    let len = rest
                        .find(|c: char| !c.is_alphanumeric() && c != '_')
                        .unwrap_or(rest.len());
                    let word = &rest[..len];
                    if HOOKS.contains(&word) && self.is_hook(before, &rest[len..]) {
                        let open = self.at + len + rest[len..].find('(').unwrap_or_default();
                        self.hook(word, open);
                        brackets.push(('(', open, self.out.code.len() - 1));
                        before = Before::Operator;
                        continue;
                    }
                    if word == "if" {
                        condition = Some(brackets.len());
                        if self.value_first()? {
                            closing = Some(closing.unwrap_or_default() + 1);
                            before = Before::Operator;
                            continue;
                        }
                    }
                    if word == "fn" {
                        let name = rest[len..].trim_start();
                        let end = name
                            .find(|c: char| !c.is_alphanumeric() && c != '_')
                            .unwrap_or(name.len());
                        self.function = name[..end].to_owned();
                        if open.is_none() && brackets.is_empty() {
                            self.defined.push(&name[..end]);
                        }
                        self.copy(len);
                        before = Before::Value;
                        if let Some((at, start)) = self.signature()? {
                            brackets.push(('{', at, start));
                            before = Before::Operator;
                        }
                        continue;
                    }
                    before = self.word(before, word, open.is_none() && brackets.is_empty())?;
                }
                ':' if rest.starts_with("::") => {
                    self.copy(2);
                    before = Before::Path;
                }
                // That `if` was a `match` arm's, which has no block.
                '=' if rest.starts_with("=>") => {
                    // An arm is in the braces of its `match`.
                    if brackets.last().map_or(open.is_some(), |(c, ..)| *c != '{') {
                        return Err(Mistake {
                            span: self.at..self.at + 2,
                            message: "Rune has no `(a) => b`".into(),
                            help: Some("write `|a| b`, or `|| b` when it's given nothing".into()),
                        });
                    }
                    condition = None;
                    self.copy(2);
                    before = Before::Operator;
                }
                '=' | '!' if rest[1..].starts_with("==") => return Err(self.no_operator(c)),
                '?' if before == Before::Value && self.is_ternary() => return Err(self.no_operator(c)),
                // `result?` is a value still.
                '?' => self.copy(1),
                ';' => {
                    self.binding = None;
                    self.copy(1);
                    before = Before::Operator;
                }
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

    /// Copies `word`, which is next, and says what it is to what comes after.
    fn word(&mut self, before: Before, word: &'a str, at_top: bool) -> Result<Before, Mistake> {
        let after = &self.rest()[word.len()..];
        if TIMES.contains(&word) && before != Before::Path {
            self.time(word, after)?;
        }
        if let Some((message, help)) = self.habit(before, word, at_top) {
            return Err(Mistake {
                span: self.at..self.at + word.len(),
                message: message.into(),
                help: Some(help),
            });
        }
        if word == "type" && at_top && self.type_alias()? {
            return Ok(Before::Operator);
        }
        if word == "let" {
            self.binding = bound(after);
        }
        if word == "as" {
            let from = self.written();
            let start = from
                .rfind(|c: char| !c.is_alphanumeric() && c != '_')
                .map_or(0, |i| i + 1);
            let names = word_of(after).map(|to| (from[start..].to_owned(), to.to_owned()));
            self.out.renamed.extend(names);
        }
        self.copy(word.len());
        Ok(match word {
            "return" | "else" | "in" | "if" | "while" | "match" | "break" | "yield" => Before::Operator,
            _ => Before::Value,
        })
    }

    /// One of [`TIMES`] is next, with `after` after it.
    fn time(&mut self, word: &'a str, after: &str) -> Result<(), Mistake> {
        let written = self.written();
        if !after.trim_start().starts_with('(') {
            let statement = written.rsplit(';').next().unwrap_or_default();
            if statement.split_whitespace().any(|w| w == "use") && !statement.contains('(') {
                self.defined.push(word);
            }
            return Ok(());
        }
        if written.ends_with('.') && !written.ends_with("..") {
            return Ok(());
        }
        self.called.push(word);
        let is_statement = written.ends_with([';', '{', '}']);
        if word != "sleep" || !is_statement || self.defined.contains(&word) {
            return Ok(());
        }
        let mut depth = 0;
        let end = after.find(|c: char| {
            depth += i32::from(c == '(') - i32::from(c == ')');
            c == ')' && depth == 0
        });
        let Some(end) = end.filter(|end| after[end + 1..].trim_start().starts_with(';')) else {
            return Ok(());
        };
        Err(Mistake {
            span: self.at..self.at + word.len() + end + 1,
            message: "this doesn't wait".into(),
            help: Some(format!(
                "write `{word}{}.await`, in an `async` function",
                &after[..=end]
            )),
        })
    }

    /// What to write instead of the operator of JavaScript that's next and starts with `c`.
    fn no_operator(&self, c: char) -> Mistake {
        let (len, message, help) = match c {
            '?' => (
                1,
                "Rune has no `a ? b : c`".into(),
                "write `if a { b } else { c }`, which is a value too".into(),
            ),
            _ => (
                3,
                format!("Rune has no `{c}==`"),
                format!("write `{c}=`, which never takes a text for a number"),
            ),
        };
        Mistake {
            span: self.at..self.at + len,
            message,
            help: Some(help),
        }
    }

    /// What to write instead of `word` of JavaScript, which is next: what's wrong, and the help.
    fn habit(&self, before: Before, word: &str, at_top: bool) -> Option<(&'static str, String)> {
        let after = self.rest()[word.len()..].trim_start_matches([' ', '\t']);
        let name = word_of(after);
        // The name of a field, or one that's given a value, is anybody's.
        let is_name = before == Before::Path
            || self.written().ends_with('.')
            || (after.starts_with(':') && !after.starts_with("::"));
        if is_name {
            return None;
        }
        Some(match word {
            "function" if name.is_some() || after.starts_with('(') => match name {
                Some(name) => ("Rune has no `function`", format!("write `fn {name}(…) {{ … }}`")),
                None => (
                    "Rune has no `function`",
                    "write `|a| b`, or `|| b` when it's given nothing".into(),
                ),
            },
            "interface" if at_top && name.is_some() => (
                "Rune has no `interface`",
                format!("write `type {} = {{ name: String, … }};`", name.unwrap_or_default()),
            ),
            "export" if at_top => (
                "Rune has no `export`",
                "write `pub` before the `fn`, to use it in other files".into(),
            ),
            "import" if at_top => (
                "Rune has no `import`",
                "`mod parts;` in the main file has `parts.rnx`, and `use parts::Boat;` its `Boat`".into(),
            ),
            "null" | "undefined"
                if !after.starts_with('(') && (!after.starts_with('=') || after[1..].starts_with(['=', '>'])) =>
            {
                (
                    "Rune has no `null`",
                    "nothing is `()`, and what may be missing is a `Some(…)` or `None`".into(),
                )
            }
            "setTimeout" if after.starts_with('(') => (
                "Rune has no `setTimeout`",
                "write `after(1.5, || …)`, with the seconds first, or `use_timeout(|| …, 1.5)` in a component".into(),
            ),
            "setInterval" if after.starts_with('(') => (
                "Rune has no `setInterval`",
                "write `every(1.5, || …)`, with the seconds first, or `use_interval(|| …, 1.5)` in a component".into(),
            ),
            "requestAnimationFrame" if after.starts_with('(') => (
                "Rune has no `requestAnimationFrame`",
                "a component has `use_frame(|dt| …)`, which runs for each frame".into(),
            ),
            "console" if after.starts_with('.') => (
                "Rune has no `console`",
                "write `println!(\"{}\", it)`, or `dbg(it)` for what's in it".into(),
            ),
            "createPortal" if after.starts_with('(') => (
                "Rune has no `createPortal`",
                "write `<Portal to=\"the-id\">…</Portal>`, or without `to` for the end of the page".into(),
            ),
            "useCallback" if after.starts_with('(') => (
                "there's no `useCallback`",
                "write the function as it is: a new one each time has nothing run again".into(),
            ),
            _ if word.starts_with("use")
                && word[3..].starts_with(|c: char| c.is_ascii_uppercase())
                && after.starts_with('(') =>
            {
                let hook = match word {
                    "useLayoutEffect" | "useInsertionEffect" => "use_effect".into(),
                    _ => snake_case(word),
                };
                HOOKS
                    .contains(&&*hook)
                    .then(|| ("hooks are named as functions of Rune are", format!("write `{hook}(…)`")))?
            }
            "async" if after.starts_with('(') => (
                "Rune has no `async (a) => b`",
                "write `async |a| b`, or `async || b` when it's given nothing".into(),
            ),
            _ => return None,
        })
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

    /// Whether the `?` here is followed by a value, which nothing in Rune has.
    fn is_ternary(&self) -> bool {
        let rest = self.rest()[1..].trim_start_matches([' ', '\t']);
        rest.starts_with(|c: char| c.is_alphanumeric() || matches!(c, '"' | '`' | '<' | '(' | '['))
            && word_of(rest).is_none_or(|w| !matches!(w, "as" | "is" | "else"))
            && !rest.starts_with("< ")
            && !rest.starts_with("<=")
    }

    /// Whether the hook's name here, with `rest` after it, is a call of ours.
    fn is_hook(&self, before: Before, rest: &str) -> bool {
        let written = self.written();
        before != Before::Path
            && rest.trim_start().starts_with('(')
            && !written.ends_with("fn")
            && (!written.ends_with('.') || written.ends_with(".."))
    }

    /// Writes the call of hook `word` up to and with the name it's known by. Its `(` is at `open`.
    fn hook(&mut self, word: &str, open: usize) {
        let function = &self.function;
        let id = match &self.binding {
            Some(name) => format!("{function}.{name}"),
            None => {
                let n = self.hooks.entry(function.clone()).or_default();
                *n += 1;
                format!("{function}#{n}")
            }
        };
        let at = self.at;
        self.write(&format!("::ruin::{word}"), at);
        self.write("(", open);
        self.write(&format!("\"{id}\", "), at);
        self.at = open + 1;
    }

    fn is_element(&self, before: Before) -> bool {
        self.is_tag() && matches!(before, Before::Operator | Before::Block)
    }

    fn is_tag(&self) -> bool {
        let next = self.rest()[1..].chars().next();
        next.is_some_and(|c| c.is_ascii_alphabetic() || c == '>' || c == '/')
    }

    /// What's wrong with the element here, right after another.
    fn second_element(&self) -> Result<Option<Range<usize>>, Mistake> {
        let rest = self.rest();
        if rest.starts_with("</") {
            let len = self.through(0, ">");
            return self.mistake(self.at..self.at + len, "this closes an element that isn't open");
        }
        let name = rest[1..].find(|c: char| !c.is_alphanumeric() && !matches!(c, '-' | '_' | ':'));
        let len = if rest.starts_with('{') {
            0
        } else {
            name.unwrap_or_default()
        };
        Err(Mistake {
            span: self.at..self.at + 1 + len,
            message: "code has one element as its value, and this is another after it".into(),
            help: Some("put all of them in `<>` and `</>`, which make one of them".into()),
        })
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
}

/// Whether `text` starts with a `<style>`.
pub(super) fn is_style(text: &str) -> bool {
    let after = text.strip_prefix("<style");
    after.is_some_and(|a| a.starts_with(|c: char| c == '>' || c == '/' || c.is_whitespace()))
}

/// The name that `let` binds, with `rest` after it: none for a pattern of several.
fn bound(rest: &str) -> Option<String> {
    let rest = rest.trim_start();
    let word = word_of(rest)?;
    let after = rest[word.len()..].trim_start();
    (after.starts_with('=') && word != "mut").then(|| word.to_owned())
}

/// `use_state` of `useState`.
fn snake_case(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_uppercase() {
            out.push('_');
        }
        out.push(c.to_ascii_lowercase());
    }
    out
}

/// The word that `text` starts with, after spaces.
fn word_of(text: &str) -> Option<&str> {
    let text = text.trim_start();
    let len = text
        .find(|c: char| !c.is_alphanumeric() && c != '_')
        .unwrap_or(text.len());
    (len > 0).then(|| &text[..len])
}

#[cfg(test)]
mod tests;
