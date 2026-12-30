//! Inherited content languages and Selectors 4 extended language-range matching, and inherited directions
//! (`:dir()`).
use super::*;
use crate::hash::FastMap;

pub(crate) mod canonical;
mod registry;
#[cfg(test)]
mod tests;

/// One test of what an element inherits from the nearest ancestor (or itself) with an attribute: a `:lang()`, OR
/// between its language ranges, or a `:dir()`. AND with other tests on the compound.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Language {
    pub(crate) attribute: Atom,
    test: Inherited,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Inherited {
    /// `:lang()`'s ranges, from the `lang` attribute.
    Ranges(Vec<String>),
    /// `:dir(rtl)` (true) or `:dir(ltr)`, from the `dir` attribute: the nearest `ltr` or `rtl`, as the user-agent
    /// sheet's `direction` follows it, and left to right without one.
    Direction(bool),
}

#[derive(Debug, Default)]
pub(super) struct Cache {
    owners: FastMap<NodeId, Option<NodeId>>,
    tags: FastMap<NodeId, String>,
    path: Vec<NodeId>,
    #[cfg(test)]
    visits: usize,
}

impl Cache {
    /// The nearest of `node` and its ancestors whose `attr` is one `counts` takes.
    fn owner(&mut self, tree: &Tree, node: NodeId, attr: Atom, counts: fn(&str) -> bool) -> Option<NodeId> {
        self.path.clear();
        let mut at = Some(node);
        let owner = loop {
            let Some(n) = at else { break None };
            if let Some(&known) = self.owners.get(&n) {
                break known;
            }
            #[cfg(test)]
            {
                self.visits += 1;
            }
            self.path.push(n);
            // An explicit empty language stops inheritance, just like a nonempty one.
            if tree
                .element(n)
                .and_then(|e| e.attr(attr))
                .is_some_and(|a| counts(&a.value))
            {
                break Some(n);
            }
            at = tree.node(n).parent();
        };
        for n in self.path.drain(..) {
            self.owners.insert(n, owner);
        }
        owner
    }
}

/// Whether a `dir` value says a direction: `auto`, which Ruin doesn't resolve from the text, and anything else
/// leave it to the parent.
fn direction(value: &str) -> bool {
    value.eq_ignore_ascii_case("ltr") || value.eq_ignore_ascii_case("rtl")
}

impl Language {
    pub(super) fn matches(&self, tree: &Tree, node: NodeId, ma: &MatchAtoms) -> bool {
        let ranges = match &self.test {
            Inherited::Ranges(ranges) => ranges,
            &Inherited::Direction(rtl) => {
                let owner = ma.directions.borrow_mut().owner(tree, node, self.attribute, direction);
                let value = |o: NodeId| tree.element(o).and_then(|e| e.attr(self.attribute)).map(|a| &*a.value);
                return owner.and_then(value).is_some_and(|v| v.eq_ignore_ascii_case("rtl")) == rtl;
            }
        };
        let mut cache = ma.languages.borrow_mut();
        let Some(owner) = cache.owner(tree, node, self.attribute, |_| true) else {
            return match tree.language() {
                Some(tag) => {
                    let tag = canonical::extlang(tag);
                    ranges.iter().any(|range| extended(range, &tag))
                }
                None => ranges.iter().any(String::is_empty),
            };
        };
        let tag = cache.tags.entry(owner).or_insert_with(|| {
            canonical::extlang(
                &tree
                    .element(owner)
                    .expect("language owner is an element")
                    .attr(self.attribute)
                    .expect("language owner has its attribute")
                    .value,
            )
        });
        ranges.iter().any(|range| extended(range, tag))
    }
}

/// RFC 4647 section 3.3.2, with Selectors 4's explicit unknown-language handling.
fn extended(range: &str, tag: &str) -> bool {
    if tag.is_empty() || range.is_empty() {
        return tag == range;
    }
    let mut ranges = range.split('-');
    let mut tags = tag.split('-');
    let first = ranges.next().expect("split always has a first subtag");
    if first != "*" && !first.eq_ignore_ascii_case(tags.next().unwrap_or_default()) {
        return false;
    }
    if first == "*" {
        tags.next();
    }
    for part in ranges {
        if part == "*" {
            continue;
        }
        loop {
            let Some(subtag) = tags.next() else {
                return false;
            };
            if part.eq_ignore_ascii_case(subtag) {
                break;
            }
            if subtag.len() == 1 && subtag.as_bytes()[0].is_ascii_alphanumeric() {
                return false;
            }
        }
    }
    true
}

pub(super) fn parse(toks: &[Token<'_>], span: Span, atoms: &mut Atoms) -> Result<Language, SelectorError> {
    let mut ranges = Vec::new();
    for part in logical::items(toks) {
        let part = trim_ws(part);
        let value = match part {
            [
                Token {
                    tok: Tok::Ident(raw), ..
                },
            ] => crate::style::token::name_value(raw).into_owned(),
            [Token { tok: Tok::Str(raw), .. }] => crate::style::token::unescape(raw),
            _ => {
                return Err(err(
                    span,
                    "`:lang()` takes a nonempty list of identifiers or strings",
                    Some("quote language ranges containing wildcards, for example :lang(\"*-Latn\")"),
                ));
            }
        };
        ranges.push(canonical::extlang(&value));
    }
    Ok(Language {
        attribute: atoms.intern("lang"),
        test: Inherited::Ranges(ranges),
    })
}

/// Reads `:dir()`'s direction, `ltr` or `rtl`.
pub(super) fn parse_dir(toks: &[Token<'_>], span: Span, atoms: &mut Atoms) -> Result<Language, SelectorError> {
    let rtl = match trim_ws(toks) {
        [
            Token {
                tok: Tok::Ident(raw), ..
            },
        ] if crate::style::token::name_eq(raw, "ltr") => false,
        [
            Token {
                tok: Tok::Ident(raw), ..
            },
        ] if crate::style::token::name_eq(raw, "rtl") => true,
        _ => {
            return Err(err(
                span,
                "`:dir()` takes `ltr` or `rtl`",
                Some("`:dir(rtl)` matches what's right to left, from its own `dir` or an ancestor's"),
            ));
        }
    };
    Ok(Language {
        attribute: atoms.intern("dir"),
        test: Inherited::Direction(rtl),
    })
}

crate::cook::wire::wire! {
    struct Language { attribute, test }
    enum Inherited { Ranges(a), Direction(a) }
}
