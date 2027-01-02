//! Which scopes an injection goes into: `L:source.js -comment, (text | meta) -string`.

/// A selector's alternatives, each with its priority: before what's there, after it, or neither.
pub(super) fn read(text: &str) -> Vec<(i8, Selector)> {
    let mut r = Reader {
        words: words(text),
        at: 0,
    };
    let mut all = Vec::new();
    while let Some(word) = r.peek() {
        let priority = match word {
            "L:" => -1,
            "R:" => 1,
            _ => 0,
        };
        r.at += usize::from(priority != 0);
        all.push((priority, r.every()));
        if r.peek() != Some(",") {
            break;
        }
        r.at += 1;
    }
    all
}

pub(super) enum Selector {
    /// These scopes, one in another, with others between them or not.
    Path(Vec<String>),
    Not(Box<Selector>),
    All(Vec<Selector>),
    Any(Vec<Selector>),
}

impl Selector {
    /// Whether it matches where these scopes are, the outermost first.
    pub(super) fn matches(&self, scopes: &[&str]) -> bool {
        match self {
            Selector::Path(path) => {
                let mut scopes = scopes.iter();
                path.iter().all(|name| scopes.any(|scope| is_in(scope, name)))
            }
            Selector::Not(s) => !s.matches(scopes),
            Selector::All(all) => all.iter().all(|s| s.matches(scopes)),
            Selector::Any(any) => any.iter().any(|s| s.matches(scopes)),
        }
    }
}

/// Whether `scope` is `name`, or a kind of it: `string.quoted` is a `string`.
pub(in crate::code) fn is_in(scope: &str, name: &str) -> bool {
    scope
        .strip_prefix(name)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
}

fn is_name(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '.' | ':' | '-')
}

fn words(text: &str) -> Vec<&str> {
    let mut all = Vec::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let len = if rest.starts_with("L:") || rest.starts_with("R:") {
            2
        } else if is_name(c) && c != '-' {
            rest.find(|c| !is_name(c)).unwrap_or(rest.len())
        } else {
            c.len_utf8()
        };
        if is_name(c) || matches!(c, ',' | '|' | '(' | ')') {
            all.push(&rest[..len]);
        }
        rest = &rest[len..];
    }
    all
}

struct Reader<'a> {
    words: Vec<&'a str>,
    at: usize,
}

impl<'a> Reader<'a> {
    fn peek(&self) -> Option<&'a str> {
        self.words.get(self.at).copied()
    }

    fn every(&mut self) -> Selector {
        let mut all = Vec::new();
        while let Some(one) = self.one() {
            all.push(one);
        }
        Selector::All(all)
    }

    fn one(&mut self) -> Option<Selector> {
        match self.peek()? {
            "-" => {
                self.at += 1;
                Some(Selector::Not(Box::new(self.one()?)))
            }
            "(" => {
                self.at += 1;
                let mut any = vec![self.every()];
                while matches!(self.peek(), Some("|" | ",")) {
                    self.at += 1;
                    any.push(self.every());
                }
                self.at += usize::from(self.peek() == Some(")"));
                Some(Selector::Any(any))
            }
            word if word.starts_with(is_name) => {
                let mut path = Vec::new();
                while let Some(word) = self.peek().filter(|w| w.starts_with(is_name) && *w != "-") {
                    path.push(word.to_owned());
                    self.at += 1;
                }
                Some(Selector::Path(path))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn picks_scopes() {
        let matches = |selector: &str, scopes: &[&str]| -> Option<i8> {
            super::read(selector)
                .into_iter()
                .find(|(_, s)| s.matches(scopes))
                .map(|(p, _)| p)
        };
        assert_eq!(matches("L:source.js -comment", &["source.js", "string.a"]), Some(-1));
        assert_eq!(matches("L:source.js -comment", &["source.js", "comment.line"]), None);
        assert_eq!(matches("source.js", &["source.jsx"]), None);
        assert_eq!(matches("R:text, a b", &["a.x", "c", "b"]), Some(0));
        assert_eq!(matches("text.html - (meta | string)", &["text.html", "string"]), None);
        assert_eq!(matches("text.html-foo", &["text.html"]), None);
    }
}
