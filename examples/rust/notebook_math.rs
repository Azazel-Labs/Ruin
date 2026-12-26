//! What the notebook's formulas come to. `notebook_latex.rs` reads the LaTeX into a tree of [`Node`]s; [`understand`]
//! reads that as mathematics (an implied product, `\sin 2x`, a sum's index, an integral's `dx`) and says what to do
//! with it: work out a value, or draw a curve or a surface. Whatever it can't read it says so, in words the cell shows
//! under the formula, which is typeset all the same.

/// A piece of a formula as it's written, before it's read as mathematics.
#[derive(Clone, Debug, PartialEq)]
pub enum Node {
    Num(f64),
    Ch(char),
    Fun(String),
    Group(Vec<Node>),
    /// `\left` and `\right` round what's between them.
    Fence(Option<char>, Option<char>, Vec<Node>),
    Frac(Vec<Node>, Vec<Node>),
    Root(Vec<Node>, Option<Vec<Node>>),
    Script {
        base: Vec<Node>,
        sub: Option<Vec<Node>>,
        sup: Option<Vec<Node>>,
    },
    /// Something the notebook sets and can't work out, by its name.
    Other(&'static str),
}

/// A function of one number.
type Function = fn(f64) -> f64;

/// A formula ready to be worked out: names are places in the list of values it's given.
#[derive(Clone, Debug)]
pub enum Expr {
    Num(f64),
    Var(usize),
    Neg(Box<Expr>),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
    Pow(Box<Expr>, Box<Expr>),
    /// The root: of what, and which.
    Root(Box<Expr>, Box<Expr>),
    Call(Function, Box<Expr>),
    /// The largest, or the smallest, of several.
    Extreme(bool, Vec<Expr>),
    /// A sum or a product over whole numbers.
    Series {
        product: bool,
        index: usize,
        from: Box<Expr>,
        to: Box<Expr>,
        of: Box<Expr>,
    },
    Integral {
        over: usize,
        from: Box<Expr>,
        to: Box<Expr>,
        of: Box<Expr>,
    },
    Derivative {
        by: usize,
        of: Box<Expr>,
    },
}

/// The most terms a sum adds up.
const TERMS: f64 = 10_000.0;
/// How many pieces an integral is taken in: checked against half as many.
const PIECES: usize = 32;
/// Where each piece is looked at, either side of its middle, and how much each counts (Gauss's five points).
const GAUSS: [(f64, f64); 5] = [
    (0.0, 0.568_888_888_888_888_9),
    (-0.538_469_310_105_683_1, 0.478_628_670_499_366_5),
    (0.538_469_310_105_683_1, 0.478_628_670_499_366_5),
    (-0.906_179_845_938_664, 0.236_926_885_056_189_1),
    (0.906_179_845_938_664, 0.236_926_885_056_189_1),
];

impl Expr {
    /// Its value with `v` for its names (the places of sums' and integrals' own names are written over). NaN where
    /// it has none.
    pub fn value(&self, v: &mut [f64]) -> f64 {
        match self {
            Expr::Num(n) => *n,
            Expr::Var(i) => v[*i],
            Expr::Neg(a) => -a.value(v),
            Expr::Add(a, b) => a.value(v) + b.value(v),
            Expr::Sub(a, b) => a.value(v) - b.value(v),
            Expr::Mul(a, b) => a.value(v) * b.value(v),
            Expr::Div(a, b) => a.value(v) / b.value(v),
            Expr::Pow(a, b) => a.value(v).powf(b.value(v)),
            Expr::Root(a, n) => {
                let (a, n) = (a.value(v), n.value(v));
                // An odd root of a negative number is a negative number.
                if a < 0.0 && (n.rem_euclid(2.0) - 1.0).abs() < 1e-9 {
                    -(-a).powf(1.0 / n)
                } else {
                    a.powf(1.0 / n)
                }
            }
            Expr::Call(f, a) => f(a.value(v)),
            Expr::Extreme(largest, of) => of
                .iter()
                .map(|a| a.value(v))
                .reduce(|a, b| match (a.is_nan() || b.is_nan(), *largest) {
                    (true, _) => f64::NAN,
                    (_, true) => a.max(b),
                    (_, false) => a.min(b),
                })
                .unwrap_or(f64::NAN),
            Expr::Series {
                product,
                index,
                from,
                to,
                of,
            } => {
                let (from, to) = (from.value(v).round(), to.value(v).floor());
                if !(to - from).is_finite() || to - from >= TERMS {
                    return f64::NAN;
                }
                let mut total = if *product { 1.0 } else { 0.0 };
                let mut n = from;
                while n <= to {
                    v[*index] = n;
                    let term = of.value(v);
                    if *product {
                        total *= term;
                    } else {
                        total += term;
                    }
                    n += 1.0;
                }
                total
            }
            Expr::Integral { over, from, to, of } => {
                let (from, to) = (from.value(v), to.value(v));
                let rough = integral(of, *over, from, to, PIECES / 2, v);
                let fine = integral(of, *over, from, to, PIECES, v);
                // One that keeps changing as it's cut finer has no value to give (1/x from 0), or none found here.
                if (fine - rough).abs() <= 1e-4 * fine.abs().max(1e-3) {
                    fine
                } else {
                    f64::NAN
                }
            }
            Expr::Derivative { by, of } => {
                let at = v[*by];
                let step = 1e-5 * at.abs().max(1.0);
                v[*by] = at + step;
                let after = of.value(v);
                v[*by] = at - step;
                let before = of.value(v);
                v[*by] = at;
                (after - before) / (2.0 * step)
            }
        }
    }

    /// Roughly how many steps one value takes, to know what's too slow to draw while a slider moves.
    pub fn cost(&self) -> f64 {
        match self {
            Expr::Num(_) | Expr::Var(_) => 1.0,
            Expr::Neg(a) | Expr::Call(_, a) => 1.0 + a.cost(),
            Expr::Add(a, b)
            | Expr::Sub(a, b)
            | Expr::Mul(a, b)
            | Expr::Div(a, b)
            | Expr::Pow(a, b)
            | Expr::Root(a, b) => 1.0 + a.cost() + b.cost(),
            Expr::Extreme(_, of) => of.iter().map(Expr::cost).sum(),
            Expr::Series { of, to, .. } => {
                let terms = if let Expr::Num(n) = **to {
                    n.clamp(1.0, TERMS)
                } else {
                    20.0
                };
                terms * of.cost()
            }
            Expr::Integral { of, .. } => (PIECES * 3 / 2 * GAUSS.len()) as f64 * of.cost(),
            Expr::Derivative { of, .. } => 2.0 * of.cost(),
        }
    }
}

/// The integral of `of` over `v[over]`, in `pieces` pieces. An endless side is squeezed into a piece of length 1.
fn integral(of: &Expr, over: usize, from: f64, to: f64, pieces: usize, v: &mut [f64]) -> f64 {
    let (a, b) = match (from.is_finite(), to.is_finite()) {
        (true, true) => (from, to),
        (true, false) if to > 0.0 => (0.0, 1.0),
        (false, true) if from < 0.0 => (0.0, 1.0),
        (false, false) if from < 0.0 && to > 0.0 => (-1.0, 1.0),
        _ => return f64::NAN,
    };
    let half = (b - a) / pieces as f64 / 2.0;
    let mut total = 0.0;
    for i in 0..pieces {
        let middle = a + half * (2 * i + 1) as f64;
        for (off, weight) in GAUSS {
            let t = middle + off * half;
            // Where that is on the line, and how much the squeeze shrank it there.
            let (x, stretch) = match (from.is_finite(), to.is_finite()) {
                (true, true) => (t, 1.0),
                (true, false) => (from + t / (1.0 - t), (1.0 - t).powi(-2)),
                (false, true) => (to - t / (1.0 - t), (1.0 - t).powi(-2)),
                (false, false) => (t / (1.0 - t * t), (1.0 + t * t) / (1.0 - t * t).powi(2)),
            };
            v[over] = x;
            total += weight * stretch * of.value(v);
        }
    }
    total * half
}

/// `n!`, and between whole numbers the gamma function that goes through it (Lanczos's approximation).
fn factorial(n: f64) -> f64 {
    if n.fract() == 0.0 {
        return match n {
            n if n < 0.0 => f64::NAN,
            n if n > 170.0 => f64::INFINITY,
            n => (2..=n as u32).map(f64::from).product(),
        };
    }
    const G: [f64; 9] = [
        0.999_999_999_999_809_9,
        676.520_368_121_885_1,
        -1_259.139_216_722_402_8,
        771.323_428_777_653_1,
        -176.615_029_162_140_6,
        12.507_343_278_686_905,
        -0.138_571_095_265_720_12,
        9.984_369_578_019_572e-6,
        1.505_632_735_149_311_6e-7,
    ];
    if n < -0.5 {
        let pi = std::f64::consts::PI;
        return pi / ((pi * (n + 1.0)).sin() * factorial(-n - 1.0));
    }
    let t = n + 7.5;
    let sum = (1..9).fold(G[0], |s, i| s + G[i] / (n + i as f64));
    std::f64::consts::TAU.sqrt() * t.powf(n + 0.5) * (-t).exp() * sum
}

/// The function LaTeX names `name`, or its inverse (`\sin^{-1}`).
fn function(name: &str, inverse: bool) -> Option<Function> {
    Some(match (name, inverse) {
        ("sin", false) | ("arcsin", true) => f64::sin,
        ("cos", false) | ("arccos", true) => f64::cos,
        ("tan", false) | ("arctan", true) => f64::tan,
        ("arcsin", false) | ("sin", true) => f64::asin,
        ("arccos", false) | ("cos", true) => f64::acos,
        ("arctan", false) | ("tan", true) => f64::atan,
        ("sinh", false) => f64::sinh,
        ("cosh", false) => f64::cosh,
        ("tanh", false) => f64::tanh,
        ("sinh", true) => f64::asinh,
        ("cosh", true) => f64::acosh,
        ("tanh", true) => f64::atanh,
        ("cot", false) => |x| 1.0 / x.tan(),
        ("sec", false) => |x| 1.0 / x.cos(),
        ("csc", false) => |x| 1.0 / x.sin(),
        ("coth", false) => |x| 1.0 / x.tanh(),
        ("exp", false) | ("ln", true) => f64::exp,
        ("ln", false) | ("exp", true) => f64::ln,
        ("log" | "lg", false) => f64::log10,
        ("sgn", false) => |x| if x == 0.0 { 0.0 } else { x.signum() },
        _ => return None,
    })
}

/// Why a formula can't be worked out, as the cell says it.
pub type Why = String;

/// What a formula means to the notebook.
#[derive(Clone, Debug)]
pub struct Formula {
    pub kind: Kind,
    /// The names left for sliders to set, in the order they're written, and their places among the values.
    pub params: Vec<(String, usize)>,
    /// How many values it's worked out with.
    pub places: usize,
}

#[derive(Clone, Debug)]
pub enum Kind {
    Value(Expr),
    /// Two sides said to be equal, with nothing left to choose.
    Check(Expr, Expr),
    Curve {
        name: String,
        x: usize,
        y: Expr,
    },
    /// `r = …` round a circle, by the angle.
    Polar {
        angle: usize,
        r: Expr,
    },
    Surface {
        x: usize,
        y: usize,
        z: Expr,
    },
}

/// The names a formula uses: its own, and those only a sum or an integral knows.
#[derive(Default)]
struct Names {
    all: Vec<(String, Scope)>,
}

#[derive(Clone, Copy, PartialEq)]
enum Scope {
    Free,
    /// A sum's index or an integral's variable, while it's being read.
    Bound,
    /// The same, once it's done with.
    Gone,
}

impl Names {
    fn place(&mut self, name: &str) -> usize {
        let find = |scope| self.all.iter().rposition(|(n, s)| n == name && *s == scope);
        if let Some(i) = find(Scope::Bound).or_else(|| find(Scope::Free)) {
            return i;
        }
        self.all.push((name.to_string(), Scope::Free));
        self.all.len() - 1
    }

    fn bind(&mut self, name: &str) -> usize {
        self.all.push((name.to_string(), Scope::Bound));
        self.all.len() - 1
    }

    fn is_bound(&self, name: &str) -> bool {
        self.all.iter().any(|(n, s)| n == name && *s == Scope::Bound)
    }

    fn free(&self) -> impl Iterator<Item = (&str, usize)> {
        let free = self.all.iter().enumerate().filter(|(_, (_, s))| *s == Scope::Free);
        free.map(|(i, (n, _))| (n.as_str(), i))
    }

    fn has(&self, name: &str) -> bool {
        self.free().any(|(n, _)| n == name)
    }
}

/// What the formula written as `nodes` means, or why the notebook can only set it.
pub fn understand(nodes: &[Node]) -> Result<Formula, Why> {
    if nodes.is_empty() {
        return Err("Type a formula in LaTeX.".into());
    }
    let sides: Vec<&[Node]> = nodes.split(|n| *n == Node::Ch('=')).collect();
    let mut names = Names::default();
    let (left, right) = match sides[..] {
        [all] => (None, all),
        [left, right] => (Some(left), right),
        _ => return Err("Set, not worked out: it has more than one equals sign.".into()),
    };
    let defined = left.and_then(definition);
    let given = defined.as_ref().map_or(&[][..], |(_, of)| of);
    // First, so a function's own variables are there even when it doesn't use them.
    for name in given {
        names.place(name);
    }
    let value = read(right, &mut names)?;
    if let Some(left) = left {
        // `x = x^2` says something of x, and defines nothing.
        let itself = |(name, of): &(String, Vec<String>)| names.has(name) && !of.contains(name);
        if defined.as_ref().is_none_or(itself) {
            let left = read(left, &mut names)?;
            if names.free().next().is_some() {
                return Err("An equation: set, not solved. Write y = … or f(x) = … to plot it.".into());
            }
            return Ok(finish(Kind::Check(left, value), &names, &[]));
        }
    }
    let name = defined.as_ref().map_or("", |(name, _)| name.as_str());
    let first = |of: &[&str]| of.iter().find(|n| names.has(n)).map(|n| (*n).to_string());
    let axes: Vec<String> = if !given.is_empty() {
        given.to_vec()
    } else if names.has("x") && names.has("y") {
        vec!["x".into(), "y".into()]
    } else {
        let one = if name == "r" {
            &["θ", "ϕ", "φ", "t", "x"]
        } else {
            &["x", "t", "θ", "y", "ϕ"]
        };
        first(one).into_iter().collect()
    };
    let places: Vec<usize> = axes.iter().map(|n| names.place(n)).collect();
    let kind = match places[..] {
        [] => Kind::Value(value),
        [angle] if name == "r" => Kind::Polar { angle, r: value },
        [x] => Kind::Curve {
            name: axes[0].clone(),
            x,
            y: value,
        },
        [x, y] => Kind::Surface { x, y, z: value },
        _ => return Err("Set, not plotted: it's a function of more than two variables.".into()),
    };
    Ok(finish(kind, &names, &places))
}

fn finish(kind: Kind, names: &Names, axes: &[usize]) -> Formula {
    let params = names.free().filter(|(_, i)| !axes.contains(i));
    Formula {
        kind,
        params: params.map(|(n, i)| (n.to_string(), i)).collect(),
        places: names.all.len(),
    }
}

/// The name `left` defines and what it's a function of, for `y` and `f(x, y)`; `None` for anything else.
fn definition(left: &[Node]) -> Option<(String, Vec<String>)> {
    let (head, rest) = left.split_first()?;
    let name = match head {
        Node::Ch(c) if c.is_alphabetic() => c.to_string(),
        Node::Script { base, sub, sup: None } => subscripted(base, sub.as_deref()?)?,
        _ => return None,
    };
    let of = match rest {
        [] => return Some((name, Vec::new())),
        [Node::Ch('('), of @ .., Node::Ch(')')] => of,
        [Node::Fence(Some('('), Some(')'), of)] => of,
        _ => return None,
    };
    let variable = |part: &[Node]| match part {
        [Node::Ch(c)] if c.is_alphabetic() && *c != 'π' => Some(c.to_string()),
        _ => None,
    };
    let of = of.split(|n| *n == Node::Ch(',')).map(variable).collect::<Option<_>>()?;
    Some((name, of))
}

/// The name `x_0` spells, as `x0` would be too short to tell from `x·0`.
fn subscripted(base: &[Node], sub: &[Node]) -> Option<String> {
    let [Node::Ch(c)] = base else { return None };
    if !c.is_alphabetic() || sub.is_empty() {
        return None;
    }
    let mut name = format!("{c}_");
    for n in sub {
        match n {
            Node::Ch(c) if c.is_alphanumeric() => name.push(*c),
            Node::Num(n) => name.push_str(&n.to_string()),
            _ => return None,
        }
    }
    Some(name)
}

/// All of `nodes` as one expression.
fn read(nodes: &[Node], names: &mut Names) -> Result<Expr, Why> {
    let mut p = Parser {
        nodes,
        at: 0,
        names,
        bars: 0,
    };
    let e = p.sum()?;
    match p.peek() {
        None => Ok(e),
        Some(n) => Err(cannot(n)),
    }
}

/// That `node` is more than the notebook reads.
fn cannot(node: &Node) -> Why {
    let what = match node {
        Node::Other(what) => (*what).to_string(),
        Node::Fun(name) => format!("“{name}”"),
        Node::Ch(')' | ']' | '}') => return "A bracket is closed that was never opened.".into(),
        Node::Ch(c) => format!("“{c}”"),
        _ => "part of it".into(),
    };
    format!("Set, not worked out: the notebook doesn't know what to do with {what}.")
}

struct Parser<'n, 'v> {
    nodes: &'n [Node],
    at: usize,
    names: &'v mut Names,
    /// How many `|` are open, which says whether the next one opens or closes.
    bars: usize,
}

fn boxed(e: Expr) -> Box<Expr> {
    Box::new(e)
}

impl<'n> Parser<'n, '_> {
    fn peek(&self) -> Option<&'n Node> {
        self.nodes.get(self.at)
    }

    fn eat(&mut self, c: char) -> bool {
        let there = self.peek() == Some(&Node::Ch(c));
        self.at += usize::from(there);
        there
    }

    fn inside(&mut self, nodes: &[Node]) -> Result<Expr, Why> {
        read(nodes, self.names)
    }

    /// Terms added and taken away.
    fn sum(&mut self) -> Result<Expr, Why> {
        let mut e = if self.eat('-') {
            Expr::Neg(boxed(self.product()?))
        } else {
            self.eat('+');
            self.product()?
        };
        loop {
            if self.eat('+') {
                e = Expr::Add(boxed(e), boxed(self.product()?));
            } else if self.eat('-') {
                e = Expr::Sub(boxed(e), boxed(self.product()?));
            } else {
                return Ok(e);
            }
        }
    }

    /// Factors multiplied and divided, with a sign or side by side.
    fn product(&mut self) -> Result<Expr, Why> {
        let mut e = self.factor()?;
        loop {
            if self.eat('*') {
                e = Expr::Mul(boxed(e), boxed(self.factor()?));
            } else if self.eat('/') {
                e = Expr::Div(boxed(e), boxed(self.factor()?));
            } else if self.peek().is_some_and(|n| self.begins(n)) {
                e = Expr::Mul(boxed(e), boxed(self.factor()?));
            } else {
                return Ok(e);
            }
        }
    }

    /// Whether `node` begins a factor, so one before it is multiplied by it.
    fn begins(&self, node: &Node) -> bool {
        match node {
            Node::Ch('|') => self.bars == 0,
            Node::Ch(c) => c.is_alphabetic() || "([{⌊⌈∞∑∏∫".contains(*c),
            Node::Script { base, .. } => match &base[..] {
                [Node::Ch('|')] => self.bars == 0,
                [Node::Ch(')' | ']' | '}' | '⌋' | '⌉')] => false,
                _ => true,
            },
            _ => true,
        }
    }

    /// Whether `node` goes on with a function's argument written without brackets: `\sin 2x`, but not on into
    /// `\sin x \cos x` or `\sin x (1 + x)`.
    fn goes_on(&self, node: &Node) -> bool {
        let stops = |n: &Node| {
            matches!(
                n,
                Node::Fun(_) | Node::Fence(..) | Node::Ch('(' | '[' | '{' | '∑' | '∏' | '∫')
            )
        };
        let stop = match node {
            Node::Script { base, .. } => base.first().is_some_and(stops),
            n => stops(n),
        };
        !stop && self.begins(node)
    }

    fn factor(&mut self) -> Result<Expr, Why> {
        let mut e = self.atom()?;
        while self.eat('!') {
            e = Expr::Call(factorial, boxed(e));
        }
        Ok(e)
    }

    fn atom(&mut self) -> Result<Expr, Why> {
        let Some(node) = self.peek() else {
            return Err("Not finished: something is missing at the end.".into());
        };
        self.at += 1;
        match node {
            Node::Num(n) => Ok(Expr::Num(*n)),
            Node::Ch('-') => Ok(Expr::Neg(boxed(self.factor()?))),
            Node::Ch('+') => self.factor(),
            Node::Ch('∞') => Ok(Expr::Num(f64::INFINITY)),
            Node::Ch('|') => {
                self.bars += 1;
                let e = self.sum()?;
                let power = self.close('|')?;
                self.bars -= 1;
                Ok(raised(Expr::Call(f64::abs, boxed(e)), power))
            }
            Node::Ch(open @ ('(' | '[' | '{' | '⌊' | '⌈')) => {
                let (e, power) = self.bracket(*open)?;
                Ok(raised(e, power))
            }
            Node::Ch(sign @ ('∑' | '∏' | '∫')) => self.large(*sign, None, None),
            Node::Ch(c) if c.is_alphabetic() => self.name(&c.to_string()),
            Node::Fun(name) => self.call(name, None, None),
            Node::Group(inside) => self.inside(inside),
            Node::Fence(open, close, inside) => {
                let e = self.inside(inside)?;
                match (open, close) {
                    (Some('|'), Some('|')) => Ok(Expr::Call(f64::abs, boxed(e))),
                    (Some('⌊'), Some('⌋')) => Ok(Expr::Call(f64::floor, boxed(e))),
                    (Some('⌈'), Some('⌉')) => Ok(Expr::Call(f64::ceil, boxed(e))),
                    (Some('(' | '[' | '{'), Some(')' | ']' | '}')) => Ok(e),
                    _ => Err(cannot(&Node::Other("those brackets"))),
                }
            }
            Node::Frac(top, bottom) => self.fraction(top, bottom),
            Node::Root(of, which) => {
                let of = self.inside(of)?;
                match which {
                    None => Ok(Expr::Call(f64::sqrt, boxed(of))),
                    Some(n) => Ok(Expr::Root(boxed(of), boxed(self.inside(n)?))),
                }
            }
            Node::Script { base, sub, sup } => self.script(base, sub.as_deref(), sup.as_deref()),
            Node::Ch(_) | Node::Other(_) => Err(cannot(node)),
        }
    }

    /// What's in the bracket just opened by `open`, and the power it's raised to.
    fn bracket(&mut self, open: char) -> Result<(Expr, Option<Expr>), Why> {
        // Bars outside a bracket don't close in it.
        let bars = std::mem::take(&mut self.bars);
        let e = self.sum()?;
        let (close, e) = match open {
            '⌊' => ('⌋', Expr::Call(f64::floor, boxed(e))),
            '⌈' => ('⌉', Expr::Call(f64::ceil, boxed(e))),
            '[' => (']', e),
            '{' => ('}', e),
            _ => (')', e),
        };
        let power = self.close(close)?;
        self.bars = bars;
        Ok((e, power))
    }

    /// Goes past the closing `c`. LaTeX gives a power written after a bracket to the bracket: `(x + 1)^2` is a
    /// `)` squared.
    fn close(&mut self, c: char) -> Result<Option<Expr>, Why> {
        if self.eat(c) {
            return Ok(None);
        }
        match self.peek() {
            Some(Node::Script {
                base,
                sub: None,
                sup: Some(power),
            }) if base[..] == [Node::Ch(c)] => {
                self.at += 1;
                self.inside(power).map(Some)
            }
            None => Err(format!("Not finished: “{c}” is missing.")),
            Some(n) => Err(cannot(n)),
        }
    }

    fn name(&mut self, name: &str) -> Result<Expr, Why> {
        if !self.names.is_bound(name) {
            match name {
                "e" => return Ok(Expr::Num(std::f64::consts::E)),
                "π" => return Ok(Expr::Num(std::f64::consts::PI)),
                "i" => return Err("Set, not worked out: the notebook has no complex numbers.".into()),
                _ => {}
            }
        }
        Ok(Expr::Var(self.names.place(name)))
    }

    fn script(&mut self, base: &[Node], sub: Option<&[Node]>, sup: Option<&[Node]>) -> Result<Expr, Why> {
        let e = match (base, sub) {
            ([Node::Ch(sign @ ('∑' | '∏' | '∫'))], _) => return self.large(*sign, sub, sup),
            ([Node::Fun(name)], _) => return self.call(name, sub, sup),
            (_, None) => self.inside(base)?,
            (_, Some(sub)) => match subscripted(base, sub) {
                Some(name) => self.name(&name)?,
                None => return Err(cannot(&Node::Other("that subscript"))),
            },
        };
        let power = sup.map(|p| self.inside(p)).transpose()?;
        Ok(raised(e, power))
    }

    fn call(&mut self, name: &str, sub: Option<&[Node]>, sup: Option<&[Node]>) -> Result<Expr, Why> {
        let unknown = || cannot(&Node::Fun(name.to_string()));
        if matches!(name, "max" | "min") {
            if sub.is_some() || sup.is_some() {
                return Err(unknown());
            }
            return self.extreme(name == "max").ok_or_else(unknown)?;
        }
        let inverse = matches!(sup, Some([Node::Ch('-'), Node::Num(1.0)]));
        let f = function(name, inverse).ok_or_else(unknown)?;
        let base = match (name, sub) {
            (_, None) => None,
            ("log", Some(base)) => Some(self.inside(base)?),
            _ => return Err(unknown()),
        };
        let (of, power) = self.argument()?;
        let e = match base {
            Some(base) => Expr::Div(
                boxed(Expr::Call(f64::ln, boxed(of))),
                boxed(Expr::Call(f64::ln, boxed(base))),
            ),
            None => Expr::Call(f, boxed(of)),
        };
        let own = match sup {
            Some(p) if !inverse => Some(self.inside(p)?),
            _ => None,
        };
        // `\sin(x)^2` squares the sine, as `\sin^2(x)` does.
        Ok(raised(raised(e, power), own))
    }

    /// What a function is of: what's in the bracket after it, or the factors written up to the next sign.
    fn argument(&mut self) -> Result<(Expr, Option<Expr>), Why> {
        if let Some(Node::Ch(open @ ('(' | '[' | '{'))) = self.peek() {
            self.at += 1;
            return self.bracket(*open);
        }
        if let Some(Node::Script {
            base,
            sub: None,
            sup: Some(power),
        }) = self.peek()
            && let [Node::Fence(Some('(' | '['), Some(')' | ']'), inside)] = &base[..]
        {
            self.at += 1;
            return Ok((self.inside(inside)?, Some(self.inside(power)?)));
        }
        let mut e = self.factor()?;
        let bracketed = matches!(self.nodes.get(self.at - 1), Some(Node::Fence(..)));
        while !bracketed && self.peek().is_some_and(|n| self.goes_on(n)) {
            e = Expr::Mul(boxed(e), boxed(self.factor()?));
        }
        Ok((e, None))
    }

    /// The list after `\max` or `\min`; `None` when there's no bracket after it.
    fn extreme(&mut self, largest: bool) -> Option<Result<Expr, Why>> {
        let node = self.peek()?;
        let parts = match node {
            Node::Fence(Some('(' | '{'), Some(')' | '}'), inside) => {
                self.at += 1;
                inside.split(|n| *n == Node::Ch(',')).map(|p| self.inside(p)).collect()
            }
            Node::Ch(open @ ('(' | '{')) => {
                self.at += 1;
                self.list(if *open == '(' { ')' } else { '}' })
            }
            _ => return None,
        };
        Some(parts.map(|of| Expr::Extreme(largest, of)))
    }

    fn list(&mut self, close: char) -> Result<Vec<Expr>, Why> {
        let mut of = vec![self.sum()?];
        while self.eat(',') {
            of.push(self.sum()?);
        }
        match self.close(close)? {
            None => Ok(of),
            Some(_) => Err(cannot(&Node::Other("a power there"))),
        }
    }

    fn fraction(&mut self, top: &[Node], bottom: &[Node]) -> Result<Expr, Why> {
        if let [Node::Ch('d' | '∂'), rest @ ..] = top
            && let [Node::Ch('d' | '∂'), by @ ..] = bottom
        {
            return match (rest, by) {
                ([], [Node::Ch(by)]) if by.is_alphabetic() => {
                    let by = self.names.place(&by.to_string());
                    let of = boxed(self.product()?);
                    Ok(Expr::Derivative { by, of })
                }
                _ => Err(cannot(&Node::Other(
                    "that derivative (it takes “d/dx” of what follows)",
                ))),
            };
        }
        let top = self.inside(top)?;
        Ok(Expr::Div(boxed(top), boxed(self.inside(bottom)?)))
    }

    /// A sum, a product or an integral, with its limits.
    fn large(&mut self, sign: char, sub: Option<&[Node]>, sup: Option<&[Node]>) -> Result<Expr, Why> {
        let (Some(sub), Some(sup)) = (sub, sup) else {
            return Err("Set, not worked out: it needs a limit below and one above.".into());
        };
        let to = boxed(self.inside(sup)?);
        if sign == '∫' {
            let from = boxed(self.inside(sub)?);
            let (of, over) = self.differential()?;
            let place = self.names.bind(&over);
            let of = if of.is_empty() {
                Ok(Expr::Num(1.0))
            } else {
                self.inside(of)
            };
            self.names.all[place].1 = Scope::Gone;
            return Ok(Expr::Integral {
                over: place,
                from,
                to,
                of: boxed(of?),
            });
        }
        let [Node::Ch(index), Node::Ch('='), from @ ..] = sub else {
            return Err("Set, not worked out: under a sum goes where it starts, such as n=0.".into());
        };
        if matches!(*to, Expr::Num(n) if n.is_infinite()) {
            return Err("Set, not worked out: the notebook doesn't add up endless sums. Put a letter on top.".into());
        }
        let from = boxed(self.inside(from)?);
        let place = self.names.bind(&index.to_string());
        let of = self.product();
        self.names.all[place].1 = Scope::Gone;
        Ok(Expr::Series {
            product: sign == '∏',
            index: place,
            from,
            to,
            of: boxed(of?),
        })
    }

    /// What an integral is of, up to its own `dx`, and the name after the `d`.
    fn differential(&mut self) -> Result<(&'n [Node], String), Why> {
        let rest = &self.nodes[self.at..];
        let mut inner = 0;
        for (i, node) in rest.iter().enumerate() {
            let another = match node {
                Node::Script { base, .. } => base[..] == [Node::Ch('∫')],
                n => *n == Node::Ch('∫'),
            };
            inner += usize::from(another);
            if *node == Node::Ch('d')
                && let Some(Node::Ch(over)) = rest.get(i + 1)
                && over.is_alphabetic()
            {
                if inner == 0 {
                    self.at += i + 2;
                    return Ok((&rest[..i], over.to_string()));
                }
                inner -= 1;
            }
        }
        Err("Not finished: the integral has no “dx”.".into())
    }
}

/// `e` to the `power`, if it has one.
fn raised(e: Expr, power: Option<Expr>) -> Expr {
    match power {
        Some(p) => Expr::Pow(boxed(e), boxed(p)),
        None => e,
    }
}

/// `v` as a person would write it: six places at most, and a power of ten for the very large and small.
pub fn written(v: f64) -> String {
    if v.is_nan() {
        return "undefined".into();
    }
    if v.is_infinite() {
        return if v > 0.0 { "∞".into() } else { "−∞".into() };
    }
    let trim = |s: String| match s.contains('.') {
        true => s.trim_end_matches('0').trim_end_matches('.').to_string(),
        false => s,
    };
    let size = v.abs();
    let text = if size != 0.0 && !(1e-4..1e7).contains(&size) {
        let e = format!("{v:.5e}");
        let (digits, power) = e.split_once('e').unwrap_or((&e, "0"));
        format!("{}·10^{power}", trim(digits.to_string()))
    } else {
        trim(format!("{v:.6}"))
    };
    // A rounded-away minus sign, and the sign a formula has.
    if text == "-0" {
        "0".into()
    } else {
        text.replace('-', "−")
    }
}
