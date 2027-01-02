//! What a value is, as far as the code says without running: enough to know what can come after its `.`.

use std::cell::Cell;
use std::ops::Range;

use super::outline::{File, From, Kind, Local};
use super::project::{Project, Target};
use super::scan::What;
use super::words::{self, Word, word};
use crate::rnx::markup::Needed;
use crate::rnx::types::{Literal, Type};

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Shape {
    Unknown,
    Text,
    Int,
    Float,
    Bool,
    Char,
    /// Markup.
    Element,
    Function,
    List(Box<Shape>),
    /// `#{ … }`, with what it has.
    Object(Vec<(String, Shape)>),
    Option(Box<Shape>),
    Result(Box<Shape>),
    Iterator(Box<Shape>),
    /// `(a, b)`
    Tuple(Vec<Shape>),
    /// What `use_state` returns, and so on.
    State(Box<Shape>),
    Reducer(Box<Shape>),
    Ref(Box<Shape>),
    Resource(Box<Shape>),
    Timer,
    /// An element in the page.
    Node,
    Rect,
    /// What the handler of this name is given, or any.
    Event(String),
    /// What an error boundary's `fallback` is given.
    Caught,
    /// What a prop or a field is said to be, in this file.
    Of(Type, usize),
    /// A type of the app's own.
    App(String),
}

/// How many pieces of code are read for one answer. What calls itself ends here too.
const MOST: usize = 2000;
const DEEPEST: usize = 24;

pub(super) struct Infer<'a> {
    pub project: &'a Project,
    left: Cell<usize>,
    depth: Cell<usize>,
}

impl<'a> Infer<'a> {
    pub fn new(project: &'a Project) -> Infer<'a> {
        Infer {
            project,
            left: Cell::new(MOST),
            depth: Cell::new(0),
        }
    }

    /// Runs `f` if there's some left of what this may take.
    fn guarded(&self, f: impl FnOnce() -> Shape) -> Shape {
        if self.left.get() == 0 || self.depth.get() >= DEEPEST {
            return Shape::Unknown;
        }
        self.left.set(self.left.get() - 1);
        self.depth.set(self.depth.get() + 1);
        let shape = f();
        self.depth.set(self.depth.get() - 1);
        shape
    }

    fn file(&self, file: usize) -> &'a File {
        &self.project.files[file]
    }

    /// What the chain that ends with token `last` is: `game.boats()` for its `)`.
    pub fn ending_at(&self, file: usize, last: usize) -> Shape {
        let start = start_of_chain(self.file(file), last);
        self.value(file, start..last + 1)
    }

    /// What the code `at` comes to, which are tokens of file `file`.
    pub fn value(&self, file: usize, at: Range<usize>) -> Shape {
        self.guarded(|| self.expression(file, at))
    }

    fn expression(&self, file: usize, at: Range<usize>) -> Shape {
        let f = self.file(file);
        let Range { mut start, end } = at;
        while start < end
            && (f.tokens[start].what == What::Comment || matches!(f.str(start), "move" | "async" | "-" | "*"))
        {
            start += 1;
        }
        if start >= end {
            return Shape::Unknown;
        }
        if f.is(start, '!') {
            return Shape::Bool;
        }
        let depth = f.tokens[start].depth;
        match f.str(start) {
            "if" | "match" => return self.branches(file, start..end),
            "{" => return self.block(file, start),
            "|" => return Shape::Function,
            _ => {}
        }
        // An operator, which isn't in any brackets
        let is_tag = f.is(start, '<');
        for i in start + 1..end {
            if is_tag || f.tokens[i].depth != depth {
                continue;
            }
            let What::Sign(sign) = f.tokens[i].what else {
                match f.str(i) {
                    "as" if f.str(i + 1) == "f64" => return Shape::Float,
                    "as" => return Shape::Int,
                    _ => continue,
                }
            };
            let is_path = f.is(i - 1, ':') || f.is(i + 1, ':');
            match sign {
                '=' | '&' | '|' => return Shape::Bool,
                '<' | '>' if !is_path && !is_generic(f, i) => return Shape::Bool,
                '.' if f.is(i + 1, '.') => return Shape::Iterator(Box::new(Shape::Int)),
                '+' | '-' | '*' | '/' | '%' => {
                    let first = self.value(file, start..i);
                    return match first {
                        Shape::Unknown => self.value(file, i + 1..end),
                        _ => first,
                    };
                }
                _ => {}
            }
        }
        self.chain(file, start..end)
    }

    /// The first branch of an `if` or a `match` that says what it is.
    fn branches(&self, file: usize, at: Range<usize>) -> Shape {
        let f = self.file(file);
        let depth = f.tokens[at.start].depth;
        let is_block = |i: &usize| f.tokens[*i].depth == depth && f.is(*i, '{') && !f.is(i - 1, '#');
        let mut blocks = at.clone().skip(1).filter(is_block);
        if f.str(at.start) == "if" {
            return blocks
                .map(|i| self.block(file, i))
                .find(is_known)
                .unwrap_or(Shape::Unknown);
        }
        let Some(open) = blocks.next() else {
            return Shape::Unknown;
        };
        let close = f.close_of(open);
        let arms = (open + 1..close).filter(|&i| f.tokens[i].depth == depth + 1 && f.is(i, '=') && f.is(i + 1, '>'));
        let found = arms.map(|i| {
            let end = (i + 2..close).find(|&i| f.tokens[i].depth == depth + 1 && f.is(i, ','));
            self.value(file, i + 2..end.unwrap_or(close))
        });
        let mut found = found.filter(is_known);
        found.next().unwrap_or(Shape::Unknown)
    }

    /// What the block that starts at token `open` ends with.
    pub fn block(&self, file: usize, open: usize) -> Shape {
        let f = self.file(file);
        let close = f.close_of(open);
        let depth = f.tokens[open].depth + 1;
        let mut start = open + 1;
        let mut has_tags = false;
        let mut i = start;
        while i < close {
            let token = &f.tokens[i];
            if token.depth == depth {
                match token.what {
                    What::Sign(';') => (start, has_tags) = (i + 1, false),
                    // The end of a statement that's a block, if nothing goes on with it
                    What::Sign('}')
                        if !matches!(f.str(i + 1), "." | "else" | "?" | ")" | "}") && !is_object(f, i) && !has_tags =>
                    {
                        if i + 1 < close {
                            start = i + 1;
                        }
                    }
                    What::Tag if f.str(i) == "style" => {
                        // `<style>…</style>`, which nothing is shown for
                        while i + 1 < close && f.tokens[i].what != What::Close {
                            i += 1;
                        }
                        i += 1;
                        start = i + 1;
                    }
                    What::Tag => has_tags = true,
                    _ => {}
                }
            }
            i += 1;
        }
        if has_tags && f.is(start, '<') {
            return Shape::Element;
        }
        self.value(file, start..close)
    }

    /// `game.boats()[0].name`
    fn chain(&self, file: usize, at: Range<usize>) -> Shape {
        let f = self.file(file);
        let Range { start, end } = at;
        let token = &f.tokens[start];
        let mut i = start + 1;
        let mut shape = match token.what {
            What::Text => match f.str(start).starts_with('\'') {
                true => Shape::Char,
                false => Shape::Text,
            },
            What::Number if f.str(start).contains('.') || f.str(start).ends_with("f64") => Shape::Float,
            What::Number => Shape::Int,
            What::Sign('<') => return Shape::Element,
            What::Sign('`') => {
                i = f.close_of(start) + 1;
                Shape::Text
            }
            What::Sign('[') => {
                i = f.close_of(start) + 1;
                let first = self.parts(file, start).first().cloned();
                Shape::List(Box::new(first.map_or(Shape::Unknown, |at| self.value(file, at))))
            }
            What::Sign('(') => {
                i = f.close_of(start) + 1;
                let parts = self.parts(file, start);
                match &parts[..] {
                    [one] => self.value(file, one.clone()),
                    _ => Shape::Tuple(parts.into_iter().map(|at| self.value(file, at)).collect()),
                }
            }
            What::Sign('#') => {
                i = f.close_of(start + 1) + 1;
                self.object(file, start + 1)
            }
            What::Word => {
                let mut last = start;
                while f.is(last + 1, ':')
                    && f.is(last + 2, ':')
                    && f.tokens.get(last + 3).is_some_and(|t| t.what == What::Word)
                {
                    last += 3;
                }
                i = last + 1;
                if f.is(i, '!') && f.is(i + 1, '(') {
                    i = f.close_of(i + 1) + 1;
                    Shape::Text
                } else if f.is(i, '(') {
                    let open = i;
                    i = f.close_of(open) + 1;
                    self.call(file, last, open)
                } else {
                    self.named(file, last)
                }
            }
            _ => Shape::Unknown,
        };
        while i < end {
            match f.tokens[i].what {
                What::Sign('?') => {
                    shape = self.inside(shape);
                    i += 1;
                }
                What::Sign('[') => {
                    shape = self.each(shape);
                    i = f.close_of(i) + 1;
                }
                What::Sign('(') => {
                    shape = Shape::Unknown;
                    i = f.close_of(i) + 1;
                }
                What::Sign('.') => {
                    let name = i + 1;
                    i += 2;
                    // `.collect::<Vec>()`, whose type is a tag to what reads the file
                    while i < end && !f.is(i, '(') && !f.is(i, '.') && !f.is(i, '?') {
                        i += 1;
                    }
                    let open = f.is(i, '(').then_some(i).filter(|_| i < end);
                    if let Some(open) = open {
                        i = f.close_of(open) + 1;
                    }
                    shape = self.member(file, &shape, f.str(name), open);
                }
                _ => i += 1,
            }
        }
        shape
    }

    /// The pieces between the commas of the bracket that token `open` is.
    pub fn parts(&self, file: usize, open: usize) -> Vec<Range<usize>> {
        let f = self.file(file);
        let close = f.close_of(open);
        let depth = f.tokens[open].depth + 1;
        let mut parts = vec![];
        let mut start = open + 1;
        let mut is_closure = false;
        for i in open + 1..close {
            // `|a, b|` has one of its own.
            is_closure ^= f.is(i, '|') && f.tokens[i].depth == depth;
            if f.is(i, ',') && f.tokens[i].depth == depth && !is_closure {
                parts.push(start..i);
                start = i + 1;
            }
        }
        if start < close {
            parts.push(start..close);
        }
        parts
    }

    /// The object whose `{` is token `open`.
    fn object(&self, file: usize, open: usize) -> Shape {
        let f = self.file(file);
        let parts = self.parts(file, open).into_iter().filter(|at| !at.is_empty());
        let fields = parts.map(|at| {
            let name = f.str(at.start).trim_matches('"').to_owned();
            let value = match f.is(at.start + 1, ':') {
                true => at.start + 2..at.end,
                // `#{ name }`
                false => at,
            };
            (name, self.value(file, value))
        });
        Shape::Object(fields.collect())
    }

    /// What the function returns that's called with the brackets at token `open`. Its name is token `name`.
    fn call(&self, file: usize, name: usize, open: usize) -> Shape {
        let f = self.file(file);
        let given = |i: usize| self.parts(file, open).get(i).cloned();
        let first = || given(0).map_or(Shape::Unknown, |at| self.made(file, at));
        match f.str(name) {
            "Some" => return Shape::Option(Box::new(first())),
            "Ok" => return Shape::Result(Box::new(first())),
            _ => {}
        }
        if let Some(Target::Item(f, i)) = self.project.find(file, &self.project.path_to(file, name)) {
            let item = self.project.item((f, i));
            return match item.kind == Kind::Function && !item.body.is_empty() {
                true => self.guarded(|| self.block(f, item.body.start)),
                false => Shape::Unknown,
            };
        }
        if let Some(local) = f.variable(f.str(name), f.tokens[name].at.start) {
            // `let add = |a, b| …;`
            let From::Let(at) = &local.from else {
                return Shape::Unknown;
            };
            return self.made(file, at.clone());
        }
        let Some(hook) = word(words::HOOKS, f.str(name)) else {
            return Shape::Unknown;
        };
        match hook.gives {
            "state" => Shape::State(Box::new(first())),
            "reducer" => Shape::Reducer(Box::new(given(1).map_or(Shape::Unknown, |at| self.value(file, at)))),
            "ref" => Shape::Ref(Box::new(match given(0) {
                Some(at) => self.made(file, at),
                None => Shape::Node,
            })),
            "resource" => Shape::Resource(Box::new(match first() {
                // What it has is what `load` has once it went well.
                Shape::Result(of) => *of,
                of => of,
            })),
            "context" => {
                let name = given(0).map(|at| f.str(at.start).trim_matches('"').to_owned());
                name.map_or(Shape::Unknown, |name| self.provided(&name))
            }
            "call" => first(),
            gives => simple(gives).unwrap_or(Shape::Unknown),
        }
    }

    /// What `at` is, or what it returns when it's a function.
    fn made(&self, file: usize, at: Range<usize>) -> Shape {
        let f = self.file(file);
        if !f.is(at.start, '|') {
            return self.value(file, at);
        }
        let end = (at.start + 1..at.end).find(|&i| f.is(i, '|'));
        end.map_or(Shape::Unknown, |end| self.value(file, end + 1..at.end))
    }

    /// What a `<Provide>` gives as `name`.
    fn provided(&self, name: &str) -> Shape {
        self.given_to("Provide", name)
            .map_or(Shape::Unknown, |(file, at)| self.value(file, at))
    }

    /// The code that the first `<tag name={…}>` of the files has for attribute `name`.
    fn given_to(&self, tag: &str, name: &str) -> Option<(usize, Range<usize>)> {
        self.project.files.iter().enumerate().find_map(|(number, f)| {
            let is_it = |&i: &usize| f.tokens[i].what == What::Tag && f.str(i).rsplit("::").next() == Some(tag);
            let mut tags = (0..f.tokens.len()).filter(is_it);
            tags.find_map(|tag| {
                let depth = f.tokens[tag].depth + 1;
                let inside = (tag + 1..f.tokens.len()).take_while(|&i| f.tokens[i].depth >= depth);
                let mut named = inside.filter(|&i| f.tokens[i].what == What::Attribute && f.str(i) == name);
                let at = named.find(|&i| f.is(i + 1, '=') && f.is(i + 2, '{'))?;
                Some((number, at + 3..f.close_of(at + 2)))
            })
        })
    }

    /// What the name at token `at` is, which isn't called.
    fn named(&self, file: usize, at: usize) -> Shape {
        let f = self.file(file);
        match f.str(at) {
            "true" | "false" => return Shape::Bool,
            "None" => return Shape::Option(Box::new(Shape::Unknown)),
            _ => {}
        }
        let path = self.project.path_to(file, at);
        if let [name] = &path[..]
            && let Some(local) = f.variable(name, f.tokens[at].at.start)
        {
            return self.variable(file, local);
        }
        let Some(Target::Item(f, i)) = self.project.find(file, &path) else {
            return Shape::Unknown;
        };
        let item = self.project.item((f, i));
        let file = self.file(f);
        match item.kind {
            Kind::Function => Shape::Function,
            Kind::Const => {
                let from = file.tokens.partition_point(|t| t.at.start < item.at.end);
                let to = file.tokens.partition_point(|t| t.at.start < item.all.end);
                let equals = (from..to).find(|&i| file.is(i, '='));
                equals.map_or(Shape::Unknown, |i| {
                    self.value(f, i + 1..to - usize::from(file.is(to - 1, ';')))
                })
            }
            _ => Shape::Unknown,
        }
    }

    pub fn variable(&self, file: usize, local: &Local) -> Shape {
        self.guarded(|| match &local.from {
            From::Let(at) => self.value(file, at.clone()),
            From::Inside(at) => self.inside(self.value(file, at.clone())),
            From::Loop(at) => self.each(self.value(file, at.clone())),
            From::Closure(open, number) => self.argument(file, *open, *number),
            From::Prop(item) => self.prop(file, *item, &local.name),
            From::Part(of, number) => match self.each_or(file, of) {
                Shape::Tuple(all) => all.into_iter().nth(*number).unwrap_or(Shape::Unknown),
                _ => Shape::Unknown,
            },
            From::Other => Shape::Unknown,
        })
    }

    /// What's taken apart by a pattern with several names.
    fn each_or(&self, file: usize, of: &From) -> Shape {
        match of {
            From::Loop(at) => self.each(self.value(file, at.clone())),
            From::Let(at) => self.value(file, at.clone()),
            From::Closure(open, number) => self.argument(file, *open, *number),
            _ => Shape::Unknown,
        }
    }

    /// What prop `name` of the component is that's item `item`.
    fn prop(&self, file: usize, item: usize, name: &str) -> Shape {
        let item = self.project.item((file, item));
        let Some(prop) = item
            .props
            .as_ref()
            .and_then(|s| s.props.iter().find(|p| p.name == name))
        else {
            return match name {
                "children" => Shape::Element,
                _ => Shape::Unknown,
            };
        };
        let of = match (&prop.of, &prop.default) {
            (Type::Any, Some((literal, _))) => Shape::Of(Type::Is(literal.clone()), file),
            // It doesn't say. What the first one is given is as good a guess as any.
            (Type::Any, None) => match self.given_to(&item.name, name) {
                Some((file, at)) => self.value(file, at),
                None => Shape::Unknown,
            },
            (of, _) => Shape::Of(of.clone(), file),
        };
        match prop.needed {
            Needed::Optional => Shape::Option(Box::new(of)),
            _ => of,
        }
    }

    /// What the closure that starts at token `open` is given as its argument of this number.
    fn argument(&self, file: usize, open: usize, number: usize) -> Shape {
        let f = self.file(file);
        let Some(before) = open.checked_sub(1) else {
            return Shape::Unknown;
        };
        // `onclick={|e| …}`
        if f.is(before, '{') && f.is(before.wrapping_sub(1), '=') {
            return self.of_attribute(f.str(before.wrapping_sub(2)));
        }
        // `let buy = |e| …;`, and `onsubmit={buy}`
        if f.is(before, '=') && before >= 2 && f.str(before - 2) == "let" {
            let name = f.str(before - 1);
            let is_given = |&i: &usize| {
                f.tokens[i].what == What::Attribute
                    && f.is(i + 1, '=')
                    && f.is(i + 2, '{')
                    && f.str(i + 3) == name
                    && f.is(i + 4, '}')
            };
            let given = (open..f.tokens.len()).find(is_given);
            return given.map_or(Shape::Unknown, |i| self.of_attribute(f.str(i)));
        }
        // `use_event("onkeydown", |e| …)`, `boats.iter().map(|b| …)`
        let depth = f.tokens[open].depth;
        let Some(call) = (0..open).rev().find(|&i| f.tokens[i].depth < depth) else {
            return Shape::Unknown;
        };
        if !f.is(call, '(') || call == 0 {
            return Shape::Unknown;
        }
        let name = f.str(call - 1);
        if call >= 2 && f.is(call - 2, '.') && call >= 3 {
            let of = self.ending_at(file, call - 3);
            return match (self.settled(of), name) {
                (Shape::State(of) | Shape::Option(of) | Shape::Result(of), _) => *of,
                (_, "fold") if number == 0 => self
                    .parts(file, call)
                    .first()
                    .map_or(Shape::Unknown, |at| self.value(file, at.clone())),
                (
                    of,
                    "sort_by" | "map" | "filter" | "filter_map" | "flat_map" | "find" | "any" | "all" | "fold"
                    | "position",
                ) => self.each(of),
                _ => Shape::Unknown,
            };
        }
        let given = self.parts(file, call);
        match name {
            "use_event" => Shape::Event(
                given
                    .first()
                    .map_or("", |at| f.str(at.start))
                    .trim_matches('"')
                    .to_owned(),
            ),
            "use_frame" => Shape::Float,
            "use_reducer" if number == 0 => given.get(1).map_or(Shape::Unknown, |at| self.value(file, at.clone())),
            _ => Shape::Unknown,
        }
    }

    /// What a function is given that's given as attribute `name`.
    fn of_attribute(&self, name: &str) -> Shape {
        match name {
            "fallback" => Shape::Caught,
            "ref" => Shape::Node,
            _ if name.starts_with("on:") || crate::rnx::events::NAMES.contains(&name) => Shape::Event(name.to_owned()),
            _ => Shape::Unknown,
        }
    }

    /// `of` with a type's name followed, and in the form that what's made here has.
    pub fn settled(&self, of: Shape) -> Shape {
        let Shape::Of(of, file) = of else { return of };
        match of {
            Type::Text => Shape::Text,
            Type::Int => Shape::Int,
            Type::Float => Shape::Float,
            Type::Bool => Shape::Bool,
            Type::Function => Shape::Function,
            Type::Element => Shape::Element,
            Type::Is(Literal::Text(_)) => Shape::Text,
            Type::Is(Literal::Int(_)) => Shape::Int,
            Type::Is(Literal::Float(_)) => Shape::Float,
            Type::Is(Literal::Bool(_)) => Shape::Bool,
            Type::List(of) => Shape::List(Box::new(Shape::Of(*of, file))),
            Type::Named(name) => match self.project.type_of(file, &name) {
                Some((f, i)) => {
                    let of = self.project.item((f, i)).of.clone().unwrap_or(Type::Any);
                    self.guarded(|| self.settled(Shape::Of(of, f)))
                }
                None => Shape::App(name),
            },
            Type::OneOf(all) => {
                let mut all = all
                    .into_iter()
                    .map(|of| self.guarded(|| self.settled(Shape::Of(of, file))));
                let first = all.next().unwrap_or(Shape::Unknown);
                match all.all(|other| other == first) {
                    true => first,
                    false => Shape::Unknown,
                }
            }
            Type::Fields(fields) => {
                let fields = fields.into_iter().map(|field| {
                    let of = Shape::Of(field.of, file);
                    let of = if field.optional {
                        Shape::Option(Box::new(of))
                    } else {
                        of
                    };
                    (field.name, of)
                });
                Shape::Object(fields.collect())
            }
            Type::Any | Type::Object | Type::Alias(_) => Shape::Unknown,
        }
    }

    /// The values that `of` is one of, as they're written, when it's said which.
    pub fn literals(&self, of: &Shape) -> Vec<String> {
        let mut found = vec![];
        self.add_literals(of, 0, &mut found);
        found
    }

    fn add_literals(&self, of: &Shape, depth: usize, found: &mut Vec<String>) {
        if depth > DEEPEST {
            return;
        }
        match of {
            Shape::Of(Type::Is(literal), _) => found.push(literal.to_string()),
            Shape::Of(Type::OneOf(all), file) => {
                all.iter()
                    .for_each(|of| self.add_literals(&Shape::Of(of.clone(), *file), depth + 1, found));
            }
            Shape::Of(Type::Bool, _) => found.extend(["true".into(), "false".into()]),
            Shape::Of(Type::Named(name), file) => {
                if let Some((f, i)) = self.project.type_of(*file, name)
                    && let Some(of) = &self.project.item((f, i)).of
                {
                    self.add_literals(&Shape::Of(of.clone(), f), depth + 1, found);
                }
            }
            Shape::Option(of) => self.add_literals(of, depth + 1, found),
            _ => {}
        }
    }

    /// What's in a `Some` or an `Ok`.
    fn inside(&self, of: Shape) -> Shape {
        match self.settled(of) {
            Shape::Option(of) | Shape::Result(of) => *of,
            _ => Shape::Unknown,
        }
    }

    /// What a `for` over it gives.
    pub fn each(&self, of: Shape) -> Shape {
        match self.settled(of) {
            Shape::List(of) | Shape::Iterator(of) | Shape::Option(of) => *of,
            _ => Shape::Unknown,
        }
    }

    /// What `.name` of `of` is, or what it returns when it's called with the brackets at token `open`.
    fn member(&self, file: usize, of: &Shape, name: &str, open: Option<usize>) -> Shape {
        let of = self.settled(of.clone());
        if name == "await" {
            return of;
        }
        match &of {
            Shape::Object(fields) => {
                if let Some((_, of)) = fields.iter().find(|(n, _)| n == name) {
                    return if open.is_some() { Shape::Unknown } else { of.clone() };
                }
            }
            Shape::Tuple(all) => {
                let number = name.parse().ok().and_then(|n: usize| all.get(n));
                return number.cloned().unwrap_or(Shape::Unknown);
            }
            _ => {}
        }
        let Some(word) = members(&of).into_iter().find(|w| w.name == name) else {
            return Shape::Unknown;
        };
        let called = || {
            let first = open.and_then(|open| self.parts(file, open).first().cloned());
            first.map_or(Shape::Unknown, |at| self.made(file, at))
        };
        self.gives(word.gives, &of, &called)
    }

    /// What `gives` of a table is, for `of`. `called` is what the function returns that it was given.
    fn gives(&self, gives: &str, of: &Shape, called: &dyn Fn() -> Shape) -> Shape {
        let it = || match of {
            Shape::State(it)
            | Shape::Reducer(it)
            | Shape::Ref(it)
            | Shape::Resource(it)
            | Shape::List(it)
            | Shape::Option(it)
            | Shape::Result(it)
            | Shape::Iterator(it) => (**it).clone(),
            _ => Shape::Unknown,
        };
        if let Some(gives) = gives.strip_suffix('?') {
            return Shape::Option(Box::new(self.gives(gives, of, called)));
        }
        if let Some(gives) = gives.strip_prefix("iter ") {
            return Shape::Iterator(Box::new(self.gives(gives, of, called)));
        }
        match gives {
            "it" => it(),
            "[it]" => Shape::List(Box::new(it())),
            "same" => of.clone(),
            "call" => called(),
            "inner" => self.inside(called()),
            "counted" => Shape::Tuple(vec![Shape::Int, it()]),
            "pair" => Shape::Tuple(vec![Shape::Text, Shape::Text]),
            "result" => Shape::Result(Box::new(it())),
            _ => simple(gives).unwrap_or(Shape::Unknown),
        }
    }

    /// How a type is written that is this: what a `hover` says.
    pub fn code(&self, of: &Shape) -> String {
        let of_it = |name: &str, it: &Shape| match self.code(it) {
            it if it == "_" => name.to_owned(),
            it => format!("{name}<{it}>"),
        };
        match of {
            Shape::Unknown => "_".into(),
            Shape::Text => "String".into(),
            Shape::Int => "i64".into(),
            Shape::Float => "f64".into(),
            Shape::Bool => "bool".into(),
            Shape::Char => "char".into(),
            Shape::Element => "Element".into(),
            Shape::Function => "Fn".into(),
            Shape::List(it) => of_it("Vec", it),
            Shape::Object(fields) => {
                let fields: Vec<_> = fields
                    .iter()
                    .map(|(name, of)| format!("{name}: {}", self.code(of)))
                    .collect();
                if fields.is_empty() {
                    "{}".into()
                } else {
                    format!("{{ {} }}", fields.join(", "))
                }
            }
            Shape::Option(it) => of_it("Option", it),
            Shape::Result(it) => of_it("Result", it),
            Shape::Iterator(it) => of_it("Iterator", it),
            Shape::Tuple(all) => {
                let all: Vec<_> = all.iter().map(|of| self.code(of)).collect();
                format!("({})", all.join(", "))
            }
            Shape::State(it) => of_it("State", it),
            Shape::Reducer(it) => of_it("Reducer", it),
            Shape::Ref(it) => of_it("Ref", it),
            Shape::Resource(it) => of_it("Resource", it),
            Shape::Timer => "Timer".into(),
            Shape::Node => "Node".into(),
            Shape::Rect => "Rect".into(),
            Shape::Event(name) => match name.is_empty() {
                true => "Event".into(),
                false => format!("Event<{name}>"),
            },
            Shape::Caught => "Caught".into(),
            Shape::Of(of, _) => code_of(of),
            Shape::App(name) => name.clone(),
        }
    }
}

fn is_known(of: &Shape) -> bool {
    !matches!(of, Shape::Unknown | Shape::Option(_) if *of == Shape::Unknown || *of == Shape::Option(Box::new(Shape::Unknown)))
}

fn simple(gives: &str) -> Option<Shape> {
    Some(match gives {
        "text" => Shape::Text,
        "int" => Shape::Int,
        "float" => Shape::Float,
        "bool" => Shape::Bool,
        "char" => Shape::Char,
        "node" => Shape::Node,
        "rect" => Shape::Rect,
        "timer" => Shape::Timer,
        _ => return None,
    })
}

/// What can come after the `.` of `of`, which is settled, besides the fields of an object.
pub(super) fn members(of: &Shape) -> Vec<Word> {
    let table = match of {
        Shape::Text => words::TEXT,
        Shape::Int => words::INT,
        Shape::Float => words::FLOAT,
        Shape::Char => words::CHAR,
        Shape::List(_) => words::LIST,
        Shape::Object(_) => words::OBJECT,
        Shape::Option(_) => words::OPTION,
        Shape::Result(_) => words::RESULT,
        Shape::Iterator(_) => words::ITERATOR,
        Shape::State(_) => words::STATE,
        Shape::Reducer(_) => words::REDUCER,
        Shape::Ref(_) => words::REF,
        Shape::Resource(_) => words::RESOURCE,
        Shape::Timer => words::TIMER,
        Shape::Node => words::NODE,
        Shape::Rect => words::RECT,
        Shape::Caught => words::CAUGHT,
        Shape::Event(name) => return words::of_event(name).chain(words::words(words::EVENT)).collect(),
        _ => return vec![],
    };
    words::words(table).collect()
}

/// A type as a file has it.
pub(super) fn code_of(of: &Type) -> String {
    match of {
        Type::Any | Type::Alias(_) => "_".into(),
        Type::Text => "String".into(),
        Type::Int => "i64".into(),
        Type::Float => "f64".into(),
        Type::Bool => "bool".into(),
        Type::Function => "Fn".into(),
        Type::Element => "Element".into(),
        Type::Object => "Object".into(),
        Type::List(of) => format!("Vec<{}>", code_of(of)),
        Type::Is(literal) => literal.to_string(),
        Type::OneOf(all) => all.iter().map(code_of).collect::<Vec<_>>().join(" | "),
        Type::Named(name) => name.clone(),
        Type::Fields(fields) => {
            let fields = fields
                .iter()
                .map(|f| format!("{}{}: {}", f.name, if f.optional { "?" } else { "" }, code_of(&f.of)));
            format!("{{ {} }}", fields.collect::<Vec<_>>().join(", "))
        }
    }
}

/// Whether the `<` or `>` at token `i` is of `collect::<Vec<i64>>()`.
fn is_generic(f: &File, i: usize) -> bool {
    f.tokens[..i]
        .iter()
        .enumerate()
        .rev()
        .take(8)
        .any(|(i, t)| t.what == What::Sign('<') && i > 0 && f.is(i - 1, ':'))
}

/// Whether the `}` at token `close` is that of a `#{ … }`.
fn is_object(f: &File, close: usize) -> bool {
    let depth = f.tokens[close].depth;
    let open = (0..close).rev().find(|&i| f.tokens[i].depth == depth && f.is(i, '{'));
    open.is_some_and(|i| i > 0 && f.is(i - 1, '#'))
}

/// The first token of the chain that ends with token `last`.
pub(super) fn start_of_chain(f: &File, last: usize) -> usize {
    let mut i = last;
    loop {
        // What closes goes with what opened it.
        if matches!(f.tokens[i].what, What::Sign(')' | ']' | '}' | '`')) {
            let depth = f.tokens[i].depth;
            let opens = |c: char| matches!((c, f.str(i)), ('(', ")") | ('[', "]") | ('{', "}") | ('`', "`"));
            let is_open =
                |&j: &usize| f.tokens[j].depth == depth && matches!(f.tokens[j].what, What::Sign(c) if opens(c));
            i = (0..i).rev().find(is_open).unwrap_or(0);
            if i > 0 && f.is(i, '{') && f.is(i - 1, '#') {
                return i - 1;
            }
            let is_called = i > 0
                && (f.tokens[i - 1].what == What::Word
                    || matches!(f.tokens[i - 1].what, What::Sign(')' | ']' | '?' | '!')));
            // `collect::<Vec>()`
            let is_typed = i > 1 && f.is(i - 1, '>') && f.is(i, '(');
            if is_typed {
                let word = (0..i).rev().find(|&j| f.is(j, ':') && f.is(j.wrapping_sub(1), ':'));
                i = word.map_or(i, |j| j.saturating_sub(2));
            } else if is_called && !f.is(i, '`') && !super::scan::BEFORE_VALUE.contains(&f.str(i - 1)) {
                i -= 1;
                continue;
            }
        } else if f.is(i, '?') || f.is(i, '!') {
            if i == 0 {
                return 0;
            }
            i -= 1;
            continue;
        }
        // At the start of a name or value: on with what's before its `.` or `::`.
        if i >= 2 && f.is(i - 1, '.') && !f.is(i - 2, '.') {
            i -= 2;
        } else if i >= 3 && f.is(i - 1, ':') && f.is(i - 2, ':') {
            i -= 3;
        } else {
            return i;
        }
    }
}
