//! The props that a component names where its arguments are:
//!
//! ```text
//! pub fn Boat({ name: String, docked: bool = false, note?, children, ..rest }) { … }
//! pub fn Boat(__props) { let __props = ::ruin::props(0, __props); let name = __props["name"]; … }
//! ```

use std::ops::Range;
use std::sync::Arc;

use super::{Compiler, Mistake, word_of};

/// What a component says it takes.
#[derive(Debug, Clone, PartialEq)]
pub(in crate::rnx) struct Signature {
    pub function: String,
    pub file: Arc<str>,
    pub props: Vec<Prop>,
    /// It takes any others too, as `..rest`.
    pub rest: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub(in crate::rnx) struct Prop {
    pub name: String,
    pub needed: Needed,
    pub of: Type,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::rnx) enum Needed {
    Yes,
    /// `note?`: an `Option`.
    Optional,
    /// `docked = false`
    Default,
}

/// What a prop's value has to be.
#[derive(Debug, Clone, PartialEq)]
pub(in crate::rnx) enum Type {
    Any,
    Text,
    Int,
    Float,
    Bool,
    Function,
    /// Text, elements, or a list of them: whatever can be shown.
    Element,
    Object,
    List(Box<Type>),
    /// A type of the app's own, by its last name.
    Named(String),
}

impl Type {
    fn parse(text: &str) -> Result<Type, (String, Option<String>)> {
        let text = text.trim();
        if let Some((outer, inner)) = text.strip_suffix('>').and_then(|t| t.split_once('<')) {
            return match outer.trim() {
                "Vec" => Ok(Type::List(Box::new(Type::parse(inner)?))),
                "Option" => Err((
                    "a prop that can be left out has a `?` after its name".into(),
                    Some(format!("write `name?: {}`, and it's an `Option`", inner.trim())),
                )),
                outer => Err((format!("`{outer}` has no type in it"), None)),
            };
        }
        let instead = |rune: &str| Err((format!("there's no type `{text}`"), Some(format!("it's {rune} here"))));
        match text {
            "string" | "str" => instead("`String`"),
            "number" => instead("`f64`, or `i64` for a whole number,"),
            "boolean" => instead("`bool`"),
            "any" => Err((
                "there's no type `any`".into(),
                Some("leave the type out for any value".into()),
            )),
            "String" => Ok(Type::Text),
            "i64" | "u64" => Ok(Type::Int),
            "f64" => Ok(Type::Float),
            "bool" => Ok(Type::Bool),
            "Fn" | "Function" => Ok(Type::Function),
            "Element" => Ok(Type::Element),
            "Object" => Ok(Type::Object),
            "Vec" => Ok(Type::List(Box::new(Type::Any))),
            _ => {
                let name = text.rsplit("::").next().unwrap_or(text);
                let valid = text
                    .split("::")
                    .all(|w| word_of(w) == Some(w) && !w.starts_with(char::is_numeric));
                if valid {
                    Ok(Type::Named(name.to_owned()))
                } else {
                    Err((format!("`{text}` isn't a type"), None))
                }
            }
        }
    }
}

impl Compiler<'_> {
    /// The props that the function whose name is next has where its arguments are, when it does, and what makes
    /// variables of them, up to and with the `{` of its body. Returns where that is, in the file and in the output.
    pub(super) fn signature(&mut self) -> Result<Option<(usize, usize)>, Mistake> {
        let rest = self.rest();
        let after = rest.trim_start();
        let Some(name) = word_of(after) else { return Ok(None) };
        let Some(inside) = after[name.len()..].trim_start().strip_prefix('(') else {
            return Ok(None);
        };
        if !inside.trim_start().starts_with('{') {
            return Ok(None);
        }
        let name = name.to_owned();
        self.copy(rest.len() - inside.len());
        self.blanks();
        let open = self.at;
        self.at += 1;
        let mut signature = Signature {
            function: name,
            file: self.file.into(),
            props: vec![],
            rest: false,
        };
        let number = self.found.signatures.len();
        let (from, pieces) = (self.out.code.len(), self.out.map.len());
        self.write(&format!(" let __props = ::ruin::props({number}, __props);"), open);
        loop {
            self.blanks();
            match self.peek() {
                Some('}') => break,
                None => return self.mistake(open..open + 1, "this `{` is never closed"),
                _ => self.prop(&mut signature)?,
            }
            self.blanks();
            match self.peek() {
                Some(',') => self.at += 1,
                Some('}') => break,
                _ => return self.mistake(self.at..self.at + 1, "a `,` or the `}` of the props comes here"),
            }
        }
        self.at += 1;
        // They're written in the body, so they wait for it.
        let code = self.out.code.split_off(from);
        let map = self.out.map.split_off(pieces);
        let map: Vec<_> = map.into_iter().map(|(o, s, c)| (o - from, s, c)).collect();
        self.write("__props", open);
        self.blanks();
        if self.peek() == Some(',') {
            self.at += 1;
            self.blanks();
        }
        if self.peek() != Some(')') {
            return Err(Mistake {
                span: self.at..self.at + 1,
                message: "a component's props are all it's given".into(),
                help: Some("put it in the `{ … }`: each prop has its type there, as `name: String`".into()),
            });
        }
        self.copy(1);
        self.blanks();
        if self.peek() != Some('{') {
            return self.mistake(self.at..self.at + 1, "the function's `{` comes here");
        }
        self.found.signatures.push(signature);
        let body = (self.at, self.out.code.len());
        self.copy(1);
        let start = self.out.code.len();
        self.out.code.push_str(&code);
        self.out.map.extend(map.iter().map(|&(o, s, c)| (o + start, s, c)));
        Ok(Some(body))
    }

    fn prop(&mut self, signature: &mut Signature) -> Result<(), Mistake> {
        let at = self.at;
        let dots = self.rest().len() - self.rest().trim_start_matches('.').len();
        if dots > 0 {
            self.at += dots;
            let name = self.name(|c| c.is_alphanumeric() || c == '_');
            if dots == 1 || dots > 3 || name.is_empty() {
                return self.mistake(at..self.at, "the props with no name here are `..rest`");
            }
            self.blanks();
            if self.peek() != Some('}') {
                return self.mistake(at..at + dots + name.len(), format!("`..{name}` is the last of them"));
            }
            signature.rest = true;
            self.write(&format!(" let {name} = __props[\"..\"];"), at);
            return Ok(());
        }
        let name = self.name(|c| c.is_alphanumeric() || c == '_');
        if name.is_empty() {
            let c = self.peek().unwrap_or_default();
            return self.mistake(at..at + c.len_utf8(), format!("`{c}` isn't a prop's name"));
        }
        let span = at..self.at;
        if signature.props.iter().any(|p| p.name == name) {
            return self.mistake(span, format!("`{}` has `{name}` already", signature.function));
        }
        let mut needed = Needed::Yes;
        if self.peek() == Some('?') {
            self.at += 1;
            needed = Needed::Optional;
        }
        self.blanks();
        let mut of = Type::Any;
        if self.peek() == Some(':') {
            self.at += 1;
            self.blanks();
            let span = self.type_span();
            of = Type::parse(&self.text[span.clone()]).map_err(|(message, help)| Mistake {
                span: span.clone(),
                message,
                help,
            })?;
            self.at = span.end;
            self.blanks();
        }
        if self.peek() == Some('=') {
            if needed == Needed::Optional {
                return self.mistake(span, format!("`{name}` has a default, so it needs no `?`"));
            }
            needed = Needed::Default;
            self.at += 1;
            self.write(
                &format!(" let {name} = match __props.get({name:?}) {{ Some(given) => given, None => {{"),
                at,
            );
            let outer = std::mem::replace(&mut self.stops_at_comma, true);
            let read = self.code(Some(at));
            self.stops_at_comma = outer;
            read?;
            self.write("} };", at);
        } else {
            self.write(&format!(" let {name} = __props[{name:?}];"), at);
        }
        signature.props.push(Prop { name, needed, of });
        Ok(())
    }

    /// The type that's next, to the `,`, `=` or `}` after it.
    fn type_span(&self) -> Range<usize> {
        let mut depth = 0;
        let rest = self.rest();
        let end = rest.find(|c| {
            depth += i32::from(c == '<') - i32::from(c == '>');
            depth <= 0 && matches!(c, ',' | '=' | '}' | '\n')
        });
        let text = rest[..end.unwrap_or(rest.len())].trim_end();
        self.at..self.at + text.len()
    }

    /// Goes past spaces, line breaks and comments.
    fn blanks(&mut self) {
        loop {
            self.space();
            if self.rest().starts_with("//") {
                self.at += self.through(2, "\n");
            } else if self.rest().starts_with("/*") {
                self.at += self.through(2, "*/");
            } else {
                return;
            }
        }
    }
}

impl Signature {
    /// That it takes no prop `name`, and what might have been meant.
    pub fn unknown(&self, name: &str) -> String {
        if name == "children" {
            return format!(
                "`{}` takes nothing between its tags: it has no `children`",
                self.function
            );
        }
        let names = || self.props.iter().map(|p| p.name.as_str());
        let hint = match ruin::dom::diag::suggest(name, names()) {
            Some(near) => format!("did you mean `{near}`?"),
            None if self.props.is_empty() => "it takes none".to_owned(),
            None => format!("it takes `{}`", names().collect::<Vec<_>>().join("`, `")),
        };
        format!("`{}` has no prop `{name}`: {hint}", self.function)
    }
}

impl Type {
    /// With its article, for a message.
    pub fn describe(&self) -> String {
        match self {
            Type::Any => "anything".into(),
            Type::Text => "a `String`".into(),
            Type::Int => "an `i64`".into(),
            Type::Float => "an `f64`".into(),
            Type::Bool => "a `bool`".into(),
            Type::Function => "a function".into(),
            Type::Element => "something to show".into(),
            Type::Object => "an object".into(),
            Type::List(_) => "a list".into(),
            Type::Named(name) => format!("a `{name}`"),
        }
    }
}
