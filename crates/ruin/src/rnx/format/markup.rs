//! Elements: their attributes, and what's between their tags.

use super::doc::Doc;
use super::{Formatter, says_skip};
use crate::rnx::markup::{VOID, is_style};

/// What's between two things that are between tags.
#[derive(Clone, Copy, PartialEq)]
enum Between {
    Nothing,
    /// A space or more on the same line, which is on the page and so has to stay.
    Space,
    /// A space or a line break between two words, which are the same.
    Words,
    /// Line breaks, at a tag's side, which aren't on the page.
    Lines(usize),
}

/// What's between tags: one thing that no line can end in, but for its own.
struct Child {
    before: Between,
    doc: Doc,
    is_word: bool,
    is_element: bool,
}

impl Formatter<'_> {
    /// An element, from its `<`.
    pub(super) fn element(&mut self) -> Doc {
        self.elements += 1;
        self.take(1);
        let tag = self.take_while(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | ':'));
        let mut attrs: Vec<Doc> = vec![];
        let (mut comments, mut lines) = (false, false);
        loop {
            let gap = self.gap();
            let Some(c) = self.peek() else { break };
            if c == '>' || self.rest().starts_with("/>") {
                break;
            }
            let at = self.at;
            if let Some(comment) = self.comment_in_tag() {
                comments = true;
                lines |= self.text[at..].starts_with("//");
                match attrs.last_mut() {
                    // What's after something on its line is about that.
                    Some(last) if gap.lines == 0 => {
                        let before = std::mem::replace(last, Doc::text(""));
                        *last = Doc::All(vec![before, Doc::text(" "), comment]);
                    }
                    _ => attrs.push(comment),
                }
                continue;
            }
            attrs.push(self.attribute());
            if self.at == at {
                break;
            }
        }
        let closed = self.rest().starts_with("/>");
        self.take(if closed { 2 } else { 1 }.min(self.rest().len()));
        let empty = closed || VOID.contains(&tag);
        // A function starts on the tag's own line, when it's all there is, however many it has.
        let hugs = attrs.len() == 1 && !comments && attrs[0].can_break();
        let end = match (empty, attrs.is_empty() || hugs) {
            (true, true) => Doc::text(" />"),
            (true, false) => Doc::All(vec![Doc::Line, Doc::text("/>")]),
            (false, true) => Doc::text(">"),
            (false, false) => Doc::All(vec![Doc::Soft, Doc::text(">")]),
        };
        let attrs = attrs.into_iter().map(|a| {
            if hugs {
                Doc::All(vec![Doc::text(" "), a])
            } else {
                Doc::All(vec![Doc::Line, a]).indent()
            }
        });
        let mut all = vec![Doc::text(format!("<{tag}"))];
        all.extend(attrs);
        all.push(end);
        let open = if hugs {
            Doc::All(all)
        } else {
            Doc::All(all).group_as(lines)
        };
        if empty {
            return open;
        }
        let (inside, broken) = self.children();
        let close = self.through(0, ">").split_whitespace().collect::<String>();
        let inside = Doc::All(vec![inside, Doc::text(close)]);
        if hugs {
            Doc::All(vec![open, inside.group_as(broken)])
        } else {
            Doc::All(vec![open, inside]).group_as(broken)
        }
    }

    /// `// …` or `/* … */` among the attributes.
    fn comment_in_tag(&mut self) -> Option<Doc> {
        let rest = self.rest();
        if rest.starts_with("//") {
            Some(Doc::text(self.take_while(|c| c != '\n').trim_end()))
        } else if rest.starts_with("/*") {
            Some(Doc::raw(self.through(2, "*/")))
        } else {
            None
        }
    }

    /// `name="text"`, `name={code}`, `name` or `{..props}`.
    fn attribute(&mut self) -> Doc {
        if self.peek() == Some('{') {
            return self.hole();
        }
        let name = self.take_while(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | ':'));
        if self.peek() != Some('=') {
            return Doc::text(name);
        }
        self.take(1);
        let value = match self.peek() {
            Some('{') => self.hole(),
            Some(quote @ ('"' | '\'')) => {
                let text = self.through(1, &quote.to_string());
                let inside = text[1..].trim_end_matches(quote);
                if inside.contains('"') || quote == '"' {
                    Doc::raw(text)
                } else {
                    Doc::raw(&format!("\"{inside}\""))
                }
            }
            _ => Doc::text(""),
        };
        Doc::All(vec![Doc::text(format!("{name}=")), value])
    }

    /// What's between an opening tag, which is read, and its closing one, which it leaves, and whether that's on several
    /// lines in any case.
    fn children(&mut self) -> (Doc, bool) {
        let mut children: Vec<Child> = vec![];
        let mut before = Between::Nothing;
        let mut skip = false;
        loop {
            let rest = self.rest();
            let text = self.take(rest.find(['<', '{', '}']).unwrap_or(rest.len()));
            before = words(text, before, &mut children);
            let rest = self.rest();
            if rest.is_empty() || rest.starts_with("</") || rest.starts_with('}') {
                break;
            }
            let at = self.at;
            let is_comment = rest.starts_with("<!--");
            let doc = if is_comment {
                self.through(4, "-->");
                self.comment(at)
            } else if is_style(rest) {
                self.style()
            } else if rest.starts_with('<') {
                self.element()
            } else {
                self.hole()
            };
            children.push(Child {
                before,
                doc: if skip { Doc::raw(&self.text[at..self.at]) } else { doc },
                is_word: false,
                is_element: rest.starts_with('<'),
            });
            before = Between::Nothing;
            skip = is_comment && says_skip(&self.text[at..self.at]);
        }
        lay(children, before)
    }
}

/// Adds the words of `text`, which comes after `before`, and returns what's between the last of them and what's next.
fn words(text: &str, before: Between, children: &mut Vec<Child>) -> Between {
    let mut between = before;
    let mut rest = text;
    let starts_at_tag = true;
    let mut first = starts_at_tag;
    while !rest.is_empty() {
        let len = rest.find(|c: char| !c.is_whitespace()).unwrap_or(rest.len());
        let (space, after) = rest.split_at(len);
        let at_side = first || after.is_empty();
        if !space.is_empty() {
            let lines = space.matches('\n').count();
            between = match lines {
                0 if space == " " && !at_side => Between::Words,
                0 => {
                    // It stays, as a part of what it's beside.
                    children.push(Child {
                        before: between,
                        doc: Doc::text(space),
                        is_word: true,
                        is_element: false,
                    });
                    Between::Space
                }
                _ if at_side => Between::Lines(lines),
                _ => Between::Words,
            };
        }
        let len = after.find(char::is_whitespace).unwrap_or(after.len());
        let (word, left) = after.split_at(len);
        if !word.is_empty() {
            // At the start of a line, it would be a comment.
            let is_comment = word.starts_with("//") || word.starts_with("/*");
            if is_comment && between == Between::Words {
                children.push(Child {
                    before: Between::Space,
                    doc: Doc::text(" "),
                    is_word: true,
                    is_element: false,
                });
                between = Between::Space;
            }
            children.push(Child {
                before: between,
                doc: Doc::text(word),
                is_word: true,
                is_element: false,
            });
            between = Between::Nothing;
        }
        first = false;
        rest = left;
    }
    between
}

/// `children`, with `after` between the last of them and the closing tag.
fn lay(children: Vec<Child>, after: Between) -> (Doc, bool) {
    let Some(first) = children.first() else {
        // `<div></div>`, or nothing but line breaks in it.
        return (Doc::text(""), false);
    };
    let is_lines = |b: Between| matches!(b, Between::Lines(_));
    let edge = |b: Between, is_space: bool| match b {
        Between::Lines(_) => Doc::Hard,
        // A space there is on the page, and a line break wouldn't be.
        _ if is_space => Doc::text(""),
        _ => Doc::Soft,
    };
    let is_space = |c: &Child| matches!(&c.doc, Doc::Text(t) if t.trim().is_empty());
    let broken = is_lines(after) || children.iter().any(|c| is_lines(c.before));
    let start = edge(first.before, is_space(first));
    let end = edge(after, children.last().is_some_and(is_space));
    let mut all = vec![start];
    // Words and what they're beside are a run, in which each is on the line of the one before while there's room.
    let mut run: Vec<Doc> = vec![];
    let mut was_word = true;
    let mut was_element = false;
    for (i, child) in children.into_iter().enumerate() {
        let separator = match child.before {
            _ if i == 0 => None,
            Between::Lines(n) => Some(if n > 1 { Doc::Blank } else { Doc::Hard }),
            Between::Nothing if was_element && child.is_element => Some(Doc::Soft),
            _ => None,
        };
        if let Some(separator) = separator {
            all.push(Doc::Fill(std::mem::take(&mut run)));
            all.push(separator);
            run.push(child.doc);
        } else if run.is_empty() {
            run.push(child.doc);
        } else if child.before == Between::Words {
            run.extend([Doc::Line, child.doc]);
        } else if child.before == Between::Nothing && !was_word && !child.is_word {
            run.extend([Doc::Soft, child.doc]);
        } else if let Some(last) = run.last_mut() {
            let before = std::mem::replace(last, Doc::Soft);
            *last = Doc::All(vec![before, child.doc]);
        }
        (was_word, was_element) = (child.is_word, child.is_element);
    }
    all.push(Doc::Fill(run));
    (Doc::All(vec![Doc::All(all).indent(), end]), broken)
}
