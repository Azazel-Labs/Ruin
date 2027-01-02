//! What a component's props have to be, and whether a value is that.
//!
//! ```text
//! type Size = "small" | "large";
//! type Boat = { name: String, crew?: Vec<String> };
//! ```

use std::cell::Cell;
use std::sync::Arc;

use ruin::dom::diag::suggest;
use rune::Value;
use rune::runtime::Object;

use super::hooks::is_function;
use super::markup::{Found, Mistake, Needed, Prop};
use super::node::shown;
use super::value::{type_name, value};

/// What a prop's value has to be.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Type {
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
    /// This very value: `"small"`.
    Is(Literal),
    /// One of them: `"small" | "large"`.
    OneOf(Vec<Type>),
    /// An object that has at least these.
    Fields(Vec<Field>),
    /// A type by its last name: until [`resolve`], of the files or of the app, and after it of the app.
    Named(String),
    /// A type that a file names, by its place in [`Found::types`].
    Alias(usize),
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Field {
    pub name: String,
    pub optional: bool,
    pub of: Type,
}

/// A value as it's written.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Literal {
    Text(String),
    Int(i64),
    Float(f64),
    Bool(bool),
}

/// `type Size = "small" | "large";`
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Alias {
    pub name: String,
    pub file: Arc<str>,
    pub of: Type,
}

impl Literal {
    /// What `code` is, when that's all there is to it.
    pub fn of(code: &str) -> Option<Literal> {
        let code = code.trim();
        if let Some(text) = code.strip_prefix('"').and_then(|c| c.strip_suffix('"')) {
            return (!text.contains(['"', '\\'])).then(|| Literal::Text(text.to_owned()));
        }
        match code {
            "true" => Some(Literal::Bool(true)),
            "false" => Some(Literal::Bool(false)),
            _ if !code.ends_with(|c: char| c.is_ascii_digit()) => None,
            _ => {
                let int = code.parse().ok().map(Literal::Int);
                int.or_else(|| code.parse().ok().map(Literal::Float))
            }
        }
    }

    pub fn value(&self) -> Value {
        match self {
            Literal::Text(text) => value(text.as_str()),
            Literal::Int(n) => value(*n),
            Literal::Float(n) => value(*n),
            Literal::Bool(b) => value(*b),
        }
    }

    fn is(&self, given: &Value) -> bool {
        match self {
            Literal::Text(text) => given.borrow_string_ref().is_ok_and(|t| *t == **text),
            Literal::Int(n) => {
                given.as_integer::<i64>().is_ok_and(|g| g == *n) || given.as_float().is_ok_and(|g| g == *n as f64)
            }
            Literal::Float(n) => given.as_float().is_ok_and(|g| g == *n),
            Literal::Bool(b) => given.as_bool().is_ok_and(|g| g == *b),
        }
    }
}

impl std::fmt::Display for Literal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Literal::Text(text) => write!(f, "{text:?}"),
            Literal::Int(n) => write!(f, "{n}"),
            Literal::Float(n) => write!(f, "{n:?}"),
            Literal::Bool(b) => write!(f, "{b}"),
        }
    }
}

// Reading one.

/// The type that `text`, which is at `at` in its file, starts with, and how long it is.
pub(super) fn parse(text: &str, at: usize) -> Result<(Type, usize), Mistake> {
    let mut p = Parser { text, at: 0, from: at };
    let of = p.one_of()?;
    Ok((of, p.at))
}

struct Parser<'a> {
    text: &'a str,
    at: usize,
    /// Where in the file `text` starts.
    from: usize,
}

impl<'a> Parser<'a> {
    fn rest(&self) -> &'a str {
        &self.text[self.at..]
    }

    fn mistake<T>(&self, from: usize, to: usize, message: impl Into<String>, help: &str) -> Result<T, Mistake> {
        Err(Mistake {
            span: self.from + from..self.from + to,
            message: message.into(),
            help: (!help.is_empty()).then(|| help.to_owned()),
        })
    }

    /// Goes past spaces, line breaks and comments, when `next` comes after them, and past that.
    fn eat(&mut self, next: &str) -> bool {
        let after = self.blanks();
        let found = self.text[after..].starts_with(next);
        if found {
            self.at = after + next.len();
        }
        found
    }

    /// Where the spaces, line breaks and comments here end.
    fn blanks(&self) -> usize {
        let mut at = self.at;
        loop {
            let rest = &self.text[at..];
            at += rest.len() - rest.trim_start().len();
            let rest = &self.text[at..];
            let end = if rest.starts_with("//") {
                "\n"
            } else if rest.starts_with("/*") {
                "*/"
            } else {
                return at;
            };
            at += rest.find(end).map_or(rest.len(), |i| i + end.len());
        }
    }

    fn one_of(&mut self) -> Result<Type, Mistake> {
        self.eat("|");
        let mut all = vec![self.one()?];
        while self.eat("|") {
            all.push(self.one()?);
        }
        if all.len() == 1 {
            return Ok(all.remove(0));
        }
        Ok(Type::OneOf(all))
    }

    fn one(&mut self) -> Result<Type, Mistake> {
        self.at = self.blanks();
        let start = self.at;
        let rest = self.rest();
        let first = rest.chars().next().unwrap_or_default();
        let of = match first {
            '"' | '\'' => {
                let Some(len) = rest[1..].find(first) else {
                    return self.mistake(start, start + 1, "this text is never closed", "");
                };
                self.at += len + 2;
                Type::Is(Literal::Text(rest[1..=len].to_owned()))
            }
            '{' => self.fields()?,
            '(' => {
                let help = "a function is `Fn`, whatever it takes";
                return self.mistake(start, start + 1, "`(` starts no type here", help);
            }
            '-' | '0'..='9' => {
                let len = rest[1..].find(|c: char| !c.is_ascii_digit() && c != '.');
                self.at += len.map_or(rest.len(), |l| l + 1);
                let written = &self.text[start..self.at];
                match Literal::of(written) {
                    Some(n) => Type::Is(n),
                    None => return self.mistake(start, self.at, format!("`{written}` isn't a number"), ""),
                }
            }
            c if c.is_alphabetic() || c == '_' => self.named()?,
            c => {
                let end = start + c.len_utf8().min(rest.len());
                return self.mistake(start, end, "a type comes here", "leave the `:` out for any value");
            }
        };
        if self.rest().starts_with("[]") {
            let list = format!("write `Vec<{}>`", &self.text[start..self.at]);
            return self.mistake(start, self.at + 2, "a list isn't written with `[]`", &list);
        }
        Ok(of)
    }

    fn named(&mut self) -> Result<Type, Mistake> {
        let start = self.at;
        let rest = self.rest();
        let len = rest.find(|c: char| !c.is_alphanumeric() && c != '_' && c != ':');
        self.at += rest[..len.unwrap_or(rest.len())].trim_end_matches(':').len();
        let name = &self.text[start..self.at];
        let wrong = |p: &Self, rune: &str| {
            p.mistake(
                start,
                p.at,
                format!("there's no type `{name}`"),
                &format!("it's {rune} here"),
            )
        };
        let mut of = match name {
            "string" | "str" => return wrong(self, "`String`"),
            "number" => return wrong(self, "`f64`, or `i64` for a whole number,"),
            "boolean" => return wrong(self, "`bool`"),
            "null" | "undefined" | "None" => {
                return self.mistake(
                    start,
                    self.at,
                    format!("there's no type `{name}`"),
                    "what can be left out has a `?` after its name",
                );
            }
            "any" | "unknown" => {
                return self.mistake(
                    start,
                    self.at,
                    format!("there's no type `{name}`"),
                    "leave the type out for any value",
                );
            }
            "String" => Type::Text,
            "i64" | "u64" => Type::Int,
            "f64" => Type::Float,
            "bool" => Type::Bool,
            "true" => Type::Is(Literal::Bool(true)),
            "false" => Type::Is(Literal::Bool(false)),
            "Fn" | "Function" => Type::Function,
            "Element" => Type::Element,
            "Object" => Type::Object,
            "Vec" => Type::List(Box::new(Type::Any)),
            _ => Type::Named(name.rsplit("::").next().unwrap_or(name).to_owned()),
        };
        if !self.eat("<") {
            return Ok(of);
        }
        let inside = self.at;
        let inner = self.one_of()?;
        let written = self.text[inside..self.at].trim();
        match name {
            "Vec" => of = Type::List(Box::new(inner)),
            "Array" => {
                let help = format!("it's `Vec<{written}>` here");
                return self.mistake(start, inside - 1, "there's no type `Array`", &help);
            }
            "Option" => {
                let help = format!("write `name?: {written}`, and it's an `Option`");
                let end = self.at + usize::from(self.rest().starts_with('>'));
                return self.mistake(start, end, "what can be left out has a `?` after its name", &help);
            }
            _ => {
                let end = self.at + usize::from(self.rest().starts_with('>'));
                return self.mistake(start, end, format!("`{name}` has no type in it"), "");
            }
        }
        if !self.eat(">") {
            return self.mistake(inside - 1, inside, "this `<` is never closed", "");
        }
        Ok(of)
    }

    /// `{ name: String, crew?: i64 }`, with `,` or `;` between them.
    fn fields(&mut self) -> Result<Type, Mistake> {
        let open = self.at;
        self.at += 1;
        let mut fields: Vec<Field> = vec![];
        while !self.eat("}") {
            self.at = self.blanks();
            let start = self.at;
            let rest = self.rest();
            let len = rest
                .find(|c: char| !c.is_alphanumeric() && c != '_')
                .unwrap_or(rest.len());
            let name = rest[..len].to_owned();
            if rest.is_empty() {
                return self.mistake(open, open + 1, "this `{` is never closed", "");
            }
            if name.is_empty() {
                let c = rest.chars().next().unwrap_or_default();
                return self.mistake(start, start + c.len_utf8(), format!("`{c}` isn't a field's name"), "");
            }
            self.at += len;
            if fields.iter().any(|f| f.name == name) {
                return self.mistake(start, self.at, format!("`{name}` is here already"), "");
            }
            let optional = self.eat("?");
            let of = if self.eat(":") { self.one_of()? } else { Type::Any };
            fields.push(Field { name, optional, of });
            if !self.eat(",") && !self.eat(";") && !self.text[self.blanks()..].starts_with('}') {
                // TypeScript lets a line's end do.
                let between = &self.text[self.at..self.blanks()];
                if !between.contains('\n') {
                    let at = self.blanks();
                    return self.mistake(at, at + 1, "a `,` or the `}` of the type comes here", "");
                }
            }
        }
        Ok(Type::Fields(fields))
    }
}

// Which type a name is of.

/// Finds the types that the files name, and gives the props of a component that says `: BoatProps` what that has.
/// `imported` is what a name in a file is where it's from: `use parts::Size as S`. A mistake is told with its file.
pub(super) fn resolve(found: &mut Found, imported: impl Fn(&str, &str) -> String) -> Result<(), (Arc<str>, Mistake)> {
    let names: Vec<(String, Arc<str>)> = found.types.iter().map(|t| (t.name.clone(), t.file.clone())).collect();
    let find = |file: &Arc<str>, name: &str| {
        let here = names.iter().position(|(n, f)| n == name && f == file);
        here.or_else(|| {
            let name = imported(file, name);
            names.iter().position(|(n, _)| *n == name)
        })
    };
    for alias in &mut found.types {
        let file = alias.file.clone();
        alias.of.name_types(&|name| find(&file, name));
    }
    for signature in &mut found.signatures {
        let file = signature.file.clone();
        for prop in &mut signature.props {
            prop.of.name_types(&|name| find(&file, name));
        }
        let Some((of, span)) = &mut signature.of else { continue };
        of.name_types(&|name| find(&file, name));
        let wrong = |message: String, help: Option<String>| {
            let span = span.clone();
            Err((file.clone(), Mistake { span, message, help }))
        };
        let Some(fields) = of.fields_in(&found.types) else {
            return wrong(
                "a component's props are an object".into(),
                Some("its type is as `{ name: String, docked?: bool }`, or the name of one that is".into()),
            );
        };
        for prop in &mut signature.props {
            let Some(field) = fields.iter().find(|f| f.name == prop.name) else {
                let hint = suggest(&prop.name, fields.iter().map(|f| f.name.as_str()));
                return wrong(
                    format!("this type has no `{}`", prop.name),
                    hint.map(|near| format!("did you mean `{near}`?")),
                );
            };
            if prop.of == Type::Any {
                prop.of = field.of.clone();
            }
            if field.optional && prop.needed == Needed::Yes {
                prop.needed = Needed::Optional;
            }
        }
        for field in fields {
            if !signature.props.iter().any(|p| p.name == field.name) {
                signature.props.push(Prop {
                    name: field.name.clone(),
                    needed: if field.optional { Needed::Optional } else { Needed::Yes },
                    of: field.of.clone(),
                    default: None,
                    is_used: false,
                });
            }
        }
    }
    Ok(())
}

impl Type {
    fn name_types(&mut self, find: &dyn Fn(&str) -> Option<usize>) {
        match self {
            Type::Named(name) => {
                if let Some(i) = find(name) {
                    *self = Type::Alias(i);
                }
            }
            Type::List(of) => of.name_types(find),
            Type::OneOf(all) => all.iter_mut().for_each(|t| t.name_types(find)),
            Type::Fields(fields) => fields.iter_mut().for_each(|f| f.of.name_types(find)),
            _ => {}
        }
    }

    /// The type that this is another name of.
    fn followed<'a>(&'a self, types: &'a [Alias]) -> &'a Type {
        let mut of = self;
        // One that's only itself ends somewhere.
        for _ in 0..=types.len() {
            match of {
                Type::Alias(i) => of = &types[*i].of,
                _ => return of,
            }
        }
        &Type::Any
    }

    fn fields_in<'a>(&'a self, types: &'a [Alias]) -> Option<&'a [Field]> {
        match self.followed(types) {
            Type::Fields(fields) => Some(fields),
            _ => None,
        }
    }

    /// With its article, for a message.
    pub fn describe(&self, types: &[Alias]) -> String {
        match self {
            Type::Any => "anything".into(),
            Type::Text => "a `String`".into(),
            Type::Int => "an `i64`".into(),
            Type::Float => "an `f64`".into(),
            Type::Bool => "a `bool`".into(),
            Type::Function => "a function".into(),
            Type::Element => "something to show".into(),
            Type::Object | Type::Fields(_) => "an object".into(),
            Type::List(_) => "a list".into(),
            Type::Is(literal) => format!("`{literal}`"),
            Type::OneOf(all) => {
                let mut all: Vec<_> = all.iter().map(|t| t.describe(types)).collect();
                all.dedup();
                match all.pop() {
                    Some(last) if !all.is_empty() => format!("{} or {last}", all.join(", ")),
                    last => last.unwrap_or_default(),
                }
            }
            Type::Named(name) => format!("a `{name}`"),
            Type::Alias(i) => match self.followed(types) {
                Type::Fields(_) => format!("a `{}`", types[*i].name),
                of => of.describe(types),
            },
        }
    }

    /// The texts that it can be.
    fn texts<'a>(&'a self, types: &'a [Alias]) -> Vec<&'a str> {
        match self.followed(types) {
            Type::Is(Literal::Text(text)) => vec![text],
            Type::OneOf(all) => all.iter().flat_map(|t| t.texts(types)).collect(),
            _ => vec![],
        }
    }
}

// Whether a value is one.

thread_local! {
    /// How deep in lists and objects the value is that's looked at: one can be in itself.
    static DEPTH: Cell<usize> = const { Cell::new(0) };
}

/// What's wrong with a value.
pub(super) struct Wrong {
    /// Where in it: `.crew[2]`, or nothing for all of it.
    at: String,
    is: String,
}

impl Wrong {
    /// That this is wrong with prop `name` of component `function`.
    pub fn of_prop(&self, name: &str, function: &str) -> String {
        format!("`{name}{}` of `<{function}>` {}", self.at, self.is)
    }

    fn inside(mut self, at: String) -> Wrong {
        self.at.insert_str(0, &at);
        self
    }
}

impl Prop {
    /// `given` as what the prop is.
    pub fn fit(&self, given: &Value, types: &[Alias]) -> Result<Value, Wrong> {
        if self.needed == Needed::Optional {
            // Given as an option already, as a field of the app's may be.
            let inside = match given.borrow_ref::<Option<Value>>() {
                Ok(option) => match &*option {
                    Some(v) => v.clone(),
                    None => return Ok(given.clone()),
                },
                Err(_) if given.into_unit().is_ok() => return Ok(value(None::<Value>)),
                Err(_) => given.clone(),
            };
            return Ok(value(Some(self.of.fit(&inside, types)?)));
        }
        self.of.fit(given, types)
    }
}

impl Type {
    fn fit(&self, given: &Value, types: &[Alias]) -> Result<Value, Wrong> {
        let fits = match self {
            Type::Any => true,
            Type::Text => given.borrow_string_ref().is_ok(),
            Type::Int => given.as_integer::<i64>().is_ok(),
            Type::Float => match given.as_integer::<i64>() {
                // `size={3}` is as good as 3.0, and arithmetic with it needs the one.
                Ok(n) => return Ok(value(n as f64)),
                Err(_) => given.as_float().is_ok(),
            },
            Type::Bool => given.as_bool().is_ok(),
            Type::Function => is_function(given),
            Type::Object => given.borrow_ref::<Object>().is_ok(),
            Type::Element => shown(given.clone(), "a prop").is_ok(),
            Type::Named(name) => given.type_info().to_string().rsplit("::").next() == Some(name),
            Type::Is(literal) => literal.is(given),
            Type::OneOf(all) => return self.fit_one_of(all, given, types),
            Type::Alias(_) => match self.followed(types) {
                of @ Type::Fields(_) if given.borrow_ref::<Object>().is_ok() => return of.fit(given, types),
                Type::Fields(_) => false,
                of => return of.fit(given, types),
            },
            Type::List(of) => match given.borrow_ref::<rune::runtime::Vec>() {
                Ok(list) if **of != Type::Any => {
                    for (i, v) in list.iter().enumerate() {
                        within(|| of.fit(v, types)).map_err(|w| w.inside(format!("[{i}]")))?;
                    }
                    true
                }
                found => found.is_ok(),
            },
            Type::Fields(fields) => match given.borrow_ref::<Object>() {
                Ok(object) => {
                    for field in fields {
                        field.look_in(&object, types)?;
                    }
                    true
                }
                Err(_) => false,
            },
        };
        if fits {
            return Ok(given.clone());
        }
        Err(self.wrong(given, types))
    }

    fn fit_one_of(&self, all: &[Type], given: &Value, types: &[Alias]) -> Result<Value, Wrong> {
        // A whole number is an `i64` before it's made an `f64`.
        if let Some(fitting) = all.iter().find(|t| **t != Type::Float && t.fit(given, types).is_ok()) {
            return fitting.fit(given, types);
        }
        if all.contains(&Type::Float)
            && let Ok(v) = Type::Float.fit(given, types)
        {
            return Ok(v);
        }
        // `{ kind: "buoy", … } | { kind: "wreck", … }`: the one that its `kind` says is meant.
        if let Ok(object) = given.borrow_ref::<Object>() {
            let meant = |t: &&Type| {
                let fields = t.fields_in(types).unwrap_or_default();
                let mut fixed = fields.iter().filter_map(|f| match f.of.followed(types) {
                    Type::Is(literal) => Some(object.get(f.name.as_str()).is_some_and(|v| literal.is(v))),
                    _ => None,
                });
                fixed.next() == Some(true) && fixed.all(|is| is)
            };
            if let Some(Err(wrong)) = all.iter().find(meant).map(|t| t.fit(given, types)) {
                return Err(wrong);
            }
        }
        Err(self.wrong(given, types))
    }

    fn wrong(&self, given: &Value, types: &[Alias]) -> Wrong {
        let mut what = type_name(given);
        let mut hint = String::new();
        if let Ok(text) = given.borrow_string_ref() {
            let short: String = text.chars().take(40).collect();
            let end = if short.len() < text.len() { "…" } else { "" };
            what = format!("`\"{short}{end}\"`");
            // A letter or two is near to anything.
            let near = suggest(&text, self.texts(types)).filter(|_| text.len() > 2);
            if let Some(near) = near {
                hint = format!(": did you mean `\"{near}\"`?");
            }
        } else if let Ok(b) = given.as_bool() {
            what = format!("`{b}`");
        } else if let (Ok(n), Type::Is(_) | Type::OneOf(_)) = (given.as_integer::<i64>(), self.followed(types)) {
            what = format!("`{n}`");
        }
        Wrong {
            at: String::new(),
            is: format!("is {}, and not {what}{hint}", self.describe(types)),
        }
    }
}

impl Field {
    fn look_in(&self, object: &Object, types: &[Alias]) -> Result<(), Wrong> {
        let given = object.get(self.name.as_str());
        let is_none = |v: &Value| v.into_unit().is_ok() || v.borrow_ref::<Option<Value>>().is_ok_and(|o| o.is_none());
        match given {
            None if self.optional => Ok(()),
            Some(v) if self.optional && is_none(v) => Ok(()),
            None => Err(Wrong {
                at: String::new(),
                is: format!("needs `{}`, which is {}", self.name, self.of.describe(types)),
            }),
            Some(v) => {
                let inside = match v.borrow_ref::<Option<Value>>() {
                    Ok(option) if self.optional => option.clone().unwrap_or_else(|| v.clone()),
                    _ => v.clone(),
                };
                let fits = within(|| self.of.fit(&inside, types));
                fits.map(drop).map_err(|w| w.inside(format!(".{}", self.name)))
            }
        }
    }
}

/// `look`s at a value in another, when it's not too deep for it to be anything but in itself.
fn within(look: impl FnOnce() -> Result<Value, Wrong>) -> Result<Value, Wrong> {
    let depth = DEPTH.get();
    if depth >= 64 {
        return Ok(value(()));
    }
    DEPTH.set(depth + 1);
    let found = look();
    DEPTH.set(depth);
    found
}
