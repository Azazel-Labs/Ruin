//! Snippets: text with places in it to go through and fill in, written as VS Code and TextMate have them, such as
//! `for (let ${1:i} = 0; $1 < ${2:n}; $1++) {\n\t$0\n}`.

mod parse;
mod transform;

use std::ops::Range;
use std::sync::Arc;

use transform::Transform;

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

    /// Whether it's only text, or text that ends at its end.
    pub(super) fn is_plain(&self) -> bool {
        match &self.nodes[..] {
            [] | [Node::Text(_)] => true,
            [Node::Stop(stop)] | [Node::Text(_), Node::Stop(stop)] => stop.number == 0 && stop.nodes.is_empty(),
            _ => false,
        }
    }

    /// Gives its variables their values.
    pub(super) fn fill(&mut self, values: &mut Values<'_>) {
        fill(&mut self.nodes, &mut None, values);
    }

    /// Changes its text, piece by piece.
    pub(super) fn each_text(&mut self, change: &mut dyn FnMut(&mut String)) {
        each_text(&mut self.nodes, change);
    }

    pub(super) fn written(&self) -> Written {
        let mut written = Written::default();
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

fn each_text(nodes: &mut [Node], change: &mut dyn FnMut(&mut String)) {
    for node in nodes {
        match node {
            Node::Text(text) => change(text),
            Node::Choice(options) => options.iter_mut().for_each(&mut *change),
            Node::Stop(Stop { nodes, .. }) | Node::Variable(Variable { nodes, .. }) => each_text(nodes, change),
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
        match node {
            Node::Text(text) => written.text.push_str(text),
            Node::Choice(options) => written.text.push_str(&options[0]),
            Node::Variable(variable) => write(&variable.nodes, parent, written),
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
                });
                write(&stop.nodes, Some(at), written);
                written.places[at].range.end = written.text.len();
            }
        }
    }
}

#[cfg(test)]
mod tests;
