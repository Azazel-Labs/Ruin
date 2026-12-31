//! Which form control a selector is for, as far as the selector and the project's markup say: `.switch ruin-check` is the
//! mark of a switch where `.switch` is one, and `.row ruin-check` the marks in a row.

use std::collections::BTreeMap;
use std::ops::{BitAnd, BitOr};

use ruin::style::token::{Tok, Token};

use super::css::split;

/// The kinds of element that something may be, one bit each.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Kinds(u8);

impl Kinds {
    pub const NONE: Kinds = Kinds(0);
    /// A checkbox or a radio button, but for a switch.
    pub const CHECKBOX: Kinds = Kinds(1);
    pub const SWITCH: Kinds = Kinds(2);
    pub const RANGE: Kinds = Kinds(4);
    /// An `input` to type into.
    pub const FIELD: Kinds = Kinds(8);
    pub const SELECT: Kinds = Kinds(16);
    /// What isn't a control, and may have some in it.
    pub const OTHER: Kinds = Kinds(32);
    pub const ALL: Kinds = Kinds(63);
    const INPUT: Kinds = Kinds(15);

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    fn not(self) -> Kinds {
        Kinds(!self.0 & Kinds::ALL.0)
    }

    pub fn named(name: &str) -> Option<Kinds> {
        Some(match name {
            "checkbox" => Kinds::CHECKBOX,
            "switch" => Kinds::SWITCH,
            "range" => Kinds::RANGE,
            "select" => Kinds::SELECT,
            _ => return None,
        })
    }

    /// What only a control of this one kind matches, beside others with a part of the same name. In `:where()`, so that the
    /// rule wins over the same others as before.
    pub fn selector(self) -> &'static str {
        match self {
            Kinds::SWITCH => ":where([role=\"switch\"])",
            Kinds::RANGE => ":where([type=\"range\"])",
            _ => "",
        }
    }

    fn of_type(value: &str) -> Kinds {
        match value.to_ascii_lowercase().as_str() {
            "checkbox" => Kinds::CHECKBOX | Kinds::SWITCH,
            "radio" => Kinds::CHECKBOX,
            "range" => Kinds::RANGE,
            _ => Kinds::FIELD,
        }
    }
}

impl BitAnd for Kinds {
    type Output = Kinds;
    fn bitand(self, o: Kinds) -> Kinds {
        Kinds(self.0 & o.0)
    }
}

impl BitOr for Kinds {
    type Output = Kinds;
    fn bitor(self, o: Kinds) -> Kinds {
        Kinds(self.0 | o.0)
    }
}

/// The controls in a project's markup.
#[derive(Default)]
pub struct Controls {
    /// The kinds of element that have a class (`.a`) or an id (`#a`).
    names: BTreeMap<String, Kinds>,
    /// The kinds there are.
    seen: Kinds,
    /// Whether one is a `select` that shows its options as a list.
    list_box: bool,
}

impl Controls {
    /// Notes an element with this tag and these attributes.
    pub fn add<'a>(&mut self, tag: &str, attributes: impl Iterator<Item = (&'a str, &'a str)> + Clone) {
        let get = |name| {
            attributes
                .clone()
                .find(|(n, _)| n.eq_ignore_ascii_case(name))
                .map(|(_, v)| v)
        };
        let kind = if tag.eq_ignore_ascii_case("select") {
            Kinds::SELECT
        } else if tag.eq_ignore_ascii_case("input") {
            let of_type = get("type").map_or(Kinds::FIELD, Kinds::of_type);
            let of_role = if get("role") == Some("switch") {
                Kinds::SWITCH
            } else {
                Kinds::SWITCH.not()
            };
            of_type & of_role
        } else {
            Kinds::OTHER
        };
        self.seen = self.seen | kind;
        self.list_box |=
            kind == Kinds::SELECT && (get("multiple").is_some() || get("size").is_some_and(|s| s.trim() != "1"));
        for (attribute, sign) in [("class", '.'), ("id", '#')] {
            for name in get(attribute).unwrap_or("").split_ascii_whitespace() {
                let of = self.names.entry(format!("{sign}{name}")).or_default();
                *of = *of | kind;
            }
        }
    }

    /// Notes a switch where `text` names one, in whatever language: a style sheet, or code that makes elements.
    pub fn mentions(&mut self, text: &str) {
        let quotes = ["role=\"switch\"", "role='switch'", "role=switch", "role=\\\"switch\\\""];
        if quotes.iter().any(|q| text.contains(q)) {
            self.seen = self.seen | Kinds::SWITCH;
        }
    }

    /// Those of `kinds` that the project has, or all of them when its markup shows none.
    pub fn seen_of(&self, kinds: Kinds) -> Kinds {
        let seen = self.seen & kinds;
        if seen.is_empty() { kinds } else { seen }
    }

    /// Those of `kinds` that the project has, or may have, as its markup shows no controls at all.
    pub fn seen_or_unknown(&self, kinds: Kinds) -> Kinds {
        if (self.seen & Kinds::OTHER.not()).is_empty() {
            kinds
        } else {
            self.seen & kinds
        }
    }

    /// Whether the project has a list box, or may have, as its markup shows no controls at all.
    pub fn list_boxes(&self) -> bool {
        self.list_box || (self.seen & Kinds::OTHER.not()).is_empty()
    }

    /// The kinds of element that a selector, in a rule for `parent`, may be for.
    pub fn kinds(&self, toks: &[Token<'_>], parent: Option<Kinds>) -> Kinds {
        let mut depth = 0;
        let start = (toks.iter().enumerate().rev())
            .find(|(_, t)| {
                match t.tok {
                    Tok::RParen | Tok::RBracket => depth += 1,
                    Tok::LParen | Tok::Function(_) | Tok::LBracket => depth -= 1,
                    _ => {}
                }
                depth == 0 && matches!(t.tok, Tok::Whitespace | Tok::Delim('>' | '+' | '~'))
            })
            .map_or(0, |(i, _)| i + 1);
        let mut kinds = Kinds::ALL;
        let mut rest = &toks[start..];
        let mut first = true;
        while let [t, after @ ..] = rest {
            let mut next = after;
            let is = match (t.tok, after) {
                (Tok::Delim('&'), _) => parent.unwrap_or(Kinds::OTHER),
                (Tok::Ident(tag), _) if first => match tag.to_ascii_lowercase().as_str() {
                    "input" => Kinds::INPUT,
                    "select" => Kinds::SELECT,
                    _ => Kinds::OTHER,
                },
                (Tok::LBracket, _) => attribute(rest),
                (
                    Tok::Colon,
                    [
                        Token {
                            tok: Tok::Ident("checked"),
                            ..
                        },
                        ..,
                    ],
                ) => Kinds::CHECKBOX | Kinds::SWITCH,
                (
                    Tok::Colon,
                    [
                        Token {
                            tok: Tok::Ident("indeterminate"),
                            ..
                        },
                        ..,
                    ],
                ) => Kinds::CHECKBOX,
                (
                    Tok::Colon,
                    [
                        Token {
                            tok: Tok::Function("not"),
                            ..
                        },
                        inside @ ..,
                        Token { tok: Tok::RParen, .. },
                    ],
                ) if one_attribute(inside) => attribute(inside).not(),
                (
                    Tok::Colon,
                    [
                        Token {
                            tok: Tok::Function("is" | "where"),
                            ..
                        },
                        inside @ ..,
                    ],
                ) => split(&inside[..closing(inside)])
                    .iter()
                    .fold(Kinds::NONE, |k, one| k | self.kinds(one, None)),
                (
                    Tok::Delim('.'),
                    [
                        Token {
                            tok: Tok::Ident(name), ..
                        },
                        ..,
                    ],
                ) => self.named(&format!(".{name}")),
                (Tok::Hash(name), _) => self.named(&format!("#{name}")),
                _ => Kinds::ALL,
            };
            // The markup may not show all there is: a class that a program adds.
            if !(kinds & is).is_empty() {
                kinds = kinds & is;
            }
            // Past what's in parentheses.
            if matches!(t.tok, Tok::Function(_) | Tok::LParen | Tok::LBracket) {
                next = &next[closing(next)..];
            }
            rest = next;
            first = false;
        }
        kinds
    }

    fn named(&self, name: &str) -> Kinds {
        self.names.get(name).copied().unwrap_or(Kinds::ALL)
    }
}

/// Where the parenthesis closes that was open before `toks`.
fn closing(toks: &[Token<'_>]) -> usize {
    let mut depth = 1;
    let end = toks.iter().position(|t| {
        match t.tok {
            Tok::Function(_) | Tok::LParen | Tok::LBracket => depth += 1,
            Tok::RParen | Tok::RBracket => depth -= 1,
            _ => {}
        }
        depth == 0
    });
    end.unwrap_or(toks.len())
}

fn one_attribute(toks: &[Token<'_>]) -> bool {
    matches!(toks, [Token { tok: Tok::LBracket, .. }, inside @ .., Token { tok: Tok::RBracket, .. }] if inside.len() == 3)
}

/// The kinds that `[type="range"]` and the like, at the start of `toks`, are for.
fn attribute(toks: &[Token<'_>]) -> Kinds {
    let [
        _,
        Token {
            tok: Tok::Ident(name), ..
        },
        Token {
            tok: Tok::Delim('='), ..
        },
        Token {
            tok: Tok::Str(v) | Tok::Ident(v),
            ..
        },
        ..,
    ] = toks
    else {
        return Kinds::ALL;
    };
    match (*name, *v) {
        ("type", v) => match Kinds::of_type(v) {
            // A button has a type too.
            Kinds::FIELD => Kinds::FIELD | Kinds::OTHER,
            of => of,
        },
        ("role", "switch") => Kinds::SWITCH,
        ("role", _) => Kinds::SWITCH.not(),
        _ => Kinds::ALL,
    }
}
