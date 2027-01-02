//! VS Code's conditions for a key, such as `editorTextFocus && !editorReadonly`.

/// What a condition asks about.
pub(crate) trait Context {
    /// The value of one of VS Code's names: `true` or empty for most of them, and empty for one that isn't known.
    fn value(&self, name: &str) -> &str;
}

/// Nothing is so.
struct Nowhere;

impl Context for Nowhere {
    fn value(&self, _: &str) -> &str {
        ""
    }
}

/// Says what's wrong with a condition, if anything is.
pub(super) fn check(when: &str) -> Result<(), String> {
    read(when, &Nowhere).map(|_| ())
}

/// Whether it's so. An empty one always is.
pub(super) fn holds(when: &str, context: &dyn Context) -> bool {
    when.is_empty() || read(when, context).unwrap_or(false)
}

fn read(when: &str, context: &dyn Context) -> Result<bool, String> {
    if when.trim().is_empty() {
        return Ok(true);
    }
    let mut r = Reader {
        rest: when,
        context,
        depth: 0,
    };
    let so = r.any()?;
    match r.rest.trim_start() {
        "" => Ok(so),
        rest => Err(format!("`{rest}` is after the end")),
    }
}

/// How deep parentheses may be in each other.
const DEEPEST: usize = 64;

struct Reader<'a> {
    rest: &'a str,
    context: &'a dyn Context,
    depth: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, sign: &str) -> bool {
        let rest = self.rest.trim_start().strip_prefix(sign);
        self.rest = rest.unwrap_or(self.rest);
        rest.is_some()
    }

    /// `a || b`
    fn any(&mut self) -> Result<bool, String> {
        let mut so = self.all()?;
        while self.take("||") {
            so |= self.all()?;
        }
        Ok(so)
    }

    /// `a && b`
    fn all(&mut self) -> Result<bool, String> {
        let mut so = self.one()?;
        while self.take("&&") {
            so &= self.one()?;
        }
        Ok(so)
    }

    fn one(&mut self) -> Result<bool, String> {
        let not = self.take("!");
        if self.take("(") {
            self.depth += 1;
            if self.depth > DEEPEST {
                return Err("its parentheses go too deep".to_owned());
            }
            let so = self.any()?;
            self.depth -= 1;
            return if self.take(")") {
                Ok(so != not)
            } else {
                Err("a `(` has no `)`".to_owned())
            };
        }
        let name = self.word()?;
        let value = self.context.value(name);
        // `===` is the same as `==` to VS Code.
        let so = if self.take("===") || self.take("==") {
            value == self.word()?
        } else if self.take("!==") || self.take("!=") {
            value != self.word()?
        } else if self.take("=~") {
            // DEBT(until Ruin reads patterns in conditions): one that a pattern has to match is taken as not so.
            self.pattern()?;
            false
        } else {
            match name {
                "true" => true,
                "false" => false,
                _ => !value.is_empty() && value != "false",
            }
        };
        Ok(so != not)
    }

    /// A name or a value, which may be in single quotes.
    fn word(&mut self) -> Result<&'a str, String> {
        let text = self.rest.trim_start();
        if let Some(quoted) = text.strip_prefix('\'') {
            let (word, rest) = quoted.split_once('\'').ok_or("a quote has no end")?;
            self.rest = rest;
            return Ok(word);
        }
        let ends = |c: char| c.is_whitespace() || "!=&|()<>~'".contains(c);
        let (word, rest) = text.split_at(text.find(ends).unwrap_or(text.len()));
        if word.is_empty() {
            return Err(format!("a name is missing before `{rest}`"));
        }
        self.rest = rest;
        Ok(word)
    }

    /// Goes past `/pattern/i`.
    fn pattern(&mut self) -> Result<(), String> {
        let text = self.rest.trim_start().strip_prefix('/').ok_or("`=~` has no pattern")?;
        let mut escaped = false;
        let end = text.find(|c| {
            let ends = c == '/' && !escaped;
            escaped = c == '\\' && !escaped;
            ends
        });
        let rest = &text[end.ok_or("a pattern has no end")? + 1..];
        self.rest = rest.trim_start_matches(|c: char| c.is_ascii_alphabetic());
        Ok(())
    }
}
