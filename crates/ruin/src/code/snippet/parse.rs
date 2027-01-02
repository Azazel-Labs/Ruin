//! Reading a snippet. What isn't written right is text, as in VS Code: nothing fails.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use super::transform::{Format, Part, Transform};
use super::{Node, Snippet, Stop, Variable};

/// How deep stops and variables can be in each other. What's deeper is text.
const DEEPEST: usize = 100;
/// How many nodes can come from stops that take what another one has.
const MOST_COPIES: usize = 10_000;

pub(super) fn read(source: &str) -> Snippet {
    let mut reader = Reader {
        source,
        token: Token::default(),
        depth: 0,
    };
    reader.token = reader.token_at(0);
    let mut nodes = Vec::new();
    while reader.node(&mut nodes) {}
    share(&mut nodes);
    Snippet { nodes }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Kind {
    /// One of `$:,{}\/|+-?`.
    Sign(u8),
    Number,
    Name,
    Other,
    #[default]
    End,
}

#[derive(Clone, Copy, Debug, Default)]
struct Token {
    kind: Kind,
    start: usize,
    end: usize,
}

struct Reader<'a> {
    source: &'a str,
    token: Token,
    depth: usize,
}

/// Puts a node at the end. Text goes to the text before it.
fn push(nodes: &mut Vec<Node>, node: Node) {
    match (nodes.last_mut(), node) {
        (Some(Node::Text(before)), Node::Text(text)) => before.push_str(&text),
        (_, node) => nodes.push(node),
    }
}

fn push_text(nodes: &mut Vec<Node>, text: &str) {
    push(nodes, Node::Text(text.to_owned()));
}

impl<'a> Reader<'a> {
    fn token_at(&self, start: usize) -> Token {
        let bytes = &self.source.as_bytes()[start..];
        let is_name = |b: &u8| b.is_ascii_alphabetic() || *b == b'_';
        let long = |is: &dyn Fn(&u8) -> bool| bytes.iter().take_while(|b| is(b)).count();
        let (kind, len) = match bytes.first() {
            None => (Kind::End, 0),
            Some(&b) if is_sign(b) => (Kind::Sign(b), 1),
            Some(b) if b.is_ascii_digit() => (Kind::Number, long(&u8::is_ascii_digit)),
            Some(b) if is_name(b) => (Kind::Name, long(&|b| is_name(b) || b.is_ascii_digit())),
            _ => (
                Kind::Other,
                long(&|b| !is_sign(*b) && !is_name(b) && !b.is_ascii_digit()),
            ),
        };
        Token {
            kind,
            start,
            end: start + len,
        }
    }

    fn text(&self) -> &'a str {
        &self.source[self.token.start..self.token.end]
    }

    /// Goes on to the next token, and gives this one's text.
    fn take(&mut self) -> &'a str {
        let text = self.text();
        self.token = self.token_at(self.token.end);
        text
    }

    fn take_if(&mut self, kind: Kind) -> Option<&'a str> {
        (self.token.kind == kind).then(|| self.take())
    }

    fn sign(&mut self, sign: u8) -> bool {
        self.take_if(Kind::Sign(sign)).is_some()
    }

    fn any_sign(&mut self, signs: &[u8]) -> Option<&'a str> {
        signs.iter().find_map(|&sign| self.take_if(Kind::Sign(sign)))
    }

    /// Reads one, or stays where it was.
    fn try_to<T>(&mut self, read: impl FnOnce(&mut Self) -> Option<T>) -> Option<T> {
        let token = self.token;
        let found = read(self);
        if found.is_none() {
            self.token = token;
        }
        found
    }

    /// Reads what's next into `nodes`, and says whether there was anything.
    fn node(&mut self, nodes: &mut Vec<Node>) -> bool {
        if self.token.kind == Kind::End {
            return false;
        }
        if self.sign(b'\\') {
            push_text(nodes, self.any_sign(b"$}\\").unwrap_or("\\"));
            return true;
        }
        if self.depth < DEEPEST
            && self.token.kind == Kind::Sign(b'$')
            && let Some(found) = self.try_to(Self::stop_or_variable)
        {
            found.into_iter().for_each(|node| push(nodes, node));
            return true;
        }
        push_text(nodes, self.take());
        true
    }

    /// `$1`, `$name`, `${1}`, `${1:text}`, `${1|one,two|}`, `${1/pattern/format/flags}`, and the same of names.
    fn stop_or_variable(&mut self) -> Option<Vec<Node>> {
        self.take();
        let braced = self.sign(b'{');
        let number = self.take_if(Kind::Number);
        let name = match number {
            Some(number) => number,
            None => self.take_if(Kind::Name)?,
        };
        let made = |transform, nodes| match number {
            // One that's too long to be a number is as big as they get.
            Some(number) => Node::Stop(Stop {
                number: number.parse().unwrap_or(u32::MAX),
                transform,
                nodes,
            }),
            None => Node::Variable(Variable {
                name: name.to_owned(),
                transform,
                nodes,
            }),
        };
        if !braced || self.sign(b'}') {
            return Some(vec![made(None, Vec::new())]);
        }
        if self.sign(b':') {
            self.depth += 1;
            let mut nodes = Vec::new();
            while !self.sign(b'}') {
                if !self.node(&mut nodes) {
                    // It has no end, so it's text, and what's in it isn't.
                    nodes.insert(0, Node::Text(format!("${{{name}:")));
                    self.depth -= 1;
                    return Some(nodes);
                }
            }
            self.depth -= 1;
            return Some(vec![made(None, nodes)]);
        }
        if self.sign(b'/') {
            let transform = self.transform()?;
            return Some(vec![made(Some(Arc::new(transform)), Vec::new())]);
        }
        if number.is_some_and(|number| number.bytes().any(|b| b != b'0')) && self.sign(b'|') {
            let options = self.options()?;
            return self.sign(b'}').then(|| vec![made(None, vec![Node::Choice(options)])]);
        }
        None
    }

    /// `one,two|`.
    fn options(&mut self) -> Option<Vec<String>> {
        let mut options = Vec::new();
        loop {
            let mut option = String::new();
            let start = self.token.start;
            while !matches!(self.token.kind, Kind::Sign(b',' | b'|') | Kind::End) {
                let text = self.take();
                let escaped = (text == "\\").then(|| self.any_sign(b",|\\")).flatten();
                option.push_str(escaped.unwrap_or(text));
            }
            if self.token.start == start {
                return None;
            }
            options.push(option);
            if self.sign(b'|') {
                return Some(options);
            }
            if !self.sign(b',') {
                return None;
            }
        }
    }

    /// `pattern/format/flags}`.
    fn transform(&mut self) -> Option<Transform> {
        let mut pattern = String::new();
        while !self.sign(b'/') {
            let text = self.some()?;
            let escaped = (text == "\\").then(|| self.any_sign(b"/")).flatten();
            pattern.push_str(escaped.unwrap_or(text));
        }
        let mut parts: Vec<Part> = Vec::new();
        while !self.sign(b'/') {
            if self.token.kind == Kind::Sign(b'$')
                && let Some(part) = self.try_to(Self::group)
            {
                parts.push(part);
                continue;
            }
            let text = self.some()?;
            let escaped = (text == "\\").then(|| self.any_sign(b"\\/")).flatten();
            let text = escaped.unwrap_or(text);
            match parts.last_mut() {
                Some(Part::Text(before)) => before.push_str(text),
                _ => parts.push(Part::Text(text.to_owned())),
            }
        }
        let mut flags = String::new();
        while !self.sign(b'}') {
            flags.push_str(self.some()?);
        }
        Transform::new(&pattern, &flags, parts)
    }

    /// What's next, unless it's the end.
    fn some(&mut self) -> Option<&'a str> {
        (self.token.kind != Kind::End).then(|| self.take())
    }

    /// `$1`, `${1}`, `${1:/upcase}`, `${1:+if}`, `${1:?if:else}`, `${1:-else}` or `${1:else}`.
    fn group(&mut self) -> Option<Part> {
        self.take();
        let braced = self.sign(b'{');
        let group = self.take_if(Kind::Number)?.parse().unwrap_or(usize::MAX);
        if !braced || self.sign(b'}') {
            return Some(Part::Group(group, Format::AsItIs));
        }
        if !self.sign(b':') {
            return None;
        }
        let format = if self.sign(b'/') {
            let name = self.take_if(Kind::Name)?;
            if !self.sign(b'}') {
                return None;
            }
            Format::named(name)
        } else if self.sign(b'+') {
            Format::If(Some(self.until(b'}')?), None)
        } else if self.sign(b'?') {
            Format::If(Some(self.until(b':')?), Some(self.until(b'}')?))
        } else {
            self.sign(b'-');
            Format::If(None, Some(self.until(b'}')?))
        };
        Some(Part::Group(group, format))
    }

    /// The text before a sign, when there's any.
    fn until(&mut self, end: u8) -> Option<String> {
        let mut text = String::new();
        while !self.sign(end) {
            let next = self.some()?;
            text.push_str(if next == "\\" { self.any_sign(b"$}\\")? } else { next });
        }
        (!text.is_empty()).then_some(text)
    }
}

fn is_sign(b: u8) -> bool {
    b"$:,{}\\/|+-?".contains(&b)
}

/// Gives each stop what the first of its number has, which is what they all begin with.
fn share(nodes: &mut [Node]) {
    let mut first = HashMap::new();
    find_first(nodes, &mut first);
    if !first.is_empty() {
        let mut sharing = Sharing {
            first: &first,
            seen: HashSet::new(),
            left: MOST_COPIES,
        };
        sharing.fill(nodes);
    }
}

fn find_first(nodes: &[Node], first: &mut HashMap<u32, Vec<Node>>) {
    each_stop(nodes, &mut |stop| {
        if stop.number != 0 && !stop.nodes.is_empty() && !first.contains_key(&stop.number) {
            first.insert(stop.number, stop.nodes.clone());
        }
    });
}

/// Calls `see` with each stop, those in others too.
fn each_stop(nodes: &[Node], see: &mut impl FnMut(&Stop)) {
    for node in nodes {
        match node {
            Node::Stop(stop) => {
                see(stop);
                each_stop(&stop.nodes, see);
            }
            Node::Variable(variable) => each_stop(&variable.nodes, see),
            Node::Text(_) | Node::Choice(_) => {}
        }
    }
}

struct Sharing<'a> {
    first: &'a HashMap<u32, Vec<Node>>,
    /// The numbers whose first is passed.
    seen: HashSet<u32>,
    /// How many nodes can still be copied.
    left: usize,
}

impl Sharing<'_> {
    fn fill(&mut self, nodes: &mut [Node]) {
        for node in nodes {
            match node {
                Node::Stop(stop) => match self.first.get(&stop.number) {
                    Some(shared) if stop.nodes.is_empty() || self.seen.contains(&stop.number) => {
                        // What was the first of its number counts, though it gives way here.
                        each_stop(&stop.nodes, &mut |gone| {
                            if !gone.nodes.is_empty() {
                                self.seen.insert(gone.number);
                            }
                        });
                        stop.nodes = self.copy(shared, &mut Vec::new());
                    }
                    _ => {
                        self.seen.insert(stop.number);
                        self.fill(&mut stop.nodes);
                    }
                },
                Node::Variable(variable) => self.fill(&mut variable.nodes),
                Node::Text(_) | Node::Choice(_) => {}
            }
        }
    }

    /// A copy of what a stop has, with what stops in it get from others. `inside` are those it's in.
    fn copy(&mut self, nodes: &[Node], inside: &mut Vec<u32>) -> Vec<Node> {
        let mut copies = Vec::with_capacity(nodes.len());
        for node in nodes {
            if self.left == 0 {
                break;
            }
            self.left -= 1;
            let mut copy = node.clone();
            match &mut copy {
                Node::Stop(stop) => {
                    if let Some(shared) = self.first.get(&stop.number)
                        && !inside.contains(&stop.number)
                    {
                        inside.push(stop.number);
                        stop.nodes = self.copy(shared, inside);
                        inside.pop();
                    }
                }
                Node::Variable(variable) => variable.nodes = self.copy(&variable.nodes, inside),
                Node::Text(_) | Node::Choice(_) => {}
            }
            copies.push(copy);
        }
        copies
    }
}
