//! The props that a component names where its arguments are:
//!
//! ```text
//! pub fn Boat({ name: String, docked: bool = false, note?, children, ..rest }) { … }
//! pub fn Boat(__props) { let __props = ::ruin::props(0, __props); let name = __props["name"]; … }
//! ```

use std::ops::Range;
use std::sync::Arc;

use super::{Compiler, Mistake, word_of};
use crate::rnx::types::{self, Alias, Literal, Type};

/// What a component says it takes.
#[derive(Debug, Clone, PartialEq)]
pub(in crate::rnx) struct Signature {
    pub function: String,
    pub file: Arc<str>,
    pub props: Vec<Prop>,
    /// It takes any others too, as `..rest`.
    pub rest: bool,
    /// What it says all of them are, and where: `fn Boat({ name }: BoatProps)`.
    pub of: Option<(Type, Range<usize>)>,
}

#[derive(Debug, Clone, PartialEq)]
pub(in crate::rnx) struct Prop {
    pub name: String,
    pub needed: Needed,
    pub of: Type,
    /// Its default, when that's a literal, and where.
    pub default: Option<(Literal, Range<usize>)>,
    /// Its component names it: if not, its type has it alone.
    pub is_used: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::rnx) enum Needed {
    Yes,
    /// `note?`: an `Option`.
    Optional,
    /// `docked = false`
    Default,
}

impl Compiler<'_> {
    /// The props that the function whose name is next has where its arguments are, when it does, and what makes
    /// variables of them, up to and with the `{` of its body. Returns where that is, in the file and in the output.
    pub(super) fn signature(&mut self) -> Result<Option<(usize, usize)>, Mistake> {
        let rest = self.rest();
        let after = rest.trim_start();
        let Some(name) = word_of(after) else { return Ok(None) };
        let Some(inside) = after[name.len()..].trim_start().strip_prefix('(') else {
            return Ok(None);
        };
        let name = name.to_owned();
        if !inside.trim_start().starts_with('{') {
            // `fn Boat(props: BoatProps)`
            let whole = word_of(inside).filter(|_| name.starts_with(char::is_uppercase));
            let typed = whole.is_some_and(|w| {
                let after = inside.trim_start()[w.len()..].trim_start();
                after.starts_with(':') && !after.starts_with("::")
            });
            if !typed {
                return Ok(None);
            }
        }
        self.copy(rest.len() - inside.len());
        self.blanks();
        let open = self.at;
        let mut signature = Signature {
            function: name,
            file: self.file.into(),
            props: vec![],
            rest: false,
            of: None,
        };
        let number = self.found.signatures.len();
        let (from, pieces) = (self.out.code.len(), self.out.map.len());
        let whole = word_of(self.rest()).unwrap_or_default();
        let given = if whole.is_empty() { "__props" } else { whole };
        self.write(&format!(" let {given} = ::ruin::props({number}, __props);"), open);
        self.at = open + whole.len().max(1);
        while whole.is_empty() {
            self.blanks();
            match self.peek() {
                Some('}') => break,
                None => return self.mistake(open..open + 1, "this `{` is never closed"),
                _ => self.prop(&mut signature)?,
            }
            self.blanks();
            match self.peek() {
                Some(',') => self.at += 1,
                Some('}') => break,
                _ => return self.mistake(self.at..self.at + 1, "a `,` or the `}` of the props comes here"),
            }
        }
        self.at += usize::from(whole.is_empty());
        // They're written in the body, so they wait for it.
        let code = self.out.code.split_off(from);
        let map = self.out.map.split_off(pieces);
        let map: Vec<_> = map.into_iter().map(|(o, s, c)| (o - from, s, c)).collect();
        self.write("__props", open);
        self.blanks();
        if self.peek() == Some(':') {
            self.at += 1;
            self.blanks();
            let from = self.at;
            let (of, len) = types::parse(self.rest(), from)?;
            self.at += len;
            signature.of = Some((of, from..self.at));
            self.blanks();
        }
        if self.peek() == Some(',') {
            self.at += 1;
            self.blanks();
        }
        if self.peek() != Some(')') {
            return Err(Mistake {
                span: self.at..self.at + 1,
                message: "a component's props are all it's given".into(),
                help: Some("put it in the `{ … }`: each prop has its type there, as `name: String`".into()),
            });
        }
        self.copy(1);
        self.blanks();
        if self.peek() != Some('{') {
            return self.mistake(self.at..self.at + 1, "the function's `{` comes here");
        }
        self.found.signatures.push(signature);
        let body = (self.at, self.out.code.len());
        self.copy(1);
        let start = self.out.code.len();
        self.out.code.push_str(&code);
        self.out.map.extend(map.iter().map(|&(o, s, c)| (o + start, s, c)));
        Ok(Some(body))
    }

    fn prop(&mut self, signature: &mut Signature) -> Result<(), Mistake> {
        let at = self.at;
        let dots = self.rest().len() - self.rest().trim_start_matches('.').len();
        if dots > 0 {
            self.at += dots;
            let name = self.name(|c| c.is_alphanumeric() || c == '_');
            if dots == 1 || dots > 3 || name.is_empty() {
                return self.mistake(at..self.at, "the props with no name here are `..rest`");
            }
            self.blanks();
            if self.peek() != Some('}') {
                return self.mistake(at..at + dots + name.len(), format!("`..{name}` is the last of them"));
            }
            signature.rest = true;
            self.write(&format!(" let {name} = __props[\"..\"];"), at);
            return Ok(());
        }
        let name = self.name(|c| c.is_alphanumeric() || c == '_');
        if name.is_empty() {
            let c = self.peek().unwrap_or_default();
            return self.mistake(at..at + c.len_utf8(), format!("`{c}` isn't a prop's name"));
        }
        let span = at..self.at;
        if signature.props.iter().any(|p| p.name == name) {
            return self.mistake(span, format!("`{}` has `{name}` already", signature.function));
        }
        let mut needed = Needed::Yes;
        if self.peek() == Some('?') {
            self.at += 1;
            needed = Needed::Optional;
        }
        self.blanks();
        let mut of = Type::Any;
        if self.peek() == Some(':') {
            self.at += 1;
            self.blanks();
            let (found, len) = types::parse(self.rest(), self.at)?;
            of = found;
            self.at += len;
            self.blanks();
        }
        let mut default = None;
        if self.peek() == Some('=') {
            if needed == Needed::Optional {
                return self.mistake(span, format!("`{name}` has a default, so it needs no `?`"));
            }
            needed = Needed::Default;
            self.at += 1;
            self.space();
            let from = self.at;
            self.write(
                &format!(" let {name} = match __props.get({name:?}) {{ Some(given) => given, None => {{"),
                at,
            );
            let outer = std::mem::replace(&mut self.stops_at_comma, true);
            let read = self.code(Some(at));
            self.stops_at_comma = outer;
            read?;
            let written = self.text[from..self.at].trim_end();
            default = Literal::of(written).map(|l| (l, from..from + written.len()));
            self.write("} };", at);
        } else {
            self.write(&format!(" let {name} = __props[{name:?}];"), at);
        }
        signature.props.push(Prop {
            name,
            needed,
            of,
            default,
            is_used: true,
        });
        Ok(())
    }

    /// `type Size = "small" | "large";`, when that's what is here. Code knows it as a constant, so that `use` finds it.
    pub(super) fn type_alias(&mut self) -> Result<bool, Mistake> {
        let start = self.at;
        let after = self.rest()["type".len()..].trim_start();
        let Some(name) = word_of(after) else { return Ok(false) };
        let rest = after[name.len()..].trim_start();
        let at = self.text.len() - after.len();
        if rest.starts_with('<') {
            return self.mistake(at..at + name.len(), "a type here has no others in it");
        }
        if !rest.starts_with('=') {
            return Ok(false);
        }
        if let Some(had) = self
            .found
            .types
            .iter()
            .find(|t| t.name == name && *t.file == *self.file)
        {
            return self.mistake(at..at + name.len(), format!("`{}` is a type already", had.name));
        }
        self.at = self.text.len() - rest.len() + 1;
        self.blanks();
        let (of, len) = types::parse(self.rest(), self.at)?;
        self.at += len;
        self.space();
        if self.peek() == Some(';') {
            self.at += 1;
        }
        self.write(&format!("const {name} = ();\n"), start);
        self.found.types.push(Alias {
            name: name.to_owned(),
            file: self.file.into(),
            of,
        });
        Ok(true)
    }

    /// Goes past spaces, line breaks and comments.
    fn blanks(&mut self) {
        loop {
            self.space();
            if self.rest().starts_with("//") {
                self.at += self.through(2, "\n");
            } else if self.rest().starts_with("/*") {
                self.at += self.through(2, "*/");
            } else {
                return;
            }
        }
    }
}

impl Signature {
    /// That it takes no prop `name`, and what might have been meant.
    pub fn unknown(&self, name: &str) -> String {
        if name == "children" {
            return format!(
                "`{}` takes nothing between its tags: it has no `children`",
                self.function
            );
        }
        let names = || self.props.iter().map(|p| p.name.as_str());
        let hint = match ruin::dom::diag::suggest(name, names()) {
            Some(near) => format!("did you mean `{near}`?"),
            None if self.props.is_empty() => "it takes none".to_owned(),
            None => format!("it takes `{}`", names().collect::<Vec<_>>().join("`, `")),
        };
        format!("`{}` has no prop `{name}`: {hint}", self.function)
    }
}
