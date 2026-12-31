//! What an element of a page has in every language: a member for each function that the description says is an element's
//! own (its `element` key), read once for all the languages that write one ([`crate::csharp`], [`crate::lua`]).
//!
//! What C says with pointers, numbers and an error to ask for is said here as what it means, and each language has its own
//! way to write that:
//!
//! - a `get` and the `set` of the same name are a property, and a `method` a method;
//! - text is the language's own, and none where there's none; an element is an element;
//! - a pointer that's read is its value, and one that's written is the result;
//! - a failure is the language's own kind of error, whatever the function returns for one, and a setter says whether it
//!   changed anything;
//! - what can be left out comes last, and the user a call is for after that: the first player when it's left out.

use crate::json::Json;

/// The members that take or give a list, which each language's type has by hand.
const BY_HAND: [&str; 2] = ["add_element", "add_html"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Get,
    Set,
    Method,
}

/// A function as a member.
#[derive(Clone, Debug)]
pub struct Member<'a> {
    pub kind: Kind,
    /// Its name as the description has it: `set_class`.
    pub name: &'a str,
    pub function: &'a Json,
    /// The feature that a library needs to have it.
    pub feature: Option<&'a Json>,
    /// What the function takes, in C's order.
    pub args: Vec<Arg<'a>>,
    pub gives: Gives<'a>,
    /// What sets it, for a `get` that can be set.
    pub set: Option<Box<Member<'a>>>,
}

/// What a function takes.
#[derive(Clone, Debug)]
pub struct Arg<'a> {
    pub name: &'a str,
    /// The parameter, as the description has it.
    pub param: &'a Json,
    pub is: Is<'a>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Is<'a> {
    /// The page.
    Doc,
    /// The element that it's a member of.
    This,
    /// Who does it: a `u32`, 1 when it's left out.
    User,
    Text {
        /// None is something else than empty text.
        none: bool,
    },
    /// Another element.
    Element {
        /// It can be left out.
        none: bool,
    },
    /// A value of this type.
    Value(&'a Json),
    /// A pointer to a value of the type `of`.
    Read { of: &'a Json, none: bool },
    /// Where it writes a value of this type.
    Written(&'a Json),
}

/// What a member gives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gives<'a> {
    /// Whether it changed anything.
    Change,
    /// Nothing, when it didn't fail.
    Done,
    /// What it wrote.
    Written,
    /// What it wrote, or none.
    WrittenOrNone,
    /// Text that's Ruin's until the next call.
    Text {
        none: bool,
    },
    /// An element, or the one that isn't there.
    Element,
    Value(&'a Json),
}

/// The members of the API that `api` describes, in its order, each setter in its getter.
pub fn members(api: &Json) -> Result<Vec<Member<'_>>, String> {
    let (mut members, mut setters) = (Vec::new(), Vec::new());
    for m in api.list("modules") {
        for f in m.list("items") {
            let Some(e) = f.get("element") else { continue };
            match Member::read(f, e, m.get("feature")) {
                Ok(Some(set)) if set.kind == Kind::Set => setters.push(set),
                Ok(member) => members.extend(member),
                Err(e) => return Err(format!("{}, as a member of an element: {e}", f.text("name"))),
            }
        }
    }
    for set in setters {
        let get = members
            .iter_mut()
            .find(|m: &&mut Member<'_>| m.kind == Kind::Get && m.name == set.name && m.feature == set.feature);
        let Some(get) = get else {
            return Err(format!(
                "an element would have a {} that can be set and not read, for {}: make it element(method)",
                set.name,
                set.function.text("name")
            ));
        };
        let same = match (get.gives, set.taken().next().map(|a| a.is)) {
            (Gives::Text { .. }, Some(Is::Text { .. })) => true,
            (Gives::Value(of), Some(Is::Value(to))) => of == to,
            _ => false,
        };
        if !same {
            return Err(format!(
                "an element's {} would be read as one type, and set as another by {}",
                set.name,
                set.function.text("name")
            ));
        }
        get.set = Some(Box::new(set));
    }
    Ok(members)
}

impl<'a> Member<'a> {
    /// `f`, of which the description says `e`; none for one that's written by hand.
    fn read(f: &'a Json, e: &'a Json, feature: Option<&'a Json>) -> Result<Option<Member<'a>>, String> {
        let kinds = [("get", Kind::Get), ("set", Kind::Set), ("method", Kind::Method)];
        let Some((kind, name)) = kinds.iter().find_map(|(k, kind)| Some((*kind, e.get(k)?.as_text()))) else {
            return Err("is no get, set or method".to_string());
        };
        if BY_HAND.contains(&name) {
            return Ok(None);
        }
        let mut args = Vec::new();
        for p in f.list("params") {
            let is = if p.text("name") == e.text("param") {
                Is::This
            } else {
                taken(p)?
            };
            args.push(Arg {
                name: p.text("name"),
                param: p,
                is,
            });
        }
        let gives = gives(f, args.iter().any(|a| matches!(a.is, Is::Written(_))))?;
        let m = Member {
            kind,
            name,
            function: f,
            feature,
            args,
            gives,
            set: None,
        };
        if kind == Kind::Get && m.taken().next().is_some() {
            return Err("a get has no parameters: make it element(method)".to_string());
        }
        if kind == Kind::Set && (m.taken().count() != 1 || gives != Gives::Change) {
            return Err("a set has one parameter, and says whether it changed: make it element(method)".to_string());
        }
        Ok(Some(m))
    }

    /// What it's given in a language that has elements and results: those that can be left out last, and the user after them.
    pub fn taken(&self) -> impl Iterator<Item = &Arg<'a>> {
        let place = |a: &Arg<'_>| match a.is {
            Is::Doc | Is::This | Is::Written(_) => None,
            Is::Element { none: true } => Some(1),
            Is::User => Some(2),
            _ => Some(0),
        };
        (0..3).flat_map(move |n| self.args.iter().filter(move |a| place(a) == Some(n)))
    }

    /// What it writes: each one's name, without `out_`, and type.
    pub fn written(&self) -> impl Iterator<Item = (&'a str, &'a Json)> {
        self.args.iter().filter_map(|a| match a.is {
            Is::Written(of) => Some((a.name.strip_prefix("out_").unwrap_or(a.name), of)),
            _ => None,
        })
    }

    /// Whether what it returns is all that says it failed. For the others, the last error does.
    pub fn says_failure(&self) -> bool {
        self.gives == Gives::Change || self.function.get("returns").is_some_and(|r| r.text("is") == "status")
    }

    /// What the function does, as far as its comment says it to someone who isn't writing C.
    pub fn docs(&self) -> String {
        let docs = self.function.text("docs");
        let docs = docs.split("\n# Safety").next().unwrap_or_default().trim_end();
        // How long the text lasts: it's been copied.
        if matches!(self.gives, Gives::Text { .. }) {
            without_lasting(docs)
        } else {
            docs.to_string()
        }
    }
}

/// What parameter `p` is.
fn taken(p: &Json) -> Result<Is<'_>, String> {
    let (name, ty) = (p.text("name"), p.get("type").unwrap_or(&Json::Null));
    let none = p.text("null") == "none";
    Ok(match (ty.as_text(), ty.get("pointer")) {
        (_, Some(to)) if to.as_text() == "RuinDocument" => Is::Doc,
        (_, Some(of)) => match (p.text("is"), p.text("direction")) {
            ("value", "out") => Is::Written(of),
            ("value", "in") => Is::Read { of, none },
            (is, direction) => {
                return Err(format!(
                    "its {name} is {is} {direction}, which isn't written for it: write it by hand in each language's type, \
                     and name it in BY_HAND"
                ));
            }
        },
        ("RuinStr", _) if p.text("is") == "string" => Is::Text { none },
        ("RuinNode", _) => Is::Element { none },
        ("u32", _) if name == "user" => Is::User,
        _ => Is::Value(ty),
    })
}

/// What `f` gives, which writes something or doesn't.
fn gives(f: &Json, writes: bool) -> Result<Gives<'_>, String> {
    let returns = f.get("returns").ok_or("returns nothing")?;
    let ty = returns.get("type").unwrap_or(&Json::Null);
    let status = returns.text("is") == "status";
    Ok(match (ty.as_text(), writes) {
        ("RuinChange", false) => Gives::Change,
        (_, false) if status => Gives::Done,
        (_, true) if status => Gives::Written,
        ("bool", true) => Gives::WrittenOrNone,
        ("RuinStr", false) => Gives::Text {
            none: returns.text("null") == "none",
        },
        ("RuinNode", false) => Gives::Element,
        (_, false) => Gives::Value(ty),
        (_, true) => return Err("returns a value and writes others, which isn't written for it".to_string()),
    })
}

/// `docs` without the sentence that says how long the text is valid.
fn without_lasting(docs: &str) -> String {
    let flat = docs
        .replace("the next\ncall", "the next call")
        .replace("the\nnext call", "the next call");
    let Some(at) = flat.find("until the next call") else {
        return docs.to_string();
    };
    let start = flat[..at]
        .rfind(". ")
        .or_else(|| flat[..at].rfind(".\n"))
        .map_or(0, |i| i + 1);
    let end = flat[at..].find(['.']).map_or(flat.len(), |i| at + i + 1);
    format!("{}{}", &flat[..start], &flat[end..])
}
