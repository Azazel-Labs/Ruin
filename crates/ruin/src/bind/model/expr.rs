//! The expressions markup binds: names and their fields (`score`, `item.name`), numbers, strings in quotes,
//! `true` and `false`; `!` and `-`; `*`, `/`, `%`, `+` (which joins strings), `-`; comparisons; `&&` and `||`;
//! `a ? b : c`; parentheses; calls of the app's functions (`money(gold)`); and the functions `t(key, name: value, ...)` and `t_attr(key, attribute, ...)` (translations), `fixed(x, digits)` and
//! `round(x)`.

use std::cell::Cell;
use std::fmt;
use std::ops::Deref;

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
}

/// A name as it's written, and where what it names is.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Name {
    text: String,
    /// Set when the expression is bound, so that running it looks nothing up.
    pub place: Cell<Place>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Place {
    /// In the model, at this place of its sources.
    Model(u32),
    /// The record of the list the expression is in.
    Item,
    /// That record's index.
    Index,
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
    let mut p = Parser { src, pos: 0, sites };
    let e = p.ternary()?;
    p.space();
    if p.pos < src.len() {
        return Err(p.error(format!("`{}` after the expression", &src[p.pos..])));
    }
    Ok(e)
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
    sites: &'a Cell<u32>,
}

impl Parser<'_> {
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

    fn ternary(&mut self) -> Result<Expr, ParseError> {
        let cond = self.binary(0)?;
        if !self.eat("?") {
            return Ok(cond);
        }
        let yes = self.ternary()?;
        if !self.eat(":") {
            return Err(self.error("`:` for the `?`".into()));
        }
        let no = self.ternary()?;
        Ok(Expr::If(Box::new(cond), Box::new(yes), Box::new(no)))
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
        if self.eat("!") {
            return Ok(Expr::Not(Box::new(self.unary()?)));
        }
        if self.eat("-") {
            return Ok(Expr::Neg(Box::new(self.unary()?)));
        }
        self.primary()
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
        let name = self.name()?;
        match name.as_str() {
            "true" => return Ok(Expr::Lit(Value::Bool(true))),
            "false" => return Ok(Expr::Lit(Value::Bool(false))),
            _ => {}
        }
        if self.eat("(") {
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
        let mut field = if self.eat(".") { Some(self.name()?) } else { None };
        // A field of a field, `entry.value.price`, is one name with its dots.
        while let Some(f) = &mut field
            && self.eat(".")
        {
            f.push('.');
            f.push_str(&self.name()?);
        }
        // Nowhere, until the expression is bound.
        let place = Cell::new(Place::Model(u32::MAX));
        Ok(Expr::Name(Name { text: name, place }, field))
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

/// Calls `f` with each name (and its field), each call of an app's function and each translation in `e`.
pub(crate) fn walk<'a>(e: &'a Expr, f: &mut dyn FnMut(&'a Expr)) {
    match e {
        Expr::Lit(_) => {}
        Expr::Name(..) => f(e),
        Expr::Not(a) | Expr::Neg(a) => walk(a, f),
        Expr::Bin(_, a, b) => {
            walk(a, f);
            walk(b, f);
        }
        Expr::If(a, b, c) => {
            walk(a, f);
            walk(b, f);
            walk(c, f);
        }
        Expr::Call(_, args) => args.iter().for_each(|a| walk(a, f)),
        Expr::App { args, .. } => {
            f(e);
            args.iter().for_each(|a| walk(a, f));
        }
        Expr::Translate {
            key, attribute, args, ..
        } => {
            f(e);
            walk(key, f);
            if let Some(attribute) = attribute {
                walk(attribute, f);
            }
            args.iter().for_each(|(_, a)| walk(a, f));
        }
    }
}

/// What an expression reads.
pub(crate) trait Names {
    /// The value of a name, or of a field of it: `price`, or `value.price` for a field's field.
    fn value(&self, name: &Name, field: Option<&str>) -> Value;
    /// The same with a list or a record whole, for a function's argument.
    fn data(&self, name: &Name, field: Option<&str>) -> Data;
    /// What the app's function `name` answers for `args`, which are what `from` says, called from `site`.
    fn call(&self, name: &str, site: u32, args: Vec<Data>, from: &[Expr]) -> Value;
    /// What the app's translator has for `request`, if it has it.
    fn translate(&self, request: Translation<'_>) -> Option<String>;
}

/// What `e` gives a function it's an argument of: a name's list or record whole, else its value.
pub(crate) fn argument(e: &Expr, names: &dyn Names) -> Data {
    match e {
        Expr::Name(n, f) => names.data(n, f.as_deref()),
        e => eval(e, names).into(),
    }
}

/// Evaluates `e`.
pub(crate) fn eval(e: &Expr, names: &dyn Names) -> Value {
    let ev = |e: &Expr| eval(e, names);
    match e {
        Expr::Lit(v) => v.clone(),
        Expr::Name(n, f) => names.value(n, f.as_deref()),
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
    }
}
