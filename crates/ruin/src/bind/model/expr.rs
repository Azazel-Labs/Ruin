//! The expressions markup binds: names and their fields (`score`, `item.name`), numbers, strings in quotes,
//! `true` and `false`; `!` and `-`; `*`, `/`, `%`, `+` (which joins strings), `-`; comparisons; `&&` and `||`;
//! `a ? b : c`; parentheses; calls of the app's functions (`money(gold)`); and the functions `t(key, name: value, ...)` and `t_attr(key, attribute, ...)` (translations), `fixed(x, digits)`,
//! `round(x)` and `json(x)`. A value can be an object, a list or nothing too, `{speed: 3, tags: ['a', 'b'], next: null}`.

use std::cell::Cell;
use std::fmt;
use std::ops::Deref;

use crate::document::NodeId;

use super::{Data, Translation, TranslationArg, Value};

/// A parsed expression.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Expr {
    Lit(Value),
    /// A name, and the field read from it (`item.name`), if any.
    Name(Name, Option<String>),
    Not(Box<Expr>),
    Neg(Box<Expr>),
    Bin(Op, Box<Expr>, Box<Expr>),
    /// The right operand's spelling is available to tools without evaluating it.
    Fallback(Box<Expr>, Box<Expr>, std::rc::Rc<str>),
    /// Reading a field of a record passed as `primary ?? backup`. Select
    /// the record first, even if its field is absent or explicitly null.
    Choice(Vec<Choice>),
    If(Box<Expr>, Box<Expr>, Box<Expr>),
    Call(Func, Vec<Expr>),
    /// A function of the app's own, and a number no other call has.
    App {
        name: String,
        site: u32,
        args: Vec<Expr>,
    },
    Translate {
        key: Box<Expr>,
        attribute: Option<Box<Expr>>,
        /// The page's own words for it, with its arguments' names in braces.
        source: Option<Box<str>>,
        /// The same for every count but one.
        plural: Option<Box<str>>,
        args: Vec<(String, Expr)>,
    },
    /// `{speed: 3}`, `[1, 2]` and `null`, mostly for a function or a component.
    Object(Vec<(String, Expr)>),
    List(Vec<Expr>),
    Null,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Choice {
    /// The last record is unconditional. Earlier ones keep their default's spelling.
    pub guard: Option<(Expr, std::rc::Rc<str>)>,
    pub field: Expr,
}

/// A name as it's written, and where what it names is.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Name {
    text: String,
    /// The loop that declared this name, counted from the outside. Zero means the page.
    pub level: usize,
    /// The component call that gives its template no such input. The name isn't looked for anywhere else.
    pub not_given: Option<NodeId>,
    /// Set when the expression is bound, so that running it looks nothing up.
    pub place: Cell<Place>,
    /// Shared by copies of an explicit component binding until a control consumes it.
    pub binding: Option<std::rc::Rc<Cell<bool>>>,
    /// Preserve the template's spelling when `player.name` resolves to `hero.name`.
    pub(super) input_path: Option<std::rc::Rc<str>>,
    pub(super) required_field: Cell<bool>,
    /// Whether the control that shows it writes what's typed and picked there back to it.
    pub written: Cell<bool>,
}

impl Name {
    pub(super) fn local(text: impl Into<String>, level: usize) -> Self {
        Self {
            text: text.into(),
            level,
            not_given: None,
            place: Cell::new(Place::Model(u32::MAX)),
            binding: None,
            input_path: None,
            required_field: Cell::new(false),
            written: Cell::new(false),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Place {
    /// In the model, at this place of its sources.
    Model(u32),
    /// A missing source here is a normal input to `??`.
    Optional(u32),
    /// The record of the list the expression is in.
    Item(usize),
    /// That record's index.
    Index(usize),
    /// An input the component wasn't given.
    Nowhere,
    /// A component's own value: which component, and which of its template's `state`.
    Own(u32, u32),
}

impl Deref for Name {
    type Target = str;

    fn deref(&self) -> &str {
        &self.text
    }
}

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Op {
    Mul,
    Div,
    Rem,
    Add,
    Sub,
    Lt,
    Le,
    Gt,
    Ge,
    Eq,
    Ne,
    And,
    Or,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Func {
    Fixed,
    Round,
    Json,
}

/// Why an expression didn't parse: what was wrong, and the byte it was found at.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ParseError {
    pub message: String,
    pub at: usize,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (at byte {})", self.message, self.at)
    }
}

/// Parses an expression. `sites` counts the calls of the app's functions, to number them.
pub(crate) fn parse(src: &str, sites: &Cell<u32>) -> Result<Expr, ParseError> {
    let mut p = Parser::new(src, sites);
    let e = p.ternary()?;
    p.space();
    if p.pos < src.len() {
        return Err(p.error(format!("`{}` after the expression", &src[p.pos..])));
    }
    Ok(e)
}

/// One of the things a handler does.
pub(crate) enum Step {
    Call(Expr),
    /// `open = !open`
    Set(String, Expr),
}

/// Parses what a handler does, in its order: `open = false; buy(item.id)`.
pub(crate) fn steps(src: &str, sites: &Cell<u32>) -> Result<Vec<Step>, ParseError> {
    let mut p = Parser::new(src, sites);
    let mut steps = Vec::new();
    loop {
        steps.push(match p.target() {
            Some(name) => Step::Set(name, p.ternary()?),
            None => Step::Call(p.ternary()?),
        });
        let more = p.eat(";");
        p.space();
        if p.pos == src.len() {
            return Ok(steps);
        }
        if !more {
            return Err(p.error(format!("`{}` after the expression", &src[p.pos..])));
        }
    }
}

/// Parses a template's `state`, the names of its own values and what each starts as: `open: false, count: first`.
/// One with nothing after it starts with no value.
pub(crate) fn state(src: &str, sites: &Cell<u32>) -> Result<Vec<(String, Option<Expr>)>, ParseError> {
    let mut p = Parser::new(src, sites);
    let mut values = Vec::new();
    loop {
        let name = p.name()?;
        let start = if p.eat(":") { Some(p.ternary()?) } else { None };
        values.push((name, start));
        p.space();
        if p.pos == src.len() {
            return Ok(values);
        }
        if !p.eat(",") {
            return Err(p.error("write `name: value`, with a comma between two".into()));
        }
    }
}

/// A text made of pieces, `x + 'px ' + y + 'px'`: the text around its values, one more than there are values, and
/// those. Any other expression is one value with nothing around it.
pub(crate) fn joined(e: &Expr) -> (Vec<String>, Vec<Expr>) {
    fn is_text(e: &Expr) -> bool {
        match e {
            Expr::Lit(v) => matches!(v, Value::Str(_)),
            Expr::Bin(Op::Add, a, b) => is_text(a) || is_text(b),
            _ => false,
        }
    }
    fn add(e: &Expr, around: &mut Vec<String>, values: &mut Vec<Expr>) {
        match e {
            Expr::Lit(v) => around.last_mut().expect("there's always one").push_str(&v.to_string()),
            Expr::Bin(Op::Add, a, b) if is_text(e) => {
                add(a, around, values);
                add(b, around, values);
            }
            _ => {
                values.push(e.clone());
                around.push(String::new());
            }
        }
    }
    let (mut around, mut values) = (vec![String::new()], Vec::new());
    add(e, &mut around, &mut values);
    (around, values)
}

struct Parser<'a> {
    src: &'a str,
    pos: usize,
    /// How many parentheses, calls, objects, lists and choices what's read next is in.
    depth: usize,
    operators: usize,
    choices: usize,
    sites: &'a Cell<u32>,
}

/// Parentheses, objects and the like in one another, at most, and `!` and `-` in a row: each takes a few functions' room
/// on the stack.
const DEEPEST: usize = 64;

/// Operators in one expression, at most, and as many choices: each can be a level of what's worked out, which takes room
/// on the stack too.
pub(super) const MOST_OPERATORS: usize = 256;

impl<'a> Parser<'a> {
    fn new(src: &'a str, sites: &'a Cell<u32>) -> Self {
        Parser {
            src,
            pos: 0,
            depth: 0,
            operators: 0,
            choices: 0,
            sites,
        }
    }

    fn error(&self, message: String) -> ParseError {
        ParseError { message, at: self.pos }
    }

    fn space(&mut self) {
        let rest = &self.src[self.pos..];
        self.pos += rest.len() - rest.trim_start().len();
    }

    /// Takes `token` if it's next.
    fn eat(&mut self, token: &str) -> bool {
        self.space();
        if self.src[self.pos..].starts_with(token) {
            self.pos += token.len();
            true
        } else {
            false
        }
    }

    /// The name before a `=`, when that's what is next.
    fn target(&mut self) -> Option<String> {
        let start = self.pos;
        if let Ok(name) = self.name()
            && self.eat("=")
            && !self.src[self.pos..].starts_with('=')
        {
            return Some(name);
        }
        self.pos = start;
        None
    }

    fn ternary(&mut self) -> Result<Expr, ParseError> {
        if self.depth == DEEPEST {
            return Err(self.error(format!("an expression is nested more than {DEEPEST} levels deep")));
        }
        self.depth += 1;
        let made = self.choices();
        self.depth -= 1;
        made
    }

    /// Choices in a row, `a ? 1 : b ? 2 : 3`, are a list, and not one in the other.
    fn choices(&mut self) -> Result<Expr, ParseError> {
        let mut asked = vec![];
        let mut last = self.choice()?;
        while self.eat("?") {
            self.choices += 1;
            if self.choices > MOST_OPERATORS {
                return Err(self.error(format!("an expression has more than {MOST_OPERATORS} choices")));
            }
            asked.push((last, self.ternary()?));
            if !self.eat(":") {
                return Err(self.error("`:` for the `?`".into()));
            }
            last = self.choice()?;
        }
        let made = |no, (cond, yes)| Expr::If(Box::new(cond), Box::new(yes), Box::new(no));
        Ok(asked.into_iter().rev().fold(last, made))
    }

    fn operator(&mut self) -> Result<(), ParseError> {
        self.operators += 1;
        if self.operators > MOST_OPERATORS {
            return Err(self.error(format!("an expression has more than {MOST_OPERATORS} operators")));
        }
        Ok(())
    }

    fn choice(&mut self) -> Result<Expr, ParseError> {
        let mut cond = self.binary(0)?;
        while self.eat("??") {
            self.operator()?;
            let start = self.pos;
            let other = self.binary(0)?;
            let text = self.src[start..self.pos].trim();
            cond = Expr::Fallback(Box::new(cond), Box::new(other), text.into());
        }
        Ok(cond)
    }

    /// Operators from loosest to tightest; the tokens of each level, longest first.
    const LEVELS: [&'static [(&'static str, Op)]; 5] = [
        &[("||", Op::Or)],
        &[("&&", Op::And)],
        &[
            ("==", Op::Eq),
            ("!=", Op::Ne),
            ("<=", Op::Le),
            (">=", Op::Ge),
            ("<", Op::Lt),
            (">", Op::Gt),
        ],
        &[("+", Op::Add), ("-", Op::Sub)],
        &[("*", Op::Mul), ("/", Op::Div), ("%", Op::Rem)],
    ];

    fn binary(&mut self, level: usize) -> Result<Expr, ParseError> {
        if level == Self::LEVELS.len() {
            return self.unary();
        }
        let mut left = self.binary(level + 1)?;
        'more: loop {
            for &(token, op) in Self::LEVELS[level] {
                if self.eat(token) {
                    self.operator()?;
                    let right = self.binary(level + 1)?;
                    left = Expr::Bin(op, Box::new(left), Box::new(right));
                    continue 'more;
                }
            }
            return Ok(left);
        }
    }

    fn unary(&mut self) -> Result<Expr, ParseError> {
        // `!=` is a comparison, not a `!`, but it can't start an operand anyway.
        let not = self.eat("!");
        if !not && !self.eat("-") {
            return self.primary();
        }
        if self.depth == DEEPEST {
            return Err(self.error(format!("an expression is nested more than {DEEPEST} levels deep")));
        }
        self.depth += 1;
        let of = self.unary();
        self.depth -= 1;
        let of = Box::new(of?);
        Ok(if not { Expr::Not(of) } else { Expr::Neg(of) })
    }

    fn primary(&mut self) -> Result<Expr, ParseError> {
        self.space();
        let rest = &self.src[self.pos..];
        let Some(c) = rest.chars().next() else {
            return Err(self.error("an expression ends too soon".into()));
        };
        if self.eat("(") {
            let e = self.ternary()?;
            if !self.eat(")") {
                return Err(self.error("`)` to close the `(`".into()));
            }
            return Ok(e);
        }
        if c == '\'' || c == '"' {
            let Some(end) = rest[1..].find(c) else {
                return Err(self.error("a string that isn't closed".into()));
            };
            self.pos += end + 2;
            return Ok(Expr::Lit(Value::Str(rest[1..end + 1].into())));
        }
        if self.eat("{") {
            return self.object();
        }
        if self.eat("[") {
            return self.list();
        }
        if c.is_ascii_digit() || c == '.' {
            let len = rest
                .find(|c: char| !(c.is_ascii_digit() || c == '.'))
                .unwrap_or(rest.len());
            let n = rest[..len]
                .parse::<f64>()
                .map_err(|_| self.error(format!("`{}` isn't a number", &rest[..len])))?;
            self.pos += len;
            return Ok(Expr::Lit(Value::Num(n)));
        }
        let name = if self.eat("$") {
            if self.name()? != "event" {
                return Err(self.error("use `$event` in a component listener".into()));
            }
            "$event".to_owned()
        } else {
            self.name()?
        };
        match name.as_str() {
            "true" => return Ok(Expr::Lit(Value::Bool(true))),
            "false" => return Ok(Expr::Lit(Value::Bool(false))),
            "null" => return Ok(Expr::Null),
            _ => {}
        }
        if self.eat("(") {
            if name == "$event" {
                return Err(self.error("`$event` is a value".into()));
            }
            if name == "t" || name == "t_attr" {
                return self.translation(name == "t_attr");
            }
            let mut args = Vec::new();
            if !self.eat(")") {
                loop {
                    args.push(self.ternary()?);
                    if self.eat(")") {
                        break;
                    }
                    if !self.eat(",") {
                        return Err(self.error("`,` or `)` in the arguments".into()));
                    }
                }
            }
            let (func, want) = match name.as_str() {
                "fixed" => (Func::Fixed, 2),
                "round" => (Func::Round, 1),
                "json" => (Func::Json, 1),
                _ => {
                    let site = self.sites.replace(self.sites.get().wrapping_add(1));
                    return Ok(Expr::App { name, site, args });
                }
            };
            if args.len() != want {
                let s = if want == 1 { "" } else { "s" };
                return Err(self.error(format!("`{name}` takes {want} argument{s}, not {}", args.len())));
            }
            return Ok(Expr::Call(func, args));
        }
        // A field of a field, `entry.value.price`, is one name with its dots, and so is `entries[0].price`, `0.price`.
        let mut field: Option<String> = None;
        loop {
            let step = if self.eat(".") {
                self.name()?
            } else if self.eat("[") {
                self.row()?
            } else {
                break;
            };
            field = Some(field.map_or_else(|| step.clone(), |f| f + "." + &step));
        }
        // Nowhere, until the expression is bound.
        Ok(Expr::Name(Name::local(name, 0), field))
    }

    /// A place in a list, after its `[`.
    fn row(&mut self) -> Result<String, ParseError> {
        self.space();
        let rest = &self.src[self.pos..];
        let len = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
        let row = rest[..len].parse::<u32>();
        self.pos += len;
        match row {
            Ok(row) if self.eat("]") => Ok(row.to_string()),
            _ => Err(self.error(
                "a place in a list is a whole number, as in `items[0]`: `{{for item in items}}` has each in turn"
                    .into(),
            )),
        }
    }

    /// An object's fields, after its `{`. JSON is one too, with its names in quotes.
    fn object(&mut self) -> Result<Expr, ParseError> {
        let mut fields: Vec<(String, Expr)> = Vec::new();
        while !self.eat("}") {
            if !fields.is_empty() && !self.eat(",") {
                return Err(self.error("`,` or `}` in the object".into()));
            }
            // A comma may be last.
            if self.eat("}") {
                break;
            }
            self.space();
            let name = if self.src[self.pos..].starts_with(['\'', '"']) {
                match self.primary()? {
                    Expr::Lit(Value::Str(s)) => s.to_string(),
                    _ => unreachable!("it starts with a quote"),
                }
            } else {
                self.name()?
            };
            if !self.eat(":") {
                return Err(self.error(format!("`:` and a value after `{name}` in the object")));
            }
            if fields.iter().any(|(n, _)| *n == name) {
                return Err(self.error(format!("`{name}` is twice in the object")));
            }
            fields.push((name, self.ternary()?));
        }
        Ok(Expr::Object(fields))
    }

    /// A list's items, after its `[`.
    fn list(&mut self) -> Result<Expr, ParseError> {
        let mut items = Vec::new();
        while !self.eat("]") {
            if !items.is_empty() && !self.eat(",") {
                return Err(self.error("`,` or `]` in the list".into()));
            }
            if self.eat("]") {
                break;
            }
            items.push(self.ternary()?);
        }
        Ok(Expr::List(items))
    }

    fn translation(&mut self, has_attribute: bool) -> Result<Expr, ParseError> {
        let key = Box::new(self.ternary()?);
        let attribute = if has_attribute {
            if !self.eat(",") {
                return Err(self.error("`,` followed by a message attribute".into()));
            }
            Some(Box::new(self.ternary()?))
        } else {
            None
        };
        let mut args: Vec<(String, Expr)> = Vec::new();
        let mut source = None;
        while !self.eat(")") {
            if !self.eat(",") {
                return Err(self.error("`,` or `)` in translation arguments".into()));
            }
            self.space();
            let label = if self.src[self.pos..].starts_with(['\'', '"']) {
                let literal = self.primary()?;
                self.space();
                // The page's own words come first, before anything with a name.
                if args.is_empty()
                    && source.is_none()
                    && self.src[self.pos..].starts_with([',', ')'])
                    && let Expr::Lit(Value::Str(s)) = &literal
                {
                    source = Some((**s).into());
                    continue;
                }
                match literal {
                    Expr::Lit(Value::Str(s)) if !s.is_empty() => s.to_string(),
                    _ => return Err(self.error("a nonempty argument name".into())),
                }
            } else {
                self.name()?
            };
            if !self.eat(":") {
                return Err(self.error("named translation arguments use `name: expression`".into()));
            }
            if args.iter().any(|(name, _)| name == &label) {
                return Err(self.error(format!("duplicate translation argument `{label}`")));
            }
            args.push((label, self.ternary()?));
        }
        let mut plural = None;
        if source.is_some()
            && let Some(i) = args.iter().position(|(name, _)| name == "plural")
        {
            let (_, Expr::Lit(Value::Str(s))) = args.remove(i) else {
                return Err(self.error("the text for a count that isn't one, in quotes, after `plural:`".into()));
            };
            if !args.iter().any(|(name, _)| name == "count") {
                return Err(self.error("`count: expression`, which says when to use what's after `plural:`".into()));
            }
            plural = Some((*s).into());
        }
        Ok(Expr::Translate {
            key,
            attribute,
            source,
            plural,
            args,
        })
    }

    fn name(&mut self) -> Result<String, ParseError> {
        self.space();
        let rest = &self.src[self.pos..];
        let len = rest
            .find(|c: char| !(c.is_alphanumeric() || c == '_'))
            .unwrap_or(rest.len());
        if len == 0 || rest.starts_with(|c: char| c.is_ascii_digit()) {
            let what = rest.chars().next().map_or("the end".to_owned(), |c| format!("`{c}`"));
            return Err(self.error(format!("a name or a value, not {what}")));
        }
        self.pos += len;
        Ok(rest[..len].to_owned())
    }
}

/// How many levels of operators, calls and the like `e` has.
pub(super) fn levels(e: &Expr) -> usize {
    let most = |all: &mut dyn Iterator<Item = &Expr>| all.map(levels).max().unwrap_or(0);
    1 + match e {
        Expr::Lit(_) | Expr::Name(..) | Expr::Null => 0,
        Expr::Not(a) | Expr::Neg(a) => levels(a),
        Expr::Bin(_, a, b) | Expr::Fallback(a, b, _) => levels(a).max(levels(b)),
        Expr::If(a, b, c) => levels(a).max(levels(b)).max(levels(c)),
        Expr::Choice(all) => most(&mut all.iter().flat_map(|c| c.guard.iter().map(|g| &g.0).chain([&c.field]))),
        Expr::Call(_, args) | Expr::App { args, .. } | Expr::List(args) => most(&mut args.iter()),
        Expr::Object(fields) => most(&mut fields.iter().map(|f| &f.1)),
        Expr::Translate {
            key, attribute, args, ..
        } => most(&mut args.iter().map(|a| &a.1).chain([&**key]).chain(attribute.as_deref())),
    }
}

/// Visit each expression, including the arguments of functions and translations.
pub(crate) fn walk<'a>(e: &'a Expr, f: &mut dyn FnMut(&'a Expr)) {
    walk_defaults(e, &mut |part, _, _| f(part));
}

/// Only a direct operand can be absent. In `price + tax ?? 0` the
/// addition still requires both names. A chain guards each successive name.
pub(super) fn walk_defaults<'a>(e: &'a Expr, f: &mut dyn FnMut(&'a Expr, Option<&'a str>, bool)) {
    visit_read(e, None, true, f);
}

fn visit_read<'a>(
    e: &'a Expr,
    default: Option<&'a str>,
    required_field: bool,
    f: &mut dyn FnMut(&'a Expr, Option<&'a str>, bool),
) {
    f(e, default, required_field);
    let mut visit = |e| walk_defaults(e, f);
    match e {
        Expr::Lit(_) | Expr::Name(..) | Expr::Null => {}
        Expr::Not(a) | Expr::Neg(a) => visit(a),
        Expr::Fallback(a, b, text) => {
            visit_read(a, Some(text), false, f);
            visit_read(b, default, required_field, f);
        }
        Expr::Choice(choices) => {
            for choice in choices {
                // The record is optional. Its field can still be required
                // once this record is selected.
                let fallback = if let Some((guard, text)) = &choice.guard {
                    visit_read(guard, Some(text), false, f);
                    Some(&**text)
                } else {
                    default
                };
                visit_read(&choice.field, fallback, required_field, f);
            }
        }
        Expr::Bin(_, a, b) => {
            visit(a);
            visit(b);
        }
        Expr::If(a, b, c) => {
            visit(a);
            visit(b);
            visit(c);
        }
        Expr::Call(_, args) | Expr::App { args, .. } => args.iter().for_each(visit),
        Expr::Translate {
            key, attribute, args, ..
        } => {
            visit(key);
            if let Some(attribute) = attribute {
                visit(attribute);
            }
            args.iter().for_each(|(_, a)| visit(a));
        }
        Expr::Object(fields) => fields.iter().for_each(|(_, a)| visit(a)),
        Expr::List(items) => items.iter().for_each(visit),
    }
}

/// What an expression reads.
pub(crate) trait Names {
    /// The value of a name, or of a field of it: `price`, or `value.price` for a field's field.
    fn value(&self, name: &Name, field: Option<&str>) -> Option<Value>;
    /// The same with a list or a record whole, for a function's argument.
    fn data(&self, name: &Name, field: Option<&str>) -> Data;
    /// What the app's function `name` answers for `args`, which are what `from` says, called from `site`.
    fn call(&self, name: &str, site: u32, args: Vec<Data>, from: &[Expr]) -> Value;
    /// What the app's translator has for `request`, if it has it.
    fn translate(&self, request: Translation<'_>) -> Option<String>;
}

fn selected<'a>(choices: &'a [Choice], names: &dyn Names) -> &'a Expr {
    &choices
        .iter()
        .find(|c| {
            c.guard
                .as_ref()
                .is_none_or(|(record, _)| present(record, names).is_some())
        })
        .expect("the last record has no guard")
        .field
}

/// The name that `e` is, or the one of its choices that's shown now.
pub(crate) fn named<'a>(e: &'a Expr, names: &dyn Names) -> Option<(&'a Name, Option<&'a str>)> {
    match e {
        Expr::Name(name, field) => Some((name, field.as_deref())),
        Expr::Choice(choices) => named(selected(choices, names), names),
        _ => None,
    }
}

/// What `e` gives a function it's an argument of: a name's list or record whole, else its value.
pub(crate) fn argument(e: &Expr, names: &dyn Names) -> Data {
    match e {
        Expr::Name(n, f) => names.data(n, f.as_deref()),
        Expr::Choice(choices) => argument(selected(choices, names), names),
        Expr::Fallback(a, b, _) => match argument(a, names) {
            Data::Null => argument(b, names),
            given => given,
        },
        Expr::Object(fields) => Data::map(fields.iter().map(|(n, e)| (n.as_str(), argument(e, names)))),
        Expr::List(items) => Data::List(items.iter().map(|e| argument(e, names)).collect()),
        Expr::Null => Data::Null,
        Expr::If(c, y, n) => argument(if eval(c, names).truthy() { y } else { n }, names),
        e => eval(e, names).into(),
    }
}

// Keep absence distinct from empty text until the fallback is chosen.
// Reading the display value of a list or record never copies its contents.
fn present(e: &Expr, names: &dyn Names) -> Option<Value> {
    match e {
        Expr::Name(n, f) => names.value(n, f.as_deref()),
        Expr::Choice(choices) => present(selected(choices, names), names),
        Expr::Fallback(a, b, _) => present(a, names).or_else(|| present(b, names)),
        Expr::Null => None,
        _ => Some(eval(e, names)),
    }
}

/// Evaluates `e`.
pub(crate) fn eval(e: &Expr, names: &dyn Names) -> Value {
    let ev = |e: &Expr| eval(e, names);
    match e {
        Expr::Lit(v) => v.clone(),
        Expr::Name(..) | Expr::Fallback(..) | Expr::Choice(_) => present(e, names).unwrap_or_else(|| Value::from("")),
        Expr::App { name, site, args } => {
            let given = args.iter().map(|a| argument(a, names)).collect();
            names.call(name, *site, given, args)
        }
        Expr::Not(a) => Value::Bool(!ev(a).truthy()),
        Expr::Neg(a) => Value::Num(-ev(a).num()),
        Expr::Bin(Op::And, a, b) => {
            let a = ev(a);
            if a.truthy() { ev(b) } else { a }
        }
        Expr::Bin(Op::Or, a, b) => {
            let a = ev(a);
            if a.truthy() { a } else { ev(b) }
        }
        Expr::Bin(op, a, b) => {
            let (a, b) = (ev(a), ev(b));
            match op {
                Op::Add => match (&a, &b) {
                    (Value::Num(x), Value::Num(y)) => Value::Num(x + y),
                    _ => Value::Str(format!("{a}{b}").into()),
                },
                Op::Sub => Value::Num(a.num() - b.num()),
                Op::Mul => Value::Num(a.num() * b.num()),
                Op::Div => Value::Num(a.num() / b.num()),
                Op::Rem => Value::Num(a.num() % b.num()),
                Op::Eq => Value::Bool(a == b),
                Op::Ne => Value::Bool(a != b),
                Op::Lt | Op::Le | Op::Gt | Op::Ge => {
                    let order = match (&a, &b) {
                        (Value::Str(x), Value::Str(y)) => x.partial_cmp(y),
                        _ => a.num().partial_cmp(&b.num()),
                    };
                    let Some(o) = order else { return Value::Bool(false) };
                    Value::Bool(match op {
                        Op::Lt => o.is_lt(),
                        Op::Le => o.is_le(),
                        Op::Gt => o.is_gt(),
                        _ => o.is_ge(),
                    })
                }
                Op::And | Op::Or => unreachable!("handled above"),
            }
        }
        Expr::If(c, y, n) => {
            if ev(c).truthy() {
                ev(y)
            } else {
                ev(n)
            }
        }
        Expr::Translate {
            key,
            attribute,
            source,
            plural,
            args,
        } => {
            let key = ev(key).to_string();
            let attribute = attribute.as_ref().map(|a| ev(a).to_string());
            let args: Vec<_> = args
                .iter()
                .map(|(name, value)| TranslationArg { name, value: ev(value) })
                .collect();
            let request = Translation {
                key: &key,
                attribute: attribute.as_deref(),
                source: source.as_deref(),
                plural: plural.as_deref(),
                args: &args,
            };
            let text = names.translate(request).unwrap_or_else(|| request.fallback());
            Value::Str(text.into())
        }
        Expr::Call(Func::Fixed, args) => {
            let digits = ev(&args[1]).num().clamp(0.0, 20.0) as usize;
            Value::Str(format!("{:.*}", digits, ev(&args[0]).num()).into())
        }
        Expr::Call(Func::Round, args) => Value::Num(ev(&args[0]).num().round()),
        Expr::Call(Func::Json, args) => Value::Str(argument(&args[0], names).to_json().into()),
        Expr::Object(_) | Expr::List(_) | Expr::Null => argument(e, names).shown(),
    }
}
