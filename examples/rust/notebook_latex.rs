//! The notebook's LaTeX. The `katex-rs` crate (KaTeX in Rust) reads it; what it read goes two ways: [`typeset`] gives
//! the cell its MathML, and the tree of [`Node`]s that `notebook_math.rs` finds the formula's meaning in.
//!
//! KaTeX writes its MathML for screen readers and draws with HTML of its own, so [`tidy`] finishes it for being drawn:
//! the space round `\sin`, a minus that's a sign and not a subtraction, letters in other styles, and tables' columns.

use katex::build_tree::build_tree;
use katex::dom_tree::HtmlDomNode;
use katex::mathml_tree::{MathDomNode, MathNode, MathNodeType, SpaceNode, TextNode};
use katex::parser::parse_node::{AnyParseNode, ParseNodeOp};
use katex::tree::VirtualNode;
use katex::types::ParseError;
use katex::{KatexContext, OutputFormat, Settings, StrictSetting};

use super::math::Node;

thread_local! {
    /// What KaTeX knows of LaTeX: its commands and symbols, which take a moment to set out.
    static KATEX: KatexContext = KatexContext::default();
}

/// `source` as MathML, and as the tree its meaning is read from; or what's wrong with it.
pub fn typeset(source: &str) -> Result<(String, Vec<Node>), String> {
    let settings = Settings {
        display_mode: true,
        output: OutputFormat::Mathml,
        strict: StrictSetting::Bool(false),
        ..Settings::default()
    };
    KATEX.with(|ctx| {
        let tree = katex::parse(ctx, source, &settings).map_err(|e| wrong(&e))?;
        let span = build_tree(ctx, &tree, source, &settings).map_err(|e| wrong(&e))?;
        let mut html = String::from("<math display=\"block\">");
        for node in formula(span.children) {
            html.push_str(&node.to_markup().map_err(|e| wrong(&e))?);
        }
        html.push_str("</math>");
        Ok((html, nodes(ctx, &tree)))
    })
}

/// What the error says, as a sentence.
fn wrong(e: &ParseError) -> String {
    let text = e.kind.to_string();
    let mut chars = text.chars();
    let first = chars.next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
    format!("{first}{}.", chars.as_str().trim_end_matches('.'))
}

/// What goes in the `math`: the first thing in the `semantics` in it, whose other is the LaTeX again.
fn formula(children: Vec<HtmlDomNode>) -> Vec<MathDomNode> {
    let math = children.into_iter().find_map(|n| match n {
        HtmlDomNode::MathML(math) => Some(math),
        _ => None,
    });
    let within = |n: MathNode| n.children.into_iter().next();
    match math.and_then(within) {
        Some(MathDomNode::Math(semantics)) => row(semantics.children.into_iter().take(1)),
        _ => Vec::new(),
    }
}

/// The attributes MathML Core has, of those KaTeX writes.
const ATTRIBUTES: [&str; 20] = [
    "accent",
    "accentunder",
    "depth",
    "displaystyle",
    "form",
    "height",
    "largeop",
    "linethickness",
    "lspace",
    "mathbackground",
    "mathcolor",
    "mathsize",
    "maxsize",
    "minsize",
    "movablelimits",
    "rspace",
    "scriptlevel",
    "stretchy",
    "voffset",
    "width",
];

/// `node` as it's drawn: with only what MathML Core has, and what KaTeX leaves to its HTML put in.
fn tidy(mut node: MathNode) -> MathNode {
    let variant = node.attributes.remove("mathvariant");
    let align = node.attributes.remove("columnalign").unwrap_or_default();
    let gaps = node.attributes.remove("columnspacing").unwrap_or_default();
    let boxed = node.attributes.remove("notation").is_some_and(|n| n == "box");
    // A size in KaTeX's `+6pt` and `-0.5width` is from before Core.
    node.attributes
        .retain(|k, v| ATTRIBUTES.contains(&k.as_str()) && !v.starts_with('+') && !v.ends_with("width"));
    if node.node_type == MathNodeType::Menclose {
        node.node_type = MathNodeType::Mrow;
        if boxed {
            node.set_attribute("style", "border: 1px solid; padding: 0.3em");
        }
    }
    match variant.as_deref() {
        None | Some("italic") => {}
        Some("normal") => node.set_attribute("mathvariant", "normal"),
        Some(style) => {
            for child in &mut node.children {
                if let MathDomNode::Text(t) = child {
                    t.text = t.text.chars().map(|c| styled(c, style)).collect();
                }
            }
        }
    }
    let children = std::mem::take(&mut node.children).into_iter();
    node.children = match node.node_type {
        MathNodeType::Mover
        | MathNodeType::Munder
        | MathNodeType::Munderover
        | MathNodeType::Msup
        | MathNodeType::Msub
        | MathNodeType::Msubsup
        | MathNodeType::Mfrac
        | MathNodeType::Mroot => children.map(one).collect(),
        MathNodeType::Mtable => {
            let mut rows = row(children);
            columns(&mut rows, &align, &gaps);
            rows
        }
        // Cells KaTeX leaves for numbering equations.
        MathNodeType::Mtr => row(children.filter(|c| {
            let class = c.as_math_node().map(|c| &c.classes);
            !class.is_some_and(|c| c.contains("mtr-glue") || c.contains("mml-eqn-num"))
        })),
        _ => row(children),
    };
    node
}

/// `node`, one of a fixed number: several in its place go in an `mrow`.
fn one(node: MathDomNode) -> MathDomNode {
    let mut within = row([node]);
    if within.len() == 1 {
        return within.remove(0);
    }
    MathNode::with_children(MathNodeType::Mrow, within).into()
}

/// Gives each cell of a table's `rows` its column's side, and its half of the gaps between them.
fn columns(rows: &mut [MathDomNode], align: &str, gaps: &str) {
    let gaps: Vec<f64> = gaps
        .split_ascii_whitespace()
        .filter_map(|g| g.strip_suffix("em")?.parse().ok())
        .collect();
    // The last one is every further column's.
    let gap = |i: usize| gaps.get(i).or(gaps.last()).copied().unwrap_or(1.0) / 2.0;
    for tr in rows.iter_mut().filter_map(MathDomNode::as_math_node_mut) {
        let last = tr.children.len().saturating_sub(1);
        let mut sides = align.split_ascii_whitespace();
        for (i, td) in tr.children.iter_mut().enumerate() {
            let left = if i == 0 { 0.0 } else { gap(i - 1) };
            let right = if i == last { 0.0 } else { gap(i) };
            let side = sides.next().unwrap_or("center");
            if let MathDomNode::Math(td) = td {
                let style = format!("text-align: {side}; padding-left: {left}em; padding-right: {right}em");
                td.set_attribute("style", style);
            }
        }
    }
}

/// What a thing in a row is to its neighbors.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Part {
    /// A letter, a number, a fraction: whatever stands for itself.
    Plain,
    /// A function's name: `sin`, with whatever is on it.
    Function,
    /// The sign after a function's name that says it's one.
    Apply,
    Open,
    Close,
    /// What a `\left` and `\right` are round.
    Fenced,
    /// An operator, which has its own space.
    Sign,
    Space,
}

fn part(node: &MathDomNode) -> Part {
    let MathDomNode::Math(n) = node else {
        return Part::Space;
    };
    match n.node_type {
        MathNodeType::Mo => match n.children.first() {
            Some(MathDomNode::Text(TextNode { text })) => match text.as_str() {
                "\u{2061}" => Part::Apply,
                "(" | "[" | "{" | "⌊" | "⌈" | "⟨" => Part::Open,
                ")" | "]" | "}" | "⌋" | "⌉" | "⟩" | "!" => Part::Close,
                _ => Part::Sign,
            },
            _ => Part::Sign,
        },
        MathNodeType::Mspace => Part::Space,
        MathNodeType::Mtext if node.to_text().trim().is_empty() => Part::Space,
        MathNodeType::Mrow => match (n.children.first().map(part), n.children.last().map(part)) {
            (_, Some(Part::Apply)) => Part::Function,
            (Some(Part::Open), Some(Part::Close)) => Part::Fenced,
            _ => Part::Plain,
        },
        MathNodeType::Mover
        | MathNodeType::Munder
        | MathNodeType::Munderover
        | MathNodeType::Msup
        | MathNodeType::Msub
        | MathNodeType::Msubsup => n.children.first().map_or(Part::Plain, part),
        _ => Part::Plain,
    }
}

/// TeX's thin space, in em.
const THIN: f64 = 0.1667;

fn space(width: f64) -> MathDomNode {
    MathDomNode::Space(SpaceNode { width, character: None })
}

/// `children` tidied and side by side, with the spaces LaTeX has between them that MathML doesn't.
fn row(children: impl IntoIterator<Item = MathDomNode>) -> Vec<MathDomNode> {
    let mut flat = Vec::new();
    for child in children {
        match child {
            MathDomNode::Fragment(f) => flat.extend(row(f.children)),
            MathDomNode::Math(n) => flat.push(tidy(n).into()),
            // KaTeX has the narrow ones as characters.
            MathDomNode::Space(s) => flat.push(space(s.width)),
            other => flat.push(other),
        }
    }
    let parts: Vec<Part> = flat.iter().map(part).collect();
    let mut out: Vec<MathDomNode> = Vec::with_capacity(flat.len());
    for (i, mut node) in flat.into_iter().enumerate() {
        let before = i.checked_sub(1).map(|i| parts[i]);
        let after = parts.get(i + 1).copied();
        let named = parts[i] == Part::Function || (parts[i] == Part::Plain && after == Some(Part::Apply));
        if named && matches!(before, Some(Part::Plain | Part::Close | Part::Fenced)) {
            out.push(space(THIN));
        }
        // A sign after nothing, a bracket or another sign takes nothing away: it's the next thing's own.
        let last = parts[..i].iter().rev().find(|p| **p != Part::Space);
        if parts[i] == Part::Sign
            && matches!(
                last,
                None | Some(Part::Open | Part::Sign | Part::Apply | Part::Function)
            )
            && matches!(node.to_text().as_str(), "−" | "-" | "+" | "±" | "∓")
            && let Some(mo) = node.as_math_node_mut()
            && mo.node_type == MathNodeType::Mo
        {
            mo.set_attribute("form", "prefix");
        }
        out.push(node);
        let named = matches!(parts[i], Part::Function | Part::Apply);
        if named && matches!(after, Some(Part::Plain | Part::Function | Part::Fenced)) {
            out.push(space(THIN));
        }
    }
    out
}

/// `c` in one of LaTeX's other alphabets, which are characters of their own; as it is where it has none.
fn styled(c: char, style: &str) -> char {
    // The ones Unicode had before it had the alphabets.
    let own = match (style, c) {
        ("script", 'B') => 'ℬ',
        ("script", 'E') => 'ℰ',
        ("script", 'F') => 'ℱ',
        ("script", 'H') => 'ℋ',
        ("script", 'I') => 'ℐ',
        ("script", 'L') => 'ℒ',
        ("script", 'M') => 'ℳ',
        ("script", 'R') => 'ℛ',
        ("script", 'e') => 'ℯ',
        ("script", 'g') => 'ℊ',
        ("script", 'o') => 'ℴ',
        ("fraktur", 'C') => 'ℭ',
        ("fraktur", 'H') => 'ℌ',
        ("fraktur", 'I') => 'ℑ',
        ("fraktur", 'R') => 'ℜ',
        ("fraktur", 'Z') => 'ℨ',
        ("double-struck", 'C') => 'ℂ',
        ("double-struck", 'H') => 'ℍ',
        ("double-struck", 'N') => 'ℕ',
        ("double-struck", 'P') => 'ℙ',
        ("double-struck", 'Q') => 'ℚ',
        ("double-struck", 'R') => 'ℝ',
        ("double-struck", 'Z') => 'ℤ',
        _ => '\0',
    };
    if own != '\0' {
        return own;
    }
    // Where each alphabet's A and 0 are.
    let (letters, digits) = match style {
        "bold" => (0x1D400, Some(0x1D7CE)),
        "bold-italic" => (0x1D468, Some(0x1D7CE)),
        "script" => (0x1D49C, None),
        "fraktur" => (0x1D504, None),
        "double-struck" => (0x1D538, Some(0x1D7D8)),
        "sans-serif" => (0x1D5A0, Some(0x1D7E2)),
        "bold-sans-serif" => (0x1D5D4, Some(0x1D7EC)),
        "sans-serif-italic" => (0x1D608, Some(0x1D7E2)),
        "sans-serif-bold-italic" => (0x1D63C, Some(0x1D7EC)),
        "monospace" => (0x1D670, Some(0x1D7F6)),
        _ => return c,
    };
    let at = match c {
        'A'..='Z' => Some(letters + (c as u32 - 'A' as u32)),
        'a'..='z' => Some(letters + 26 + (c as u32 - 'a' as u32)),
        '0'..='9' => digits.map(|d| d + (c as u32 - '0' as u32)),
        _ => None,
    };
    at.and_then(char::from_u32).unwrap_or(c)
}

/// The formula `tree` is, as the notebook reads it.
fn nodes(ctx: &KatexContext, tree: &[AnyParseNode]) -> Vec<Node> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < tree.len() {
        if digit(&tree[at]).is_some() {
            at += number(ctx, &tree[at..], &mut out);
        } else {
            read(ctx, &tree[at], &mut out);
            at += 1;
        }
    }
    out
}

/// The digit, or the point, `node` is.
fn digit(node: &AnyParseNode) -> Option<char> {
    let AnyParseNode::TextOrd(t) = node else { return None };
    let mut chars = t.text.chars();
    match (chars.next(), chars.next()) {
        (Some(c @ ('0'..='9' | '.')), None) => Some(c),
        _ => None,
    }
}

/// Reads the number `tree` starts with, digit by digit, `1,000` with its thousands marked. LaTeX gives a power to
/// the digit before it, and people to the number. Returns how much of `tree` that was.
fn number(ctx: &KatexContext, tree: &[AnyParseNode], out: &mut Vec<Node>) -> usize {
    let mut text = String::new();
    let mut at = 0;
    let digits = |from: usize| tree[from.min(tree.len())..].iter().map_while(digit);
    loop {
        for c in digits(at) {
            text.push(c);
            at += 1;
        }
        let comma = matches!(tree.get(at), Some(AnyParseNode::Atom(a)) if &*a.text == ",");
        let whole = !text.contains('.') && (1..=3).contains(&(text.len() % 4));
        let three = digits(at + 1).take_while(char::is_ascii_digit).count() == 3;
        // As many digits before the first comma as there can be, and three after each.
        if !(comma && whole && three && (text.len() <= 3 || text.contains(','))) {
            break;
        }
        text.push(',');
        at += 1;
    }
    let value = |text: &str| {
        let plain = text.replace(',', "");
        plain.parse().map_or(Node::Other("that number"), Node::Num)
    };
    if let Some(AnyParseNode::SupSub(s)) = tree.get(at)
        && let Some(last) = s.base.as_deref().and_then(digit)
    {
        text.push(last);
        out.push(Node::Script {
            base: vec![value(&text)],
            sub: s.sub.as_deref().map(|n| within(ctx, n)),
            sup: s.sup.as_deref().map(|n| within(ctx, n)),
        });
        return at + 1;
    }
    out.push(value(&text));
    at
}

/// What `node` is, or what's in it when it's a group.
fn within(ctx: &KatexContext, node: &AnyParseNode) -> Vec<Node> {
    match node {
        AnyParseNode::OrdGroup(g) => nodes(ctx, &g.body),
        n => nodes(ctx, std::slice::from_ref(n)),
    }
}

/// Reads `node`, which isn't a number, onto the end of `out`: nothing for one that only spaces.
fn read(ctx: &KatexContext, node: &AnyParseNode, out: &mut Vec<Node>) {
    let sign = |name: &str| {
        let own = ctx.symbols.get_math(name).and_then(|s| s.replace);
        let mut chars = name.chars();
        match (own, chars.next(), chars.next()) {
            (Some(c), ..) | (None, Some(c), None) => Node::Ch(plain(c)),
            _ => Node::Other("that sign"),
        }
    };
    // Several things that are one: a group, unless there's just the one.
    let group = |body: &[AnyParseNode]| {
        let mut inside = nodes(ctx, body);
        if inside.len() == 1 {
            inside.remove(0)
        } else {
            Node::Group(inside)
        }
    };
    let read = match node {
        AnyParseNode::MathOrd(t) => sign(&t.text),
        AnyParseNode::TextOrd(t) => sign(&t.text),
        AnyParseNode::Atom(t) => sign(&t.text),
        AnyParseNode::Delimsizing(d) => sign(&d.delim),
        AnyParseNode::Middle(d) => sign(&d.delim),
        AnyParseNode::OrdGroup(g) => group(&g.body),
        AnyParseNode::Mclass(g) => group(&g.body),
        AnyParseNode::Font(f) => return out.extend(nodes(ctx, std::slice::from_ref(&*f.body))),
        AnyParseNode::Styling(g) => return out.extend(nodes(ctx, &g.body)),
        AnyParseNode::Color(g) => return out.extend(nodes(ctx, &g.body)),
        AnyParseNode::Sizing(g) => return out.extend(nodes(ctx, &g.body)),
        AnyParseNode::Tag(g) => return out.extend(nodes(ctx, &g.body)),
        AnyParseNode::HtmlMathMl(g) => return out.extend(nodes(ctx, &g.mathml)),
        AnyParseNode::MathChoice(g) => return out.extend(nodes(ctx, &g.display)),
        AnyParseNode::Spacing(_) | AnyParseNode::Kern(_) | AnyParseNode::Cr(_) | AnyParseNode::Internal(_) => return,
        AnyParseNode::Text(t) if t.body.iter().all(|n| matches!(n, AnyParseNode::Spacing(_))) => return,
        AnyParseNode::Text(_) => Node::Other("words"),
        AnyParseNode::Op(ParseNodeOp::Symbol { name, symbol: true, .. }) => sign(name),
        AnyParseNode::Op(ParseNodeOp::Symbol { name, .. }) => Node::Fun(name.trim_start_matches('\\').to_string()),
        AnyParseNode::OperatorName(o) => Node::Fun(o.body.iter().filter_map(AnyParseNode::text).collect()),
        AnyParseNode::SupSub(s) => Node::Script {
            base: s.base.as_deref().map_or_else(Vec::new, |n| within(ctx, n)),
            sub: s.sub.as_deref().map(|n| within(ctx, n)),
            sup: s.sup.as_deref().map(|n| within(ctx, n)),
        },
        AnyParseNode::Genfrac(f) if f.has_bar_line => Node::Frac(within(ctx, &f.numer), within(ctx, &f.denom)),
        AnyParseNode::Genfrac(_) => Node::Other("a stack"),
        AnyParseNode::Sqrt(r) => Node::Root(within(ctx, &r.body), r.index.as_ref().map(|n| within(ctx, n))),
        AnyParseNode::LeftRight(f) => {
            let side = |delim: &str| match sign(delim) {
                Node::Ch(c) if c != '.' => Some(c),
                _ => None,
            };
            Node::Fence(side(&f.left), side(&f.right), nodes(ctx, &f.body))
        }
        AnyParseNode::Array(_) => Node::Other("a matrix or a table"),
        AnyParseNode::Accent(_)
        | AnyParseNode::AccentUnder(_)
        | AnyParseNode::Overline(_)
        | AnyParseNode::Underline(_) => Node::Other("a letter with a mark on it"),
        _ => Node::Other("part of it"),
    };
    out.push(read);
}

/// A character as the reader looks for it: the several signs for one thing as one.
fn plain(c: char) -> char {
    match c {
        '−' => '-',
        '∗' | '⋅' | '·' | '×' => '*',
        '÷' | '∕' => '/',
        '∣' => '|',
        'µ' => 'μ',
        c => c,
    }
}
