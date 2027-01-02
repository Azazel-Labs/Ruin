//! Snippets: text with places in it to go through and fill in, written as VS Code and TextMate have them, such as
//! `for (let ${1:i} = 0; $1 < ${2:n}; $1++) {\n\t$0\n}`.

mod parse;
mod transform;

use std::ops::Range;
use std::sync::Arc;

pub(super) use transform::Transform;

/// A snippet as it's written. Its variables have no values yet.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Snippet {
    nodes: Vec<Node>,
}

#[derive(Clone, Debug, PartialEq)]
enum Node {
    Text(String),
    Stop(Stop),
    /// What can be picked from, all that's in its stop. There's always one.
    Choice(Vec<String>),
    Variable(Variable),
}

/// A place to go to. Those with one number are filled in together.
#[derive(Clone, Debug, PartialEq)]
struct Stop {
    /// 0 is where it ends.
    number: u32,
    transform: Option<Arc<Transform>>,
    nodes: Vec<Node>,
}

#[derive(Clone, Debug, PartialEq)]
struct Variable {
    name: String,
    transform: Option<Arc<Transform>>,
    /// What it is when it has no value.
    nodes: Vec<Node>,
}

/// A snippet as it's put in.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Written {
    pub(super) text: String,
    /// In the order they begin, each after the one it's in.
    pub(super) places: Vec<Spot>,
    /// Whether there's text outside them.
    pub(super) has_text: bool,
    /// Whether there's nothing to go through in it.
    pub(super) is_plain: bool,
}

/// A stop of a snippet that's put in.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Spot {
    pub(super) number: u32,
    /// In the snippet's text.
    pub(super) range: Range<usize>,
    /// What it does to its text when it's left.
    pub(super) transform: Option<Arc<Transform>>,
    /// What can be picked from there.
    pub(super) options: Vec<String>,
    /// The one it's in.
    pub(super) parent: Option<usize>,
    /// Whether it has text besides that of those in it.
    pub(super) has_text: bool,
}

/// What a variable's value is by its name, with the text before it in the snippet, if there's any.
pub(super) type Values<'a> = dyn FnMut(&str, Option<&str>) -> Option<String> + 'a;

impl Snippet {
    /// Text that's put in as it is.
    pub(super) fn plain(text: &str) -> Snippet {
        Snippet {
            nodes: vec![Node::Text(text.to_owned())],
        }
    }

    pub(super) fn read(source: &str) -> Snippet {
        parse::read(source)
    }

    /// Ends it after its text when it has no end of its own. One without stops gets one only when it `must`.
    pub(super) fn end(&mut self, must: bool) {
        let (mut any, mut ends) = (false, false);
        each_stop(&self.nodes, &mut |stop| {
            any = true;
            ends |= stop.number == 0;
        });
        if !ends && (any || must) {
            self.nodes.push(Node::Stop(Stop {
                number: 0,
                transform: None,
                nodes: Vec::new(),
            }));
        }
    }

    /// Makes a place, with its name there, of each variable that isn't `known` and says nothing for when it has no value.
    /// VS Code does so for the snippets in files, as `${name}` was often meant as one.
    pub(super) fn mend(&mut self, known: &dyn Fn(&str) -> bool) {
        let mut last = 0;
        each_stop(&self.nodes, &mut |stop| last = last.max(stop.number));
        mend(&mut self.nodes, known, &mut (last, Vec::new()));
    }

    /// Whether there's nothing to go through in it: it has no stops, or one that's where it ends, after all its text.
    pub(super) fn is_plain(&self) -> bool {
        let mut count = 0;
        each_stop(&self.nodes, &mut |_| count += 1);
        let ends = matches!(self.nodes.last(), Some(Node::Stop(stop)) if stop.number == 0 && stop.nodes.is_empty());
        count == 0 || (count == 1 && ends)
    }

    /// Gives its variables their values.
    pub(super) fn fill(&mut self, values: &mut Values<'_>) {
        fill(&mut self.nodes, &mut None, values);
    }

    /// Indents its lines after the first by what's before them where it goes, and writes its indentation as `normal` does.
    /// What's picked from stays as it's written.
    pub(super) fn indent(&mut self, before: &str, normal: &dyn Fn(&str) -> String) {
        indent(&mut self.nodes, &mut None, before, normal);
    }

    pub(super) fn written(&self) -> Written {
        let mut written = Written {
            is_plain: self.is_plain(),
            ..Written::default()
        };
        write(&self.nodes, None, &mut written);
        written
    }
}

fn each_stop(nodes: &[Node], see: &mut dyn FnMut(&Stop)) {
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

/// `numbers` has the last one there is, and those the names have got.
fn mend(nodes: &mut [Node], known: &dyn Fn(&str) -> bool, numbers: &mut (u32, Vec<(String, u32)>)) {
    for node in nodes {
        match node {
            Node::Variable(v) if v.nodes.is_empty() && !known(&v.name) => {
                let (last, given) = &mut *numbers;
                let number = given.iter().find(|(name, _)| *name == v.name).map(|g| g.1);
                let number = number.unwrap_or_else(|| {
                    *last += 1;
                    given.push((v.name.clone(), *last));
                    *last
                });
                *node = Node::Stop(Stop {
                    number,
                    transform: None,
                    nodes: vec![Node::Text(std::mem::take(&mut v.name))],
                });
            }
            Node::Stop(Stop { nodes, .. }) | Node::Variable(Variable { nodes, .. }) => mend(nodes, known, numbers),
            Node::Text(_) | Node::Choice(_) => {}
        }
    }
}

/// `last` is the character before the next piece of text, if there is one.
fn indent(nodes: &mut [Node], last: &mut Option<char>, before: &str, normal: &dyn Fn(&str) -> String) {
    for node in nodes {
        match node {
            Node::Text(text) => {
                let mut lines = text.split('\n').enumerate().map(|(i, line)| match (i, *last) {
                    (0, None) => normal(line),
                    (0, Some(c)) if c != '\n' => line.to_owned(),
                    _ => normal(&format!("{before}{line}")),
                });
                let mut out = lines.next().unwrap_or_default();
                for line in lines {
                    out.push('\n');
                    out.push_str(&line);
                }
                *last = out.chars().next_back().or(*last);
                *text = out;
            }
            Node::Choice(options) => *last = options[0].chars().next_back().or(*last),
            Node::Stop(Stop { nodes, .. }) | Node::Variable(Variable { nodes, .. }) => {
                indent(nodes, last, before, normal)
            }
        }
    }
}

fn fill(nodes: &mut [Node], before: &mut Option<String>, values: &mut Values<'_>) {
    for node in nodes {
        match node {
            Node::Text(text) => *before = Some(text.clone()),
            Node::Choice(_) => {}
            Node::Stop(stop) => fill(&mut stop.nodes, before, values),
            Node::Variable(variable) => {
                let mut value = values(&variable.name, before.as_deref());
                if let Some(transform) = &variable.transform {
                    value = Some(transform.of(value.as_deref().unwrap_or("")));
                }
                if let Some(value) = value {
                    variable.nodes = vec![Node::Text(value)];
                }
                fill(&mut variable.nodes, before, values);
            }
        }
    }
}

fn write(nodes: &[Node], parent: Option<usize>, written: &mut Written) {
    for node in nodes {
        let text = match node {
            Node::Text(text) => text,
            Node::Choice(options) => &options[0],
            Node::Variable(variable) => {
                write(&variable.nodes, parent, written);
                continue;
            }
            Node::Stop(stop) => {
                let (at, start) = (written.places.len(), written.text.len());
                let options = match &stop.nodes[..] {
                    [Node::Choice(options)] => options.clone(),
                    _ => Vec::new(),
                };
                written.places.push(Spot {
                    number: stop.number,
                    range: start..start,
                    transform: stop.transform.clone(),
                    options,
                    parent,
                    has_text: false,
                });
                write(&stop.nodes, Some(at), written);
                written.places[at].range.end = written.text.len();
                continue;
            }
        };
        written.text.push_str(text);
        match parent {
            Some(parent) => written.places[parent].has_text |= !text.is_empty(),
            None => written.has_text |= !text.is_empty(),
        }
    }
}

#[cfg(test)]
mod tests;
