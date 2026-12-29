//! Working out `if()`, `inherit()`, `attr()` and calls of `@function`s (`--name()`), with the `var()`s in and around them.
//!
//! A value with one of these is kept as written, as one with a `var()` is, and an element's cascade puts text in its
//! place here. What a `var()` alone needs is an element's custom properties; these need more: the parent's, the element's attributes, the
//! registered properties, the host's environment, and for a function its own arguments and variables, each a [`Frame`]
//! over the one it was called from. So a custom property with one of them is worked out on the element that declares
//! it, before anything inherits it: [`super::substitute`], which has no parent to ask, never meets one.
//!
//! A value that needs itself is a cycle, and everything on the way round it is invalid, fallbacks or not, as
//! css-values-5 has it. That's told from the guards: what's being worked out now, innermost last.

use std::sync::Arc;

use super::functions::{self, Against};
use super::resolve::push_apart;
use super::rollback::ScopedDecl;
use super::{Ctx, Declared};
use crate::dom::{Diagnostic, SourceId, Span};
use crate::style::calc::tree::Siblings;
use crate::style::computed::ComputedStyle;
use crate::style::function::{
    As, Function, Functions, Reference, argument, calls, dashed, media_test, span_text, split, top_level, trim,
};
use crate::style::layers::Placement;
use crate::style::media::{Environment, Truth};
use crate::style::property::{Invalid, Item, Registry, Syntax, Value, string};
use crate::style::props::{CssWide, Decl};
use crate::style::sheet::components;
use crate::style::token::{Tok, Token, name_eq, name_value, tokenize};
use crate::style::told;
use crate::style::values::Root;

/// How deep values may nest in each other: calls in calls, and custom properties in custom properties.
const DEPTH: u32 = 48;

/// How many substitutions one value may take, and how long it may grow: functions that call functions twice each
/// double with each level.
const STEPS: u32 = 4096;
const LENGTH: usize = 1 << 16;

/// How many bytes of text one value may be worked out from, counting what's read again each time: long functions and
/// custom properties that many tests or calls ask for. It's 1 KB for each of [`STEPS`], and 64 of the longest values.
const READ: usize = 1 << 22;

#[cfg(test)]
thread_local! {
    /// How many bytes were read on this thread.
    pub(super) static ALL_READ: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

type Custom = [(Arc<str>, Arc<str>)];

/// What calls on an element are worked out with.
pub(crate) struct Element<'a> {
    /// Its custom properties: as they're declared while they're worked out themselves, and after that as computed.
    pub(crate) custom: &'a Custom,
    pub(crate) around: Around<'a>,
    /// While its custom properties are worked out: whether it declares one, so that a registered one it doesn't
    /// declare, and that doesn't inherit, has its initial value and not the parent's.
    pub(crate) declares: Option<&'a dyn Fn(&str) -> bool>,
    /// What `env()` and `light-dark()` are, once its color scheme is known.
    pub(crate) against: Option<Against<'a>>,
}

/// Why a value came to nothing, the first reason found.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Failure {
    /// A custom property that isn't defined, with no fallback.
    Undefined(String),
    /// No `@function` of this name.
    NoFunction(String),
    /// A call that doesn't fit the function: how it's called, and what's wrong.
    Arguments(String, String),
    /// A function or registered property whose value isn't of its type: which, the value, and the type.
    Type(String, String, String),
    /// An `attr()` that found nothing, with no fallback: the attribute, and what it isn't when it's there.
    Attribute(String, Option<String>),
    /// An `attr()` of a type that Ruin doesn't read.
    Unsupported(String),
    /// A URL that an attribute gave or chose.
    Url(String),
    /// What `random-item()` starts with, which doesn't say what shares its choice.
    Key(String),
    Cycle(String),
    /// It takes too much work, or nests too deep.
    TooLong,
}

impl Failure {
    /// What to tell the author of a declaration of `name` at `span` that came to nothing for this.
    pub(crate) fn diagnostic(&self, name: &str, functions: &Functions, source: SourceId, span: Span) -> Diagnostic {
        let error = |code, message: String| Diagnostic::error(code, source, span, told::bare(&message).into_owned());
        match self {
            Failure::Undefined(v) => error(
                "undefined-variable",
                format!("`{name}` refers to `{v}`, a custom property that isn't defined here"),
            )
            .with_help("define it on this element or an ancestor (`:root { --name: value }`), or give a fallback"),
            Failure::NoFunction(f) => error("undefined-function", format!("no `@function` is named `{f}`")).with_help(
                match crate::dom::diag::suggest(f, functions.names()) {
                    Some(s) => format!("did you mean `{s}()`?"),
                    None => format!("define it: `@function {f}(...) {{ result: ... }}`"),
                },
            ),
            Failure::Arguments(signature, wrong) => error(
                "function-arguments",
                format!("`{signature}` can't be called like this: {wrong}"),
            )
            .with_help("give a parameter a default (`--name: value`) to let calls leave it out"),
            Failure::Type(what, value, syntax) => error(
                "wrong-type",
                format!("`{what}` comes to `{value}`, which isn't of its type `{syntax}`"),
            ),
            Failure::Attribute(a, None) => error(
                "undefined-attribute",
                format!("`{name}` reads the attribute `{a}`, which the element doesn't have"),
            )
            .with_help("give `attr()` a fallback for elements without it: `attr(name px, 10px)`"),
            Failure::Attribute(a, Some(what)) => error(
                "wrong-type",
                format!("`{name}` reads the attribute `{a}`, which isn't {what}"),
            )
            .with_help("give `attr()` a fallback for when it isn't: `attr(name px, 10px)`"),
            Failure::Unsupported(t) => error(
                "unsupported-value",
                format!("`{name}` reads an attribute as `{t}`, which Ruin doesn't do yet"),
            ),
            Failure::Url(a) => error(
                "attribute-url",
                format!("`{name}` has a URL that the attribute `{a}` gives or chooses, which CSS doesn't allow"),
            )
            .with_help("whoever is at the address would learn what the attribute says; choose the URL by a class"),
            Failure::Key(key) => error(
                "invalid-value",
                format!(
                    "`{name}` has a `random-item()` that starts with `{key}`, which doesn't say what shares its choice"
                ),
            )
            .with_help("start with `auto` for one of its own for each element, or a `--name` to share it"),
            Failure::Cycle(v) => error("cyclic-value", format!("`{name}` needs `{v}`, which needs itself")),
            Failure::TooLong => error(
                "value-too-long",
                format!("`{name}` takes too much substituting to work out"),
            )
            .with_help("functions that each call others twice double the work with every level"),
        }
    }
}

/// Something being worked out.
#[derive(Clone, Debug, PartialEq)]
enum Guard {
    Property(Arc<str>),
    /// A function's variable: its frame, and its place there.
    Local(usize, usize),
    /// An attribute, by its name: its value may have an `attr()` in it.
    Attribute(String),
    /// A function, by its name: there's one of each in effect.
    Function(Arc<str>),
}

/// How a function's variable is given.
#[derive(Clone, Debug)]
enum Given<'a> {
    /// As written, to substitute here.
    Written(&'a str),
    /// Worked out already.
    Known(Option<String>),
}

struct Variable<'a> {
    name: &'a str,
    syntax: &'a Syntax,
    given: Given<'a>,
    /// What `initial` is: what the call gave, in a function's body.
    initial: Option<String>,
    /// For a parameter given no usable argument.
    default: Option<&'a str>,
    found: Option<Option<String>>,
}

/// A function being called: its variables, over those of what called it.
struct Frame<'a> {
    /// The frame it's called from; 0 is the element.
    caller: usize,
    variables: Vec<Variable<'a>>,
}

/// Works out values with calls in them for one element.
pub(crate) struct Resolver<'a, 's, 't> {
    element: Element<'a>,
    siblings: &'s mut Siblings<'t>,
    /// The functions being called. Frame `n` is `frames[n - 1]`.
    frames: Vec<Frame<'a>>,
    guards: Vec<(Guard, bool)>,
    /// The element's custom properties worked out so far.
    known: Vec<(Arc<str>, Option<String>)>,
    depth: u32,
    steps: u32,
    /// How many bytes were read (see [`READ`]).
    read: usize,
    pub(crate) failure: Option<Failure>,
    /// An attribute that what's being put in place now was worked out with, whether it gave it or chose it.
    told: Option<String>,
    /// Whether it's for what's drawn, where an attribute gives no URL. A custom property may have one, which is then
    /// no use to what reads it.
    drawn: bool,
    /// Whether what came out is this element's alone: it read the parent, or lengths of the element.
    pub(crate) own: bool,
    /// Whether it asked a media query, compared lengths of the viewport's size, or read `env()` or `light-dark()`.
    pub(crate) media: bool,
    pub(crate) viewport: bool,
    pub(crate) reads_environment: bool,
}

/// What an element's values are worked out with, apart from its own style.
#[derive(Clone, Copy)]
pub(crate) struct Around<'a> {
    pub(crate) parent: &'a ComputedStyle,
    pub(crate) registry: &'a Registry,
    pub(crate) functions: &'a Functions,
    pub(crate) containers: &'a crate::style::container::Containers,
    pub(crate) environment: &'a Environment,
    /// What `env()` and `light-dark()` are for the declaration.
    pub(crate) against: Against<'a>,
    pub(crate) root: Root,
    pub(crate) viewport: (f32, f32),
}

/// Works out the calls in `value`, a declaration's of the element `style` is of: its custom properties are computed.
pub(crate) fn value(
    value: &str,
    style: &ComputedStyle,
    around: Around<'_>,
    ctx: &mut Ctx<'_>,
    failure: &mut Option<Failure>,
) -> Option<String> {
    let mut r = Resolver::new(
        Element {
            custom: &style.custom,
            around,
            declares: None,
            against: Some(around.against),
        },
        &mut ctx.siblings,
    );
    let found = r.substitute(value, 0);
    let (own, viewport, reads_environment, media) = (r.own, r.viewport, r.reads_environment, r.media);
    *failure = r.failure;
    ctx.own |= own;
    ctx.called = true;
    ctx.media |= media;
    ctx.viewport_dependent |= viewport;
    ctx.reads_environment |= reads_environment;
    found
}

/// Works out the calls in the custom properties an element declares, `declared`, in place in `custom`, its set so
/// far, reporting what's wrong with them.
pub(crate) fn customs(
    custom: &mut Vec<(Arc<str>, Arc<str>)>,
    declared: &[ScopedDecl],
    around: Around<'_>,
    matched: &[Declared<'_>],
    ctx: &mut Ctx<'_>,
) {
    let names: Vec<&Arc<str>> = declared
        .iter()
        .filter_map(|d| match &d.decl {
            Decl::Custom(name, value) if calls(value) => Some(name),
            _ => None,
        })
        .collect();
    if names.is_empty() {
        return;
    }
    let declares = |name: &str| {
        declared
            .iter()
            .any(|d| matches!(&d.decl, Decl::Custom(n, _) | Decl::CustomWide(n, _) if **n == *name))
    };
    let mut failures = Vec::new();
    let mut r = Resolver::new(
        Element {
            custom,
            around,
            declares: Some(&declares),
            against: None,
        },
        &mut ctx.siblings,
    );
    r.drawn = false;
    for &name in &names {
        (r.steps, r.read) = (0, 0);
        r.failure = None;
        r.siblings.start(name);
        r.own_property(name);
        if let Some(f) = r.failure.take() {
            failures.push((name.clone(), f));
        }
    }
    let known = std::mem::take(&mut r.known);
    ctx.viewport_dependent |= r.viewport;
    ctx.reads_environment |= r.reads_environment;
    let inline = |d: &ScopedDecl| d.scope.placement == Placement::Inline;
    if r.media && declared.iter().any(inline) {
        ctx.asks_inline();
    }
    for (name, found) in known {
        match found {
            // One with only `var()`s in it is worked out when it's read.
            Some(_) if !names.contains(&&name) => {}
            Some(value) => {
                custom.retain(|(n, _)| *n != name);
                custom.push((name, told::settled(value).into()));
            }
            None => custom.retain(|(n, _)| *n != name),
        }
    }
    for (name, failure) in failures {
        // One that's only missing something may be meant to be: it's reported where it's used.
        if matches!(failure, Failure::Undefined(_)) {
            continue;
        }
        let at = matched
            .iter()
            .rfind(|(_, d, _, _)| matches!(&d.decl, Decl::Custom(n, _) if *n == name));
        if let Some(&(src, d, _, _)) = at {
            ctx.report(failure.diagnostic(&name, around.functions, src, d.span));
        }
    }
}

const ANY: &Syntax = &Syntax::Universal;

impl<'a, 's, 't> Resolver<'a, 's, 't> {
    pub(crate) fn new(element: Element<'a>, siblings: &'s mut Siblings<'t>) -> Self {
        Resolver {
            element,
            siblings,
            frames: Vec::new(),
            guards: Vec::new(),
            known: Vec::new(),
            depth: 0,
            steps: 0,
            read: 0,
            failure: None,
            told: None,
            drawn: true,
            own: false,
            media: false,
            viewport: false,
            reads_environment: false,
        }
    }

    /// `text`, custom property or other property `name`'s, with its calls worked out as the element has them.
    pub(crate) fn work_out(&mut self, name: &str, text: &str) -> Option<String> {
        self.drawn = !name.starts_with("--");
        self.substitute(text, 0)
    }

    fn fail(&mut self, failure: Failure) {
        self.failure.get_or_insert(failure);
    }

    /// Counts `text` as read, before it is. `false` when it's more than one value may be worked out from.
    fn reads(&mut self, text: &str) -> bool {
        if self.spent() {
            return false;
        }
        self.read += text.len();
        #[cfg(test)]
        ALL_READ.set(ALL_READ.get() + text.len());
        if self.spent() {
            self.failure = Some(Failure::TooLong);
        }
        !self.spent()
    }

    /// Whether the value has taken all the reading it may.
    fn spent(&self) -> bool {
        self.read > READ
    }

    /// Goes back to `failure`, that from before something that may come to nothing and isn't needed. Too much work
    /// is too much all the same.
    fn forgive(&mut self, failure: Option<Failure>) {
        if self.failure != Some(Failure::TooLong) {
            self.failure = failure;
        }
    }

    /// Runs `work` with `guard` up: `None` when it's up already, or something in `work` came back to it.
    fn guarded(&mut self, guard: Guard, work: impl FnOnce(&mut Self) -> Option<String>) -> Option<String> {
        if let Some(at) = self.guards.iter().position(|(g, _)| *g == guard) {
            for (_, cyclic) in &mut self.guards[at..] {
                *cyclic = true;
            }
            return None;
        }
        self.guards.push((guard, false));
        let found = work(self);
        let (guard, cyclic) = self.guards.pop().expect("the guard put up");
        if !cyclic {
            return found;
        }
        if self.failure != Some(Failure::TooLong) {
            self.failure = Some(Failure::Cycle(match guard {
                Guard::Property(n) => n.to_string(),
                Guard::Function(n) => format!("{n}()"),
                Guard::Attribute(n) => format!("attr({n})"),
                Guard::Local(f, v) => self.frames[f - 1].variables[v].name.to_owned(),
            }));
        }
        None
    }

    /// `text` with its `var()`s, `inherit()`s, `if()`s and calls replaced, as frame `frame` has them.
    fn substitute(&mut self, text: &str, frame: usize) -> Option<String> {
        if !self.reads(text) {
            return None;
        }
        if !calls(text) && !super::contains_var(text) {
            return Some(text.to_owned());
        }
        self.steps += 1;
        if self.depth >= DEPTH || self.steps > STEPS {
            self.fail(Failure::TooLong);
            return None;
        }
        self.depth += 1;
        let found = self.substitute_tokens(text, frame);
        self.depth -= 1;
        found
    }

    fn substitute_tokens(&mut self, text: &str, frame: usize) -> Option<String> {
        let toks = tokenize(text);
        let ends = components::ends(&toks)?;
        let mut out = String::with_capacity(text.len());
        let mut last = 0;
        let mut i = 0;
        while i < toks.len() {
            let Tok::Function(f) = toks[i].tok else {
                i += 1;
                continue;
            };
            let close = ends[i];
            let inside = i + 1..close;
            let told = self.told.take();
            let replacement = if name_eq(f, "var") || name_eq(f, "inherit") {
                self.reference(text, &toks, &ends, inside, name_eq(f, "inherit"), frame)
            } else if name_eq(f, "if") {
                self.condition(text, &toks, &ends, inside, frame)
            } else if name_eq(f, "attr") {
                self.attribute(text, &toks, &ends, inside, frame)
            } else if name_eq(f, "random-item") {
                self.item(text, &toks, &ends, inside, frame)
            } else if dashed(f) {
                self.call(&name_value(f), text, &toks, &ends, inside, frame)
            } else {
                self.told = told;
                i += 1;
                continue;
            };
            self.hear(replacement.as_deref());
            let by = self.told.take();
            self.told = by.clone().or(told);
            let mut replacement = replacement?;
            if let Some(a) = by {
                let within = |(k, t): (usize, &Token<'_>)| {
                    ends[k] > i && matches!(t.tok, Tok::Function(f) if told::takes_url(f))
                };
                if self.drawn && (told::has_url(&replacement) || toks[..i].iter().enumerate().any(within)) {
                    self.failure = Some(Failure::Url(a));
                    return None;
                }
                replacement = told::mark(&a, &replacement);
            }
            push_apart(&mut out, &text[last..toks[i].span.start as usize]);
            push_apart(&mut out, &replacement);
            if out.len() > LENGTH {
                self.fail(Failure::TooLong);
                return None;
            }
            last = toks[close].span.end as usize;
            i = close + 1;
        }
        push_apart(&mut out, &text[last..]);
        Some(out)
    }

    /// Remembers which attribute told `found`, if one did, for what it's put in or decides.
    fn hear(&mut self, found: Option<&str>) {
        if self.told.is_none() {
            self.told = found.and_then(told::by).map(str::to_owned);
        }
    }

    /// `var(--name, fallback)` or `inherit(--name, fallback)`.
    fn reference(
        &mut self,
        text: &str,
        toks: &[Token<'_>],
        ends: &[usize],
        inside: std::ops::Range<usize>,
        inherit: bool,
        frame: usize,
    ) -> Option<String> {
        let comma = top_level(toks, ends, inside.start, inside.end, Tok::Comma);
        let written = span_text(text, trim(&toks[inside.start..comma.unwrap_or(inside.end)]));
        // `inherit()`'s name may itself be worked out.
        let written = self.substitute(written, frame)?;
        let name = match trim(&tokenize(&written)) {
            [t] => match t.tok {
                Tok::Ident(n) if dashed(n) => name_value(n).into_owned(),
                _ => return None,
            },
            _ => return None,
        };
        let failure = self.failure.clone();
        let found = if inherit {
            self.inherited(&name, frame)
        } else {
            self.lookup(&name, frame)
        };
        if let Some(value) = found {
            return Some(value);
        }
        let Some(c) = comma else {
            self.fail(Failure::Undefined(name));
            return None;
        };
        // The fallback stands in, so why it was needed is no failure.
        self.forgive(failure);
        let fallback = trim(&toks[c + 1..inside.end]);
        let fallback = if inherit {
            argument(text, fallback)
        } else {
            span_text(text, fallback)
        };
        self.substitute(fallback, frame)
    }

    /// `random-item(key, first, second, ...)`: one of its items, the only one worked out.
    fn item(
        &mut self,
        text: &str,
        toks: &[Token<'_>],
        ends: &[usize],
        inside: std::ops::Range<usize>,
        frame: usize,
    ) -> Option<String> {
        let mut parts = split(toks, ends, inside.start, inside.end, Tok::Comma)
            .into_iter()
            .map(|(a, b)| argument(text, trim(&toks[a..b])));
        let key = self.substitute(parts.next()?, frame)?;
        let items: Vec<&str> = parts.collect();
        if items.is_empty() {
            return None;
        }
        let Some((at, own)) = crate::style::calc::random::item(&key, items.len(), &mut self.siblings.place) else {
            self.fail(Failure::Key(key));
            return None;
        };
        self.own |= own;
        self.siblings.asked |= own;
        self.siblings.alone |= own;
        self.substitute(items[at], frame)
    }

    /// `attr(name type, fallback)`.
    fn attribute(
        &mut self,
        text: &str,
        toks: &[Token<'_>],
        ends: &[usize],
        inside: std::ops::Range<usize>,
        frame: usize,
    ) -> Option<String> {
        let comma = top_level(toks, ends, inside.start, inside.end, Tok::Comma);
        let written = argument(text, trim(&toks[inside.start..comma.unwrap_or(inside.end)]));
        let written = self.substitute(written, frame)?;
        let reference = Reference::parse(&written, trim(&tokenize(&written)));
        self.own = true;
        let failure = self.failure.clone();
        let mut untyped = false;
        let mut why = Failure::Attribute(written.trim().to_owned(), None);
        if let Some(r) = reference {
            // Its fallback would hide that it's Ruin that can't read it.
            if let Some(As::Unsupported(t)) = r.read_as {
                self.fail(Failure::Unsupported(t));
                return None;
            }
            untyped = r.read_as.is_none();
            if let Some(name) = r.name {
                why = Failure::Attribute(name.clone(), None);
                if let Some(value) = self.siblings.attribute(&name) {
                    let read_as = r.read_as.unwrap_or(As::Text);
                    if self.reads(value)
                        && let Some(found) = self.attribute_as(&name, value, &read_as, frame)
                    {
                        self.told = Some(name);
                        return Some(found);
                    }
                    why = Failure::Attribute(name, Some(described(&read_as)));
                }
            }
        }
        let Some(c) = comma else {
            if untyped {
                return Some("\"\"".into());
            }
            self.fail(why);
            return None;
        };
        self.forgive(failure);
        self.substitute(argument(text, trim(&toks[c + 1..inside.end])), frame)
    }

    /// Attribute `name`'s `value` as CSS, or `None` when it isn't what `read_as` wants.
    fn attribute_as(&mut self, name: &str, value: &str, read_as: &As, frame: usize) -> Option<String> {
        match read_as {
            // It could go round nowhere, but the standard's tests have a reference back to an attribute be a cycle.
            As::Text => self.guarded(Guard::Attribute(name.to_owned()), |_| Some(string(value))),
            As::Number(unit) => {
                let known = unit.is_empty() || crate::style::values::UNITS.contains(&unit.as_str());
                let value = value.trim_matches(|c: char| c.is_ascii_whitespace());
                (known && matches!(tokenize(value)[..], [t] if matches!(t.tok, Tok::Number(_))))
                    .then(|| format!("{value}{unit}"))
            }
            As::Type(_) | As::Unsupported(_) => self.guarded(Guard::Attribute(name.to_owned()), |s| {
                components::value(&tokenize(value))?;
                let text = s.substitute(value, frame)?;
                let As::Type(syntax) = read_as else { return None };
                s.typed(&text, syntax)
            }),
        }
    }

    /// `--name` where `frame` is: its own variable, or that of the nearest function that called it, or the element's.
    fn lookup(&mut self, name: &str, frame: usize) -> Option<String> {
        let found = self.nearest(name, frame)?;
        self.reads(&found).then_some(found)
    }

    fn nearest(&mut self, name: &str, mut frame: usize) -> Option<String> {
        while frame > 0 {
            if let Some(v) = self.frames[frame - 1].variables.iter().rposition(|v| v.name == name) {
                let found = self.variable(frame, v);
                self.hear(found.as_deref());
                return found;
            }
            frame = self.frames[frame - 1].caller;
        }
        let found = self.own_property(name);
        self.hear(found.as_deref());
        found
    }

    /// The type of the `--name` that [`Resolver::lookup`] finds.
    fn syntax(&self, name: &str, mut frame: usize) -> &'a Syntax {
        while frame > 0 {
            let f = &self.frames[frame - 1];
            if let Some(v) = f.variables.iter().rfind(|v| v.name == name) {
                return v.syntax;
            }
            frame = f.caller;
        }
        self.element.around.registry.get(name).map_or(ANY, |r| &r.syntax)
    }

    /// `--name` where `frame` was called, or for the element, its parent's.
    fn inherited(&mut self, name: &str, frame: usize) -> Option<String> {
        if frame > 0 {
            let caller = self.frames[frame - 1].caller;
            return self.lookup(name, caller);
        }
        self.own = true;
        let found = self.parent(name)?;
        self.hear(Some(&found));
        self.reads(&found).then_some(found)
    }

    fn parent(&self, name: &str) -> Option<String> {
        let parent = &self.element.around.parent.custom;
        match parent.iter().rev().find(|(n, _)| **n == *name) {
            Some((_, v)) => super::substitute_in(v, parent, 0),
            None => self
                .element
                .around
                .registry
                .get(name)?
                .initial_text
                .as_deref()
                .map(str::to_owned),
        }
    }

    fn own_property(&mut self, name: &str) -> Option<String> {
        if let Some((_, found)) = self.known.iter().find(|(n, _)| **n == *name) {
            return found.clone();
        }
        let registered = self.element.around.registry.get(name).cloned();
        let initial = || {
            registered
                .as_ref()
                .and_then(|r| r.initial_text.as_deref().map(str::to_owned))
        };
        if let (Some(r), Some(declares)) = (&registered, self.element.declares)
            && !r.inherits
            && !declares(name)
        {
            return initial();
        }
        let custom = self.element.custom;
        let Some((name, written)) = custom.iter().rev().find(|(n, _)| **n == *name) else {
            return initial();
        };
        let mut found = self.guarded(Guard::Property(name.clone()), |s| {
            // What's random in it is its own, whichever value reads it first.
            let place = s.siblings.place;
            s.siblings.start(name);
            let text = s.substitute(written, 0);
            s.siblings.place = place;
            let text = text?;
            // Computed already but for its `var()`s, unless its custom properties are what's being worked out.
            if s.element.declares.is_none() {
                return Some(text);
            }
            if let Some(wide) = calls(written).then(|| wide(&text)).flatten() {
                let inherits = wide == CssWide::Inherit
                    || wide != CssWide::Initial && registered.as_ref().is_none_or(|r| r.inherits);
                return if inherits { s.parent(name) } else { initial() };
            }
            let Some(r) = &registered else { return Some(text) };
            let typed = s.typed(&text, &r.syntax);
            if typed.is_none() {
                s.fail(Failure::Type(name.to_string(), text, r.syntax.to_string()));
            }
            typed
        });
        if found.is_none()
            && let Some(r) = &registered
        {
            found = r.inherits.then(|| self.parent(name)).flatten().or_else(initial);
        }
        self.known.push((name.clone(), found.clone()));
        found
    }

    /// Variable `v` of frame `frame`, computed: worked out the first time it's asked for.
    fn variable(&mut self, frame: usize, v: usize) -> Option<String> {
        let variable = &self.frames[frame - 1].variables[v];
        if let Some(found) = &variable.found {
            return found.clone();
        }
        let (name, syntax, default) = (variable.name, variable.syntax, variable.default);
        let (given, initial) = (variable.given.clone(), variable.initial.clone());
        let found = self.guarded(Guard::Local(frame, v), |s| {
            let text = match given {
                Given::Known(text) => text,
                Given::Written(text) => s.substitute(text, frame),
            };
            text.and_then(|t| s.given(&t, name, syntax, initial, frame))
                .or_else(|| {
                    let text = s.substitute(default?, frame)?;
                    s.given(&text, name, syntax, None, frame)
                })
        });
        self.frames[frame - 1].variables[v].found = Some(found.clone());
        found
    }

    /// What `text` gives variable `name` of `frame`: a CSS-wide keyword is of the frame, not of any element.
    fn given(
        &mut self,
        text: &str,
        name: &str,
        syntax: &Syntax,
        initial: Option<String>,
        frame: usize,
    ) -> Option<String> {
        match wide(text) {
            Some(CssWide::Initial) => initial,
            Some(CssWide::Inherit) => {
                let value = self.inherited(name, frame)?;
                self.typed(&value, syntax)
            }
            Some(_) => None,
            None => self.typed(text, syntax),
        }
    }

    /// `text` computed as a value of `syntax`, or `None` if it isn't one. What depends on the element's font or color
    /// scheme is kept as written, for the declaration it ends up in.
    fn typed(&mut self, text: &str, syntax: &Syntax) -> Option<String> {
        let text = text.trim();
        if *syntax == Syntax::Universal {
            return Some(text.to_owned());
        }
        if !self.reads(text) {
            return None;
        }
        let text = self.siblings.replace(text).unwrap_or_else(|| text.to_owned());
        let text = if functions::reads_environment(&text) {
            self.reads_environment = true;
            match self.element.against {
                Some(against) => functions::substitute(&text, against)?.into_owned(),
                None => return Some(text),
            }
        } else {
            text
        };
        match syntax.compute(&text, None) {
            Ok(v) => Some(told::kept(&text, v.to_css())),
            Err(Invalid::Dependent) => Some(text),
            Err(Invalid::NoMatch) => None,
        }
    }

    /// `--name(...)`: what the function of that name comes to.
    fn call(
        &mut self,
        name: &str,
        text: &str,
        toks: &[Token<'_>],
        ends: &[usize],
        inside: std::ops::Range<usize>,
        caller: usize,
    ) -> Option<String> {
        let functions = self.element.around.functions;
        let Some(f) = functions.get(name) else {
            self.fail(Failure::NoFunction(name.to_owned()));
            return None;
        };
        let parts = if trim(&toks[inside.clone()]).is_empty() {
            Vec::new()
        } else {
            split(toks, ends, inside.start, inside.end, Tok::Comma)
        };
        let missing = f.parameters.iter().skip(parts.len()).find(|p| p.default.is_none());
        if parts.len() > f.parameters.len() || missing.is_some() {
            let wrong = match missing {
                Some(p) => format!("it needs a value for `{}`, which has no default", p.name),
                None => format!("it takes {} and this gives it {}", f.parameters.len(), parts.len()),
            };
            self.fail(Failure::Arguments(f.signature(), wrong));
            return None;
        }
        // Arguments are the caller's, so one that calls the same function is no cycle. One that's invalid counts as
        // not given, whatever made it so.
        let failure = self.failure.clone();
        let arguments: Vec<Option<String>> = parts
            .iter()
            .map(|&(a, b)| self.substitute(argument(text, trim(&toks[a..b])), caller))
            .collect();
        self.forgive(failure);
        self.guarded(Guard::Function(f.name.clone()), |s| s.evaluate(f, arguments, caller))
    }

    /// Calls `f` with `arguments`: first its parameters are worked out together, as they may refer to each other,
    /// then its body's variables with those.
    fn evaluate(&mut self, f: &'a Function, arguments: Vec<Option<String>>, caller: usize) -> Option<String> {
        let mut arguments = arguments.into_iter();
        let variables = f
            .parameters
            .iter()
            .map(|p| Variable {
                name: &p.name,
                syntax: &p.syntax,
                given: Given::Known(arguments.next().flatten()),
                initial: None,
                default: p.default.as_deref(),
                found: None,
            })
            .collect();
        self.frames.push(Frame { caller, variables });
        let frame = self.frames.len();
        let parameters: Vec<Option<String>> = (0..f.parameters.len()).map(|v| self.variable(frame, v)).collect();
        // The body's variables take the parameters' places, over the same caller.
        let mut variables: Vec<Variable<'a>> = f
            .parameters
            .iter()
            .zip(parameters)
            .map(|(p, value)| Variable {
                name: &p.name,
                syntax: &p.syntax,
                given: Given::Known(None),
                initial: value.clone(),
                default: None,
                found: Some(value),
            })
            .collect();
        let body: Vec<_> = f.body.iter().filter(|l| self.in_container(f, l.container)).collect();
        for &local in &body {
            let Some(name) = &local.name else { continue };
            let given = Given::Written(&local.value);
            match variables.iter_mut().find(|v| *v.name == **name) {
                Some(v) => (v.given, v.found) = (given, None),
                None => variables.push(Variable {
                    name,
                    syntax: ANY,
                    given,
                    initial: None,
                    default: None,
                    found: None,
                }),
            }
        }
        let count = variables.len();
        self.frames[frame - 1].variables = variables;
        let result = body.iter().rfind(|l| l.name.is_none()).and_then(|l| {
            let text = self.substitute(&l.value, frame)?;
            let found = self.typed(&text, &f.returns);
            if found.is_none() {
                self.fail(Failure::Type(f.signature(), text, f.returns.to_string()));
            }
            found
        });
        // One the result doesn't read may still call back here, which makes a cycle all the same.
        let failure = self.failure.clone();
        for v in 0..count {
            self.variable(frame, v);
        }
        self.forgive(failure);
        self.frames.truncate(frame - 1);
        result
    }

    /// Whether `group`, one of `f`'s sheet's, holds for the element.
    fn in_container(&mut self, f: &Function, group: Option<u32>) -> bool {
        let Some(group) = group else { return true };
        self.own = true;
        // Its pseudo-elements ask the element itself, whose size is no other's.
        self.siblings.alone |= self.siblings.generated;
        let Around {
            functions, containers, ..
        } = self.element.around;
        crate::style::container::holds(
            functions.containers(&f.name),
            group,
            self.siblings.tree,
            self.siblings.node,
            self.siblings.generated,
            containers,
            &mut Vec::new(),
        )
    }

    /// `if(condition: value; ...)`: the value of the first condition that holds, or nothing.
    fn condition(
        &mut self,
        text: &str,
        toks: &[Token<'_>],
        ends: &[usize],
        inside: std::ops::Range<usize>,
        frame: usize,
    ) -> Option<String> {
        for (a, b) in split(toks, ends, inside.start, inside.end, Tok::Semicolon) {
            let Some(colon) = top_level(toks, ends, a, b, Tok::Colon) else {
                continue;
            };
            let failure = self.failure.clone();
            let condition = span_text(text, trim(&toks[a..colon]));
            let holds = match self.substitute(condition, frame) {
                Some(condition) => self.holds(&condition, frame),
                // What's invalid makes the test it's in false, which `not` may make true.
                None => self.holds(condition, frame),
            };
            // A test of what isn't there doesn't hold, and that's no failure.
            self.forgive(failure);
            if self.spent() {
                return None;
            }
            if holds {
                return self.substitute(span_text(text, trim(&toks[colon + 1..b])), frame);
            }
        }
        Some(String::new())
    }

    /// Whether an `if()`'s condition, substituted, holds.
    fn holds(&mut self, text: &str, frame: usize) -> bool {
        let toks = tokenize(text);
        if matches!(trim(&toks), [t] if matches!(t.tok, Tok::Ident(w) if name_eq(w, "else"))) {
            return true;
        }
        let Some(ends) = components::ends(&toks) else {
            return false;
        };
        let whole = (0, toks.len());
        self.boolean(text, &toks, &ends, whole, frame, 0, Self::test) == Some(Truth::True)
    }

    /// `not`, `and` and `or` of `leaf`s in `toks[a..b]`, or `None` when it isn't written right. `leaf` tests one
    /// component: a function, or what's in parentheses when that's no condition itself.
    #[allow(clippy::too_many_arguments)]
    fn boolean(
        &mut self,
        text: &str,
        toks: &[Token<'_>],
        ends: &[usize],
        (a, b): (usize, usize),
        frame: usize,
        depth: u32,
        leaf: Leaf<Self>,
    ) -> Option<Truth> {
        let space = |i: &mut usize| {
            while *i < b && toks[*i].tok == Tok::Whitespace {
                *i += 1;
            }
        };
        let word = |i: usize, w: &str| i < b && matches!(toks[i].tok, Tok::Ident(n) if name_eq(n, w));
        if depth > DEPTH {
            return None;
        }
        let mut i = a;
        space(&mut i);
        let negate = word(i, "not");
        if negate {
            i += 1;
        }
        let mut result: Option<Truth> = None;
        let mut and = None;
        loop {
            space(&mut i);
            if i >= b {
                return None;
            }
            let value = match toks[i].tok {
                Tok::LParen => {
                    let inside = (i + 1, ends[i]);
                    match self.boolean(text, toks, ends, inside, frame, depth + 1, leaf) {
                        Some(v) => v,
                        None => leaf(self, text, toks, ends, i, frame),
                    }
                }
                Tok::Function(_) => leaf(self, text, toks, ends, i, frame),
                _ => return None,
            };
            result = Some(match (result, and) {
                (Some(r), Some(true)) => r.and(value),
                (Some(r), Some(false)) => r.or(value),
                _ => value,
            });
            i = ends[i] + 1;
            space(&mut i);
            if i >= b {
                break;
            }
            let next = word(i, "and");
            if negate || !next && !word(i, "or") || and.is_some_and(|before| before != next) {
                return None;
            }
            and = Some(next);
            i += 1;
        }
        result.map(|r| if negate { r.not() } else { r })
    }

    /// One of `if()`'s tests: `style()`, `media()` or `supports()`. Anything else is unknown.
    fn test(&mut self, text: &str, toks: &[Token<'_>], ends: &[usize], i: usize, frame: usize) -> Truth {
        let Tok::Function(f) = toks[i].tok else {
            return Truth::Unknown;
        };
        let inside = &toks[i + 1..ends[i]];
        let truth = |v: bool| if v { Truth::True } else { Truth::False };
        if name_eq(f, "style") {
            let range = (i + 1, ends[i]);
            // A feature on its own needs no parentheses.
            match self.boolean(text, toks, ends, range, frame, 0, Self::feature) {
                Some(v) => v,
                None => self.query(text, toks, ends, range, frame),
            }
        } else if name_eq(f, "media") {
            self.media = true;
            let query = media_test(inside);
            if query.unknown || query.invalid > 0 {
                return Truth::Unknown;
            }
            truth(query.matches(*self.element.around.environment))
        } else if name_eq(f, "supports") {
            supported(span_text(text, inside)).map_or(Truth::Unknown, truth)
        } else {
            Truth::Unknown
        }
    }

    /// A style feature in parentheses. A function isn't one: `style()` doesn't nest.
    fn feature(&mut self, text: &str, toks: &[Token<'_>], ends: &[usize], i: usize, frame: usize) -> Truth {
        if toks[i].tok != Tok::LParen {
            return Truth::Unknown;
        }
        self.query(text, toks, ends, (i + 1, ends[i]), frame)
    }

    /// A style feature: `--x`, `--x: value`, or a range such as `--x > 3` or `1 < --x <= 5`.
    fn query(&mut self, text: &str, toks: &[Token<'_>], ends: &[usize], (a, b): (usize, usize), frame: usize) -> Truth {
        let truth = |v: bool| if v { Truth::True } else { Truth::False };
        let inside = trim(&toks[a..b]);
        let name = match inside.first().map(|t| t.tok) {
            Some(Tok::Ident(n)) if dashed(n) => Some(name_value(n)),
            _ => None,
        };
        if let (Some(name), 1) = (&name, inside.len()) {
            let found = self.lookup(name, frame);
            let initial = self.registered_initial(name, frame);
            return truth(found.is_some_and(|v| Some(told::plain(&v)) != initial.as_deref()));
        }
        if let Some(colon) = top_level(toks, ends, a, b, Tok::Colon) {
            let (Some(name), [_]) = (&name, trim(&toks[a..colon])) else {
                return Truth::Unknown;
            };
            let value = trim(&toks[colon + 1..b]);
            if value.iter().any(|t| t.tok == Tok::Delim('!')) {
                return Truth::Unknown;
            }
            // Substituted already, unless something in the condition is invalid.
            let value = self.substitute(span_text(text, value), frame);
            return truth(value.is_some_and(|v| self.equals(name, &v, frame)));
        }
        self.range(text, toks, ends, (a, b), frame).unwrap_or(Truth::Unknown)
    }

    /// The initial value `--name` is registered with, unless a function's variable is what it names.
    fn registered_initial(&self, name: &str, mut frame: usize) -> Option<String> {
        while frame > 0 {
            let f = &self.frames[frame - 1];
            if f.variables.iter().any(|v| v.name == name) {
                return None;
            }
            frame = f.caller;
        }
        self.element
            .around
            .registry
            .get(name)?
            .initial_text
            .as_deref()
            .map(str::to_owned)
    }

    /// Whether `--name` is `value`, both computed as `--name`'s type.
    fn equals(&mut self, name: &str, value: &str, frame: usize) -> bool {
        let found = self.lookup(name, frame);
        let syntax = self.syntax(name, frame);
        let registered = (frame == 0)
            .then(|| self.element.around.registry.get(name).cloned())
            .flatten();
        let value = match wide(value) {
            Some(CssWide::Initial) => self.initial(name, frame),
            Some(CssWide::Inherit) => self.inherited(name, frame),
            Some(CssWide::Unset) if registered.as_ref().is_none_or(|r| r.inherits) => self.inherited(name, frame),
            Some(CssWide::Unset) => self.initial(name, frame),
            Some(_) => return false,
            None => Some(value.to_owned()),
        };
        let (found, value) = match (found, value) {
            (Some(f), Some(v)) => (f, v),
            (None, None) => return true,
            _ => return false,
        };
        if !self.reads(&found) || !self.reads(&value) {
            return false;
        }
        if *syntax == Syntax::Universal {
            return found == value || same_tokens(&found, &value);
        }
        match (self.compute(&found, syntax), self.compute(&value, syntax)) {
            (Some(f), Some(v)) => f == v,
            _ => false,
        }
    }

    /// What `initial` is for `--name` in `frame`: for a parameter, what the call gave.
    fn initial(&self, name: &str, frame: usize) -> Option<String> {
        if frame > 0
            && let Some(v) = self.frames[frame - 1].variables.iter().rfind(|v| v.name == name)
        {
            return v.initial.clone();
        }
        self.registered_initial(name, frame)
    }

    /// `text` as a value of `syntax`, relative lengths in pixels.
    fn compute(&mut self, text: &str, syntax: &Syntax) -> Option<Value> {
        if !self.reads(text) {
            return None;
        }
        let text = self.siblings.replace(text).unwrap_or_else(|| text.to_owned());
        match syntax.compute(&text, None) {
            Ok(v) => Some(v),
            Err(Invalid::NoMatch) => None,
            Err(Invalid::Dependent) => {
                self.own = true;
                self.viewport = true;
                // The font size is the parent's: the element's own may depend on this.
                let Around {
                    parent, root, viewport, ..
                } = self.element.around;
                let lengths = parent.length_ctx(root, viewport);
                syntax.compute(&text, Some(&lengths)).ok()
            }
        }
    }

    /// `a < b`, or `a < b < c` with both signs the same way; `None` when it isn't a range.
    fn range(
        &mut self,
        text: &str,
        toks: &[Token<'_>],
        ends: &[usize],
        (a, b): (usize, usize),
        frame: usize,
    ) -> Option<Truth> {
        let mut parts = Vec::new();
        let mut signs = Vec::new();
        let (mut start, mut i) = (a, a);
        while i < b {
            let Tok::Delim(c @ ('<' | '>' | '=')) = toks[i].tok else {
                i = ends[i] + 1;
                continue;
            };
            parts.push(&toks[start..i]);
            let or_equal = c != '=' && toks[i + 1..b].first().is_some_and(|t| t.tok == Tok::Delim('='));
            signs.push((c, or_equal));
            i += 1 + usize::from(or_equal);
            start = i;
        }
        parts.push(&toks[start..b]);
        if !(1..=2).contains(&signs.len()) || signs.len() == 2 && (signs[0].0 != signs[1].0 || signs[0].0 == '=') {
            return None;
        }
        let mut values = Vec::with_capacity(3);
        for part in parts {
            let part = trim(part);
            let value = match part {
                [] => return None,
                [t] if matches!(t.tok, Tok::Ident(n) if dashed(n)) => {
                    let Tok::Ident(n) = t.tok else { return None };
                    self.lookup(&name_value(n), frame)
                }
                _ => self.substitute(span_text(text, part), frame),
            };
            values.push(value.and_then(|v| self.quantity(&v)));
        }
        let mut holds = true;
        for (pair, (sign, or_equal)) in values.windows(2).zip(signs) {
            let (Some(l), Some(r)) = (&pair[0], &pair[1]) else {
                return Some(Truth::False);
            };
            let Some((l, r)) = comparable(l, r) else {
                return Some(Truth::False);
            };
            holds &= match (sign, or_equal) {
                ('<', false) => l < r,
                ('<', true) => l <= r,
                ('>', false) => l > r,
                ('>', true) => l >= r,
                _ => l == r,
            };
        }
        Some(if holds { Truth::True } else { Truth::False })
    }

    /// `text` as one number of whatever kind it is.
    fn quantity(&mut self, text: &str) -> Option<Item> {
        use crate::style::property::{Component, Multiplier, Term};
        [
            Component::Number,
            Component::Length,
            Component::Percentage,
            Component::Angle,
            Component::Time,
            Component::Resolution,
        ]
        .into_iter()
        .find_map(|component| {
            let one = Syntax::Terms(Arc::from([Term {
                component,
                multiplier: Multiplier::One,
            }]));
            match self.compute(text, &one) {
                Some(Value::One(item)) => Some(item),
                _ => None,
            }
        })
    }
}

/// What `attr()` wants of an attribute, for an error.
fn described(read_as: &As) -> String {
    match read_as {
        As::Text => "a string".into(),
        As::Number(unit) if unit.is_empty() => "a number".into(),
        As::Number(unit) => format!("a number to put `{unit}` after"),
        As::Type(syntax) => format!("of the type `{syntax}`"),
        As::Unsupported(t) => format!("of the type `{t}`"),
    }
}

type Leaf<S> = fn(&mut S, &str, &[Token<'_>], &[usize], usize, usize) -> Truth;

/// Two numbers to compare, when they're of one kind. A `0` is a length too.
fn comparable(a: &Item, b: &Item) -> Option<(f32, f32)> {
    match (a, b) {
        (Item::Number(a), Item::Number(b))
        | (Item::Length(a), Item::Length(b))
        | (Item::Percentage(a), Item::Percentage(b))
        | (Item::Angle(a), Item::Angle(b))
        | (Item::Time(a), Item::Time(b))
        | (Item::Resolution(a), Item::Resolution(b)) => Some((*a, *b)),
        (&Item::Number(0.0), &Item::Length(b)) => Some((0.0, b)),
        (&Item::Length(a), &Item::Number(0.0)) => Some((a, 0.0)),
        _ => None,
    }
}

/// The CSS-wide keyword `text` is, if it's one alone.
pub(crate) fn wide(text: &str) -> Option<CssWide> {
    let text = text.trim();
    // The longest is `revert-layer`; most values are ruled out before they're tokenized.
    if text.is_empty() || text.len() > 12 && !text.contains(['\\', '/']) {
        return None;
    }
    CssWide::parse(&tokenize(text))
}

/// Whether two values are the same but for the whitespace and comments in them.
fn same_tokens(a: &str, b: &str) -> bool {
    let (a, b) = (tokenize(a), tokenize(b));
    let mut a = trim(&a).iter().map(|t| t.tok);
    let mut b = trim(&b).iter().map(|t| t.tok);
    loop {
        match (a.next(), b.next()) {
            (None, None) => return true,
            (Some(x), Some(y)) if x == y => {}
            _ => return false,
        }
    }
}

/// `supports(...)`: a declaration, or a condition as in `@supports`.
fn supported(text: &str) -> Option<bool> {
    let mut atoms = crate::dom::Atoms::default();
    let mut ask = |text: &str| crate::style::sheet::supports(text, &mut atoms);
    match trim(&tokenize(text)).first().map(|t| t.tok) {
        Some(Tok::Ident(w)) if !name_eq(w, "not") => ask(&format!("({text})")),
        _ => ask(text),
    }
}
